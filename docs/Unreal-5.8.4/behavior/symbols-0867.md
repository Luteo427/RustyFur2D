# Записи 866001–867000

[По модулям](README.md) · [Предыдущий том](symbols-0866.md) · [Следующий том](symbols-0868.md)

<a id="sym-866001"></a>

## FDMXDisplayClusterLightCardActorData::SetMask

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 312 · function

```
void FDMXDisplayClusterLightCardActorData::SetMask(uint8 AbsoluteValue)
```

AST · строки 312–323

```
315 Если (AbsoluteValue == 0)
317   Завершает вызов без значения
321 Объявляет — const uint8 AbsoluteEnumValue = (AbsoluteValue + 4) / 5 - 1;
322 Записывает в Mask значение static_cast<EDisplayClusterLightCardMask>(FMath::Clamp(AbsoluteEnumValue, 0, static_cast<uint8>(EDisplayClusterLightCardMask::MAX) - 1))
```

<a id="sym-866002"></a>

## FDMXDisplayClusterLightCardActorData::SetColorR

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 325 · function

```
void FDMXDisplayClusterLightCardActorData::SetColorR(double NormalizedValue)
```

AST · строки 325–328

```
327 Записывает в ColorR значение NormalizedValue
327 Операция — ;
```

<a id="sym-866003"></a>

## FDMXDisplayClusterLightCardActorData::SetColorG

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 330 · function

```
void FDMXDisplayClusterLightCardActorData::SetColorG(double NormalizedValue)
```

AST · строки 330–333

```
332 Записывает в ColorG значение NormalizedValue
332 Операция — ;
```

<a id="sym-866004"></a>

## FDMXDisplayClusterLightCardActorData::SetColorB

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 335 · function

```
void FDMXDisplayClusterLightCardActorData::SetColorB(double NormalizedValue)
```

AST · строки 335–338

```
337 Записывает в ColorB значение NormalizedValue
337 Операция — ;
```

<a id="sym-866005"></a>

## FDMXDisplayClusterLightCardActorData::SetColorA

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 340 · function

```
void FDMXDisplayClusterLightCardActorData::SetColorA(double NormalizedValue)
```

AST · строки 340–343

```
342 Записывает в ColorA значение NormalizedValue
342 Операция — ;
```

<a id="sym-866006"></a>

## FDMXDisplayClusterLightCardActorData::SetTemperature

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 345 · function

```
void FDMXDisplayClusterLightCardActorData::SetTemperature(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 345–348

```
347 Записывает в Temperature значение FMath::Lerp(ValueRanges.MinTemperature, ValueRanges.MaxTemperature, NormalizedValue)
```

<a id="sym-866007"></a>

## FDMXDisplayClusterLightCardActorData::SetTint

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 350 · function

```
void FDMXDisplayClusterLightCardActorData::SetTint(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 350–353

```
352 Записывает в Tint значение FMath::Lerp(ValueRanges.MinTint, ValueRanges.MaxTint, NormalizedValue)
```

<a id="sym-866008"></a>

## FDMXDisplayClusterLightCardActorData::SetExposure

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 355 · function

```
void FDMXDisplayClusterLightCardActorData::SetExposure(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 355–358

```
357 Записывает в Exposure значение FMath::Lerp(ValueRanges.MinExposure, ValueRanges.MaxExposure, NormalizedValue)
```

<a id="sym-866009"></a>

## FDMXDisplayClusterLightCardActorData::SetGain

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 360 · function

```
void FDMXDisplayClusterLightCardActorData::SetGain(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 360–363

```
362 Записывает в Gain значение FMath::Lerp(ValueRanges.MinGain, ValueRanges.MaxGain, NormalizedValue)
```

<a id="sym-866010"></a>

## FDMXDisplayClusterLightCardActorData::SetOpacity

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 365 · function

```
void FDMXDisplayClusterLightCardActorData::SetOpacity(double NormalizedValue)
```

Выполняет присваивание Opacity из NormalizedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в Opacity значение NormalizedValue
```

<a id="sym-866011"></a>

## FDMXDisplayClusterLightCardActorData::SetFeathering

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 370 · function

```
void FDMXDisplayClusterLightCardActorData::SetFeathering(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 370–373

```
372 Записывает в Feathering значение FMath::Lerp(ValueRanges.MinFeathering, ValueRanges.MaxFeathering, NormalizedValue)
```

<a id="sym-866012"></a>

## FDMXDisplayClusterLightCardActorData::SetAlphaGradientEnable

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 375 · function

```
void FDMXDisplayClusterLightCardActorData::SetAlphaGradientEnable(uint8 AlphaGradientEnableValue)
```

AST · строки 375–378

```
377 Записывает в bAlphaGradientEnable значение AlphaGradientEnableValue > DMX_MAX_VALUE / 2
```

<a id="sym-866013"></a>

## FDMXDisplayClusterLightCardActorData::SetStartingAlpha

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 380 · function

```
void FDMXDisplayClusterLightCardActorData::SetStartingAlpha(double NormalizedValue)
```

Выполняет присваивание StartingAlpha из NormalizedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–383

```
382 Записывает в StartingAlpha значение NormalizedValue
```

<a id="sym-866014"></a>

## FDMXDisplayClusterLightCardActorData::SetEndingAlpha

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 385 · function

```
void FDMXDisplayClusterLightCardActorData::SetEndingAlpha(double NormalizedValue)
```

Выполняет присваивание EndingAlpha из NormalizedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 385–388

```
387 Записывает в EndingAlpha значение NormalizedValue
```

<a id="sym-866015"></a>

## FDMXDisplayClusterLightCardActorData::SetGradientAngle

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 390 · function

```
void FDMXDisplayClusterLightCardActorData::SetGradientAngle(double NormalizedValue,const FDMXDisplayClusterLightCardActorDataValueRanges & ValueRanges)
```

AST · строки 390–393

```
392 Записывает в GradientAngle значение FMath::Lerp(ValueRanges.MinGradientAngle, ValueRanges.MaxGradientAngle, NormalizedValue)
```

<a id="sym-866016"></a>

## FDMXDisplayClusterLightCardActorData::IsDMXInputEnabled

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 395 · function

```
bool FDMXDisplayClusterLightCardActorData::IsDMXInputEnabled() const
```

AST · строки 395–395

```
395 Возвращает bDMXInput.IsSet() && bDMXInput.GetValue()
```

<a id="sym-866017"></a>

## FDMXDisplayClusterLightCardActorData::IsAlphaGradientEnabled

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 396 · function

```
bool FDMXDisplayClusterLightCardActorData::IsAlphaGradientEnabled() const
```

AST · строки 396–396

```
396 Возвращает bAlphaGradientEnable.IsSet() && bAlphaGradientEnable.GetValue()
```

<a id="sym-866018"></a>

## UDMXDisplayClusterLightCardComponent::OnRegister

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 425 · function

```
void UDMXDisplayClusterLightCardComponent::OnRegister()
```

AST · строки 425–433

```
427 Вызывает Super::OnRegister()
429 Если (!OnFixturePatchReceived.IsBound())
431   Вызывает OnFixturePatchReceived.AddDynamic(this, &UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch)
```

<a id="sym-866019"></a>

## UDMXDisplayClusterLightCardComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 435 · function

```
void UDMXDisplayClusterLightCardComponent::PostLoad()
```

AST · строки 435–443

```
437 Вызывает Super::PostLoad()
439 Если (!OnFixturePatchReceived.IsBound())
441   Вызывает OnFixturePatchReceived.AddDynamic(this, &UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch)
```

<a id="sym-866020"></a>

## UDMXDisplayClusterLightCardComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 446 · function

```
void UDMXDisplayClusterLightCardComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 446–461

```
448 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
451 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDMXComponent, FixturePatchRef))
453   Если (FixturePatchRef.GetFixturePatch())
455     Если (!OnFixturePatchReceived.IsBound())
457       Вызывает OnFixturePatchReceived.AddDynamic(this, &UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch)
```

<a id="sym-866021"></a>

## UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.cpp, строка 464 · function

```
void UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

AST · строки 464–635

```
466 Объявляет — using namespace UE::DMX::DMXDisplayClusterLightCardComponent::Private::AttributeNames;
468 Объявляет — ADisplayClusterLightCardActor* Actor = Cast<ADisplayClusterLightCardActor>(GetOwner());
469 Если (!Actor)
471   Завершает вызов без значения
474 Объявляет — bool bAccessDMXInputValueSuccess;
475 Объявляет — const uint8 DMXInputValue = FixturePatch->GetAttributeValue(Attribute_DMXInput, bAccessDMXInputValueSuccess);
476 Если (!bAccessDMXInputValueSuccess)
479   Завершает вызов без значения
482 Объявляет — FDMXDisplayClusterLightCardActorData ActorData;
483 Вызывает ActorData.SetDMXInput(DMXInputValue)
486 Если (!ActorData.IsDMXInputEnabled())
488   Завершает вызов без значения
491 Объявляет — const float* const DistanceFromCenterPtr = ValuePerAttribute.Map.Find(Attribute_DistanceFromCenter);
492 Если (DistanceFromCenterPtr)
494   Вызывает ActorData.SetDistanceFromCenter(*DistanceFromCenterPtr, ValueRanges)
497 Объявляет — const float* const LongitudePtr = ValuePerAttribute.Map.Find(Attribute_Pan);
498 Если (LongitudePtr)
500   Вызывает ActorData.SetLongitude(*LongitudePtr, ValueRanges, Actor->bIsUVLightCard)
503 Объявляет — const float* const LatitudePtr = ValuePerAttribute.Map.Find(Attribute_Tilt);
504 Если (LatitudePtr)
506   Вызывает ActorData.SetLatitude(*LatitudePtr, ValueRanges, Actor->bIsUVLightCard)
509 Объявляет — const float* const SpinPtr = ValuePerAttribute.Map.Find(Attribute_RotX);
510 Если (SpinPtr)
512   Вызывает ActorData.SetSpin(*SpinPtr, ValueRanges)
515 Объявляет — const float* const PitchPtr = ValuePerAttribute.Map.Find(Attribute_RotY);
516 Если (PitchPtr)
518   Вызывает ActorData.SetPitch(*PitchPtr, ValueRanges)
521 Объявляет — const float* const YawPtr = ValuePerAttribute.Map.Find(Attribute_RotZ);
522 Если (YawPtr)
524   Вызывает ActorData.SetYaw(*YawPtr, ValueRanges)
527 Объявляет — const float* const ScaleXPtr = ValuePerAttribute.Map.Find(Attribute_ScaleX);
528 Если (ScaleXPtr)
530   Вызывает ActorData.SetScaleX(*ScaleXPtr, ValueRanges)
533 Объявляет — const float* const ScaleYPtr = ValuePerAttribute.Map.Find(Attribute_ScaleY);
534 Если (ScaleYPtr)
536   Вызывает ActorData.SetScaleY(*ScaleYPtr, ValueRanges)
539 Объявляет — bool bAccessMaskValueSuccess;
540 Объявляет — const uint8 Mask = FixturePatch->GetAttributeValue(Attribute_Mask, bAccessMaskValueSuccess);
541 Если (bAccessMaskValueSuccess)
543   Вызывает ActorData.SetMask(Mask)
546 Объявляет — const float* const RedPtr = ValuePerAttribute.Map.Find(Attribute_Red);
547 Если (RedPtr)
549   Вызывает ActorData.SetColorR(*RedPtr)
552 Объявляет — const float* const GreenPtr = ValuePerAttribute.Map.Find(Attribute_Green);
553 Если (GreenPtr)
555   Вызывает ActorData.SetColorG(*GreenPtr)
558 Объявляет — const float* const BluePtr = ValuePerAttribute.Map.Find(Attribute_Blue);
559 Если (BluePtr)
561   Вызывает ActorData.SetColorB(*BluePtr)
564 Объявляет — const float* const AlphaPtr = ValuePerAttribute.Map.Find(Attribute_ColorAdd_Alpha);
565 Если (AlphaPtr)
567   Вызывает ActorData.SetColorA(*AlphaPtr)
570 Объявляет — const float* const CTCPtr = ValuePerAttribute.Map.Find(Attribute_CTC);
571 Если (CTCPtr)
573   Вызывает ActorData.SetTemperature(*CTCPtr, ValueRanges)
576 Объявляет — const float* const TintPtr = ValuePerAttribute.Map.Find(Attribute_Tint);
577 Если (TintPtr)
579   Вызывает ActorData.SetTint(*TintPtr, ValueRanges)
582 Объявляет — const float* const ExposurePtr = ValuePerAttribute.Map.Find(Attribute_Exposure);
583 Если (ExposurePtr)
585   Вызывает ActorData.SetExposure(*ExposurePtr, ValueRanges)
588 Объявляет — const float* const GainPtr = ValuePerAttribute.Map.Find(Attribute_Gain);
589 Если (GainPtr)
591   Вызывает ActorData.SetGain(*GainPtr, ValueRanges)
594 Объявляет — const float* const OpacityPtr = ValuePerAttribute.Map.Find(Attribute_Opacity);
595 Если (OpacityPtr)
597   Вызывает ActorData.SetOpacity(*OpacityPtr)
600 Объявляет — const float* const FeatheringPtr = ValuePerAttribute.Map.Find(Attribute_Feathering);
601 Если (FeatheringPtr)
603   Вызывает ActorData.SetFeathering(*FeatheringPtr, ValueRanges)
606 Объявляет — bool bAccessAlphaGradientEnableValueSuccess;
607 Объявляет — const int32 AlphaGradientEnableValue = FixturePatch->GetAttributeValue(Attribute_Alpha_Gradient_Enable, bAccessAlphaGradientEnableValueSuccess);
608 Если (bAccessAlphaGradientEnableValueSuccess)
610   Вызывает ActorData.SetAlphaGradientEnable(AlphaGradientEnableValue)
613 Если (ActorData.IsAlphaGradientEnabled())
615   Объявляет — const float* const StartingAlphaPtr = ValuePerAttribute.Map.Find(Attribute_StartingAlpha);
616   Если (StartingAlphaPtr)
618     Вызывает ActorData.SetStartingAlpha(*StartingAlphaPtr)
621   Объявляет — const float* const EndingAlphaPtr = ValuePerAttribute.Map.Find(Attribute_EndingAlpha);
622   Если (EndingAlphaPtr)
624     Вызывает ActorData.SetEndingAlpha(*EndingAlphaPtr)
627   Объявляет — const float* const GradientAnglePtr = ValuePerAttribute.Map.Find(Attribute_Gradient_Angle);
628   Если (GradientAnglePtr)
630     Вызывает ActorData.SetGradientAngle(*GradientAnglePtr, ValueRanges)
634 Вызывает ActorData.Apply(Actor)
```

<a id="sym-866022"></a>

## UDMXDisplayClusterLightCardComponent::OnRegister

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.h, строка 125 · prototype

```
void UDMXDisplayClusterLightCardComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0867.md#sym-866018)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-866023"></a>

## UDMXDisplayClusterLightCardComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.h, строка 126 · prototype

```
void UDMXDisplayClusterLightCardComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0867.md#sym-866019)

<a id="sym-866024"></a>

## UDMXDisplayClusterLightCardComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.h, строка 128 · prototype

```
void UDMXDisplayClusterLightCardComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0867.md#sym-866020)

<a id="sym-866025"></a>

## UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardComponent.h, строка 140 · prototype

```
void UDMXDisplayClusterLightCardComponent::OnLightCardReceivedDMXFromPatch(UDMXEntityFixturePatch * FixturePatch,const FDMXNormalizedAttributeValueMap & ValuePerAttribute)
```

[Разбор связанной реализации](symbols-0867.md#sym-866021)

Комментарий исходника

```
Called when the fixture patch received DMX
```

<a id="sym-866026"></a>

## FDMXDisplayClusterLightCardModule::StartupModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 11 · function

```
void FDMXDisplayClusterLightCardModule::StartupModule()
```

AST · строки 11–14

```
13 Вызывает IModularFeatures::Get().RegisterModularFeature(IDisplayClusterLightCardActorExtender::ModularFeatureName, this)
```

<a id="sym-866027"></a>

## FDMXDisplayClusterLightCardModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 16 · function

```
void FDMXDisplayClusterLightCardModule::ShutdownModule()
```

AST · строки 16–19

```
18 Вызывает IModularFeatures::Get().UnregisterModularFeature(IDisplayClusterLightCardActorExtender::ModularFeatureName, this)
```

<a id="sym-866028"></a>

## FDMXDisplayClusterLightCardModule::GetExtenderName

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 21 · function

```
FName FDMXDisplayClusterLightCardModule::GetExtenderName() const
```

AST · строки 21–24

```
23 Возвращает "DMXDisplayClusterLightCardExtender"
```

<a id="sym-866029"></a>

## FDMXDisplayClusterLightCardModule::GetAdditionalSubobjectClass

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 26 · function

```
TSubclassOf<UActorComponent> FDMXDisplayClusterLightCardModule::GetAdditionalSubobjectClass()
```

Возвращает результат UDMXDisplayClusterLightCardComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает UDMXDisplayClusterLightCardComponent::StaticClass()
```

<a id="sym-866030"></a>

## FDMXDisplayClusterLightCardModule::GetCategory

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 32 · function

```
FName FDMXDisplayClusterLightCardModule::GetCategory() const
```

AST · строки 32–35

```
34 Возвращает "DMX"
```

<a id="sym-866031"></a>

## FDMXDisplayClusterLightCardModule::ShouldShowSubcategories

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 39 · function

```
bool FDMXDisplayClusterLightCardModule::ShouldShowSubcategories() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-866032"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FDMXDisplayClusterLightCardModule,DMXDisplayClusterLightCard)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-866033"></a>

## FDMXDisplayClusterLightCardModule::StartupModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 17 · prototype

```
void FDMXDisplayClusterLightCardModule::StartupModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866026)

Комментарий исходника

```
~ Begin IModuleInterface inteface
```

<a id="sym-866034"></a>

## FDMXDisplayClusterLightCardModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 18 · prototype

```
void FDMXDisplayClusterLightCardModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866027)

<a id="sym-866035"></a>

## FDMXDisplayClusterLightCardModule::GetExtenderName

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 22 · prototype

```
FName FDMXDisplayClusterLightCardModule::GetExtenderName() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866028)

Комментарий исходника

```
~ Begin IDisplayClusterLightCardActorExtender interface
```

<a id="sym-866036"></a>

## FDMXDisplayClusterLightCardModule::GetAdditionalSubobjectClass

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 23 · prototype

```
TSubclassOf<UActorComponent> FDMXDisplayClusterLightCardModule::GetAdditionalSubobjectClass()
```

[Разбор связанной реализации](symbols-0867.md#sym-866029)

<a id="sym-866037"></a>

## FDMXDisplayClusterLightCardModule::GetCategory

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 25 · prototype

```
FName FDMXDisplayClusterLightCardModule::GetCategory() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866030)

<a id="sym-866038"></a>

## FDMXDisplayClusterLightCardModule::ShouldShowSubcategories

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/Private/DMXDisplayClusterLightCardModule.h, строка 26 · prototype

```
bool FDMXDisplayClusterLightCardModule::ShouldShowSubcategories() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866031)

<a id="sym-866039"></a>

## K2Node_CastPatchToTypeCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> K2Node_CastPatchToTypeCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<K2Node_CastPatchToTypeCustomization>()
```

<a id="sym-866040"></a>

## K2Node_CastPatchToTypeCustomization::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 23 · function

```
void K2Node_CastPatchToTypeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 23–70

```
26 Записывает в DetailLayout значение &InDetailLayout
27 Объявляет — UDEPRECATED_K2Node_CastPatchToType* Node = GetK2Node_CastPatchToType();
29 Объявляет — static const FName FixtureSettingsCategoryName = TEXT("Fixture Settings");
30 Вызывает InDetailLayout.EditCategory(FixtureSettingsCategoryName, FText::GetEmpty(), ECategoryPriority::Important)
31 Объявляет — IDetailCategoryBuilder& FunctionActionsCategory = InDetailLayout.EditCategory("DMXFunctionActions", LOCTEXT("FunctionActionCategoryName", "Function Actions"), ECategoryPriority::Important);
35 Операция — FunctionActionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ SNew( SBox ) .MaxDesiredWidth(300.f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked(this, &K2Node_CastPatchToTypeCustomization::ExposeAttributesClicked) .ToolTipText(LOCTEXT("ExposeAttributesButtonTooltip", "Expose Attributes to Node Pins")) .IsEnabled_Lambda([Node]() -> bool { return Node && !Node->IsExposed(); }) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ExposeAttributesButton", "Expose Attributes")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked(this, &K2Node_CastPatchToTypeCustomization::ResetAttributesClicked) .ToolTipText(LOCTEXT("ResetAttributesButtonTooltip", "Resets Attributes from Node Pins.")) .IsEnabled_Lambda([Node]() -> bool { return Node && Node->IsExposed(); }) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetEmitterButton", "Reset Attributes")) ] ] ] ]
```

<a id="sym-866041"></a>

## K2Node_CastPatchToTypeCustomization::CustomizeDetails::__anonf11948090102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 49 · function

```
bool K2Node_CastPatchToTypeCustomization::CustomizeDetails::__anonf11948090102()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [Node]
49 Возвращает Node && !Node->IsExposed()
```

<a id="sym-866042"></a>

## K2Node_CastPatchToTypeCustomization::CustomizeDetails::__anonf11948090202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 61 · function

```
bool K2Node_CastPatchToTypeCustomization::CustomizeDetails::__anonf11948090202()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [Node]
61 Возвращает Node && Node->IsExposed()
```

<a id="sym-866043"></a>

## K2Node_CastPatchToTypeCustomization::ExposeAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 72 · function

```
FReply K2Node_CastPatchToTypeCustomization::ExposeAttributesClicked()
```

AST · строки 72–88

```
74 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
76 Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedObjects.Num(); ++SelectedIndex)
78   Если (SelectedObjects[SelectedIndex].IsValid())
80     Если (UDEPRECATED_K2Node_CastPatchToType* Node = Cast<UDEPRECATED_K2Node_CastPatchToType>(SelectedObjects[SelectedIndex].Get()))
82       Вызывает Node->ExposeAttributes()
87 Возвращает FReply::Handled()
```

<a id="sym-866044"></a>

## K2Node_CastPatchToTypeCustomization::ResetAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 90 · function

```
FReply K2Node_CastPatchToTypeCustomization::ResetAttributesClicked()
```

AST · строки 90–98

```
92 Если (UDEPRECATED_K2Node_CastPatchToType* Node = GetK2Node_CastPatchToType())
94   Вызывает Node->ResetAttributes()
97 Возвращает FReply::Handled()
```

<a id="sym-866045"></a>

## K2Node_CastPatchToTypeCustomization::GetK2Node_CastPatchToType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.cpp, строка 100 · function

```
UDEPRECATED_K2Node_CastPatchToType * K2Node_CastPatchToTypeCustomization::GetK2Node_CastPatchToType() const
```

AST · строки 100–113

```
102 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
104 Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedObjects.Num(); ++SelectedIndex)
106   Если (SelectedObjects[SelectedIndex].IsValid())
108     Возвращает Cast<UDEPRECATED_K2Node_CastPatchToType>(SelectedObjects[SelectedIndex].Get())
112 Возвращает nullptr
```

<a id="sym-866046"></a>

## K2Node_CastPatchToTypeCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> K2Node_CastPatchToTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866039)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-866047"></a>

## K2Node_CastPatchToTypeCustomization::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.h, строка 20 · prototype

```
void K2Node_CastPatchToTypeCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0867.md#sym-866040)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-866048"></a>

## K2Node_CastPatchToTypeCustomization::ExposeAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.h, строка 23 · prototype

```
FReply K2Node_CastPatchToTypeCustomization::ExposeAttributesClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866043)

<a id="sym-866049"></a>

## K2Node_CastPatchToTypeCustomization::ResetAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.h, строка 25 · prototype

```
FReply K2Node_CastPatchToTypeCustomization::ResetAttributesClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866044)

<a id="sym-866050"></a>

## K2Node_CastPatchToTypeCustomization::GetK2Node_CastPatchToType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_CastPatchToTypeCustomization.h, строка 27 · prototype

```
UDEPRECATED_K2Node_CastPatchToType * K2Node_CastPatchToTypeCustomization::GetK2Node_CastPatchToType() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866045)

<a id="sym-866051"></a>

## FK2Node_GetDMXAttributeValuesCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FK2Node_GetDMXAttributeValuesCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FK2Node_GetDMXAttributeValuesCustomization>()
```

<a id="sym-866052"></a>

## FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 23 · function

```
void FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 23–67

```
25 Записывает в this->DetailLayout значение &InDetailLayout
26 Объявляет — UK2Node_GetDMXAttributeValues* Node = GetK2Node_DMXAttributeValues();
28 Объявляет — static const FName FixtureSettingsCategoryName = TEXT("Fixture Settings");
29 Вызывает InDetailLayout.EditCategory(FixtureSettingsCategoryName, FText::GetEmpty(), ECategoryPriority::Important)
30 Объявляет — IDetailCategoryBuilder& FunctionActionsCategory = InDetailLayout.EditCategory("DMXFunctionActions", LOCTEXT("FunctionActionCategoryName", "Function Actions"), ECategoryPriority::Important);
32 Операция — FunctionActionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ SNew( SBox ) .MaxDesiredWidth(300.f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked(this, &FK2Node_GetDMXAttributeValuesCustomization::ExposeAttributesClicked) .ToolTipText(LOCTEXT("ExposeAttributesButtonTooltip", "Expose Attributes to Node Pins")) .IsEnabled_Lambda([Node]() -> bool { return Node && !Node->IsExposed(); }) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ExposeAttributesButton", "Expose Attributes")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked(this, &FK2Node_GetDMXAttributeValuesCustomization::ResetAttributesClicked) .ToolTipText(LOCTEXT("ResetAttributesButtonTooltip", "Resets Attributes from Node Pins.")) .IsEnabled_Lambda([Node]() -> bool { return Node && Node->IsExposed(); }) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetEmitterButton", "Reset Attributes")) ] ] ] ]
```

<a id="sym-866053"></a>

## FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails::__anon194034160102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 46 · function

```
bool FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails::__anon194034160102()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [Node]
46 Возвращает Node && !Node->IsExposed()
```

<a id="sym-866054"></a>

## FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails::__anon194034160202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 58 · function

```
bool FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails::__anon194034160202()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [Node]
58 Возвращает Node && Node->IsExposed()
```

<a id="sym-866055"></a>

## FK2Node_GetDMXAttributeValuesCustomization::ExposeAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 69 · function

```
FReply FK2Node_GetDMXAttributeValuesCustomization::ExposeAttributesClicked()
```

AST · строки 69–85

```
71 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
73 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
75   Если (SelectedObjects[Idx].IsValid())
77     Если (UK2Node_GetDMXAttributeValues* K2Node_GetDMXAttributeValues = Cast<UK2Node_GetDMXAttributeValues>(SelectedObjects[Idx].Get()))
79       Вызывает K2Node_GetDMXAttributeValues->ExposeAttributes()
84 Возвращает FReply::Handled()
```

<a id="sym-866056"></a>

## FK2Node_GetDMXAttributeValuesCustomization::ResetAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 87 · function

```
FReply FK2Node_GetDMXAttributeValuesCustomization::ResetAttributesClicked()
```

AST · строки 87–95

```
89 Если (UK2Node_GetDMXAttributeValues* K2Node_GetDMXAttributeValues = GetK2Node_DMXAttributeValues())
91   Вызывает K2Node_GetDMXAttributeValues->ResetAttributes()
94 Возвращает FReply::Handled()
```

<a id="sym-866057"></a>

## FK2Node_GetDMXAttributeValuesCustomization::GetK2Node_DMXAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.cpp, строка 97 · function

```
UK2Node_GetDMXAttributeValues * FK2Node_GetDMXAttributeValuesCustomization::GetK2Node_DMXAttributeValues() const
```

AST · строки 97–110

```
99 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout->GetSelectedObjects();
101 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
103   Если (SelectedObjects[Idx].IsValid())
105     Возвращает Cast<UK2Node_GetDMXAttributeValues>(SelectedObjects[Idx].Get())
109 Возвращает nullptr
```

<a id="sym-866058"></a>

## FK2Node_GetDMXAttributeValuesCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FK2Node_GetDMXAttributeValuesCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866051)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-866059"></a>

## FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.h, строка 20 · prototype

```
void FK2Node_GetDMXAttributeValuesCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0867.md#sym-866052)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-866060"></a>

## FK2Node_GetDMXAttributeValuesCustomization::ExposeAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.h, строка 24 · prototype

```
FReply FK2Node_GetDMXAttributeValuesCustomization::ExposeAttributesClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866055)

Комментарий исходника

```
Handles the Expose button's on click event
```

<a id="sym-866061"></a>

## FK2Node_GetDMXAttributeValuesCustomization::ResetAttributesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.h, строка 27 · prototype

```
FReply FK2Node_GetDMXAttributeValuesCustomization::ResetAttributesClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866056)

Комментарий исходника

```
Handles the Reset button's on click event
```

<a id="sym-866062"></a>

## FK2Node_GetDMXAttributeValuesCustomization::GetK2Node_DMXAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Customizations/K2Node_GetDMXAttributeValuesCustomization.h, строка 30 · prototype

```
UK2Node_GetDMXAttributeValues * FK2Node_GetDMXAttributeValuesCustomization::GetK2Node_DMXAttributeValues() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866057)

Комментарий исходника

```
Get the pointer to GetDMXAttributeValues node
```

<a id="sym-866063"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXBlueprintGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-866064"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogDMXBlueprintGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-866065"></a>

## FDMXBlueprintGraphModule::StartupModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 22 · function

```
void FDMXBlueprintGraphModule::StartupModule()
```

AST · строки 22–30

```
24 Записывает в DMXGraphPanelPinFactory значение MakeShared<FDMXGraphPanelPinFactory>()
25 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(DMXGraphPanelPinFactory)
27 Вызывает RegisterObjectCustomizations()
29 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddRaw(this, &FDMXBlueprintGraphModule::OnFixtureTypeChanged)
```

<a id="sym-866066"></a>

## FDMXBlueprintGraphModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 32 · function

```
void FDMXBlueprintGraphModule::ShutdownModule()
```

AST · строки 32–50

```
34 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(DMXGraphPanelPinFactory)
36 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
38   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
41   Перебор — for (const FName& ClassName : RegisteredClassNames)
43     Вызывает PropertyModule.UnregisterCustomClassLayout(ClassName)
46   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
49 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().RemoveAll(this)
```

<a id="sym-866067"></a>

## FDMXBlueprintGraphModule::RegisterObjectCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 52 · function

```
void FDMXBlueprintGraphModule::RegisterObjectCustomizations()
```

AST · строки 52–58

```
54 Вызывает RegisterCustomClassLayout(UK2Node_GetDMXAttributeValues::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FK2Node_GetDMXAttributeValuesCustomization::MakeInstance))
56 Вызывает RegisterCustomClassLayout(UDEPRECATED_K2Node_CastPatchToType::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&K2Node_CastPatchToTypeCustomization::MakeInstance))
```

<a id="sym-866068"></a>

## FDMXBlueprintGraphModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 60 · function

```
void FDMXBlueprintGraphModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 60–69

```
62 Вызывает check(ClassName != NAME_None)
64 Вызывает RegisteredClassNames.Add(ClassName)
66 Объявляет — static FName PropertyEditor("PropertyEditor");
67 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
68 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, DetailLayoutDelegate)
```

<a id="sym-866069"></a>

## FDMXBlueprintGraphModule::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXBlueprintGraphModule.cpp, строка 71 · function

```
void FDMXBlueprintGraphModule::OnFixtureTypeChanged(const UDMXEntityFixtureType * InFixtureType)
```

AST · строки 71–80

```
73 Цикл — for (TObjectIterator<UK2Node_GetDMXAttributeValues> It(RF_Transient | RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
75   Если (It->HasValidBlueprint())
77     Вызывает It->OnFixtureTypeChanged(InFixtureType)
```

<a id="sym-866070"></a>

## FDMXGraphPanelPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/DMXGraphPanelPinFactory.cpp, строка 20 · function

```
TSharedPtr<class SGraphPin> FDMXGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 20–52

```
22 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
24   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
26     Если (PinStructType->IsChildOf(FDMXFixtureCategory::StaticStruct()))
28       Возвращает SNew(SDMXFixtureCategoryGraphPin, InPin)
30     Иначе
30       Если (PinStructType->IsChildOf(FDMXAttributeName::StaticStruct()))
32         Возвращает SNew(SDMXAttributeNameGraphPin, InPin)
34       Иначе
34         Если (PinStructType->IsChildOf(FDMXEntityReference::StaticStruct()))
36           Возвращает SNew(SDMXEntityReferenceGraphPin, InPin)
40 Иначе
40   Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
42     Если (UClass* PinObjectType = Cast<UClass>(InPin->PinType.PinSubCategoryObject.Get()))
44       Если (PinObjectType->IsChildOf(UDMXEntity::StaticClass()))
46         Возвращает SNew(SNullGraphPin, InPin)
51 Возвращает FGraphPanelPinFactory::CreatePin(InPin)
```

<a id="sym-866071"></a>

## UDEPRECATED_K2Node_CastPatchToType::UDEPRECATED_K2Node_CastPatchToType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 32 · function

```
UDEPRECATED_K2Node_CastPatchToType::UDEPRECATED_K2Node_CastPatchToType()
```

AST · строки 32–36

```
34 Записывает в bIsEditable значение true
35 Записывает в bIsExposed значение false
```

<a id="sym-866072"></a>

## operator <<

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 43 · function

```
FArchive & operator <<(FArchive & Ar,FUserPinInfo & Info)
```

Границы Ctags · строки 43–91

```
45 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
47 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PinsStoreFName)
49   Операция — Ar << Info.PinName
51 Иначе
53   Объявляет — FString PinNameStr;
54   Операция — Ar << PinNameStr
55   Записывает в Info.PinName значение *PinNameStr
58 Если (Ar.UEVer() >= VER_UE4_SERIALIZE_PINTYPE_CONST)
60   Вызывает Info.PinType.Serialize(Ar)
61   Операция — Ar << Info.DesiredPinDirection
63 Иначе
65   Вызывает check(Ar.IsLoading())
67   Объявляет — bool bIsArray = (Info.PinType.ContainerType == EPinContainerType::Array);
68   Операция — Ar << bIsArray
70   Объявляет — bool bIsReference = Info.PinType.bIsReference;
71   Операция — Ar << bIsReference
73   Записывает в Info.PinType.ContainerType значение (bIsArray ? EPinContainerType::Array : EPinContainerType::None)
74   Записывает в Info.PinType.bIsReference значение bIsReference
76   Объявляет — FString PinCategoryStr;
77   Объявляет — FString PinSubCategoryStr;
79   Операция — Ar << PinCategoryStr
80   Операция — Ar << PinSubCategoryStr
82   Записывает в Info.PinType.PinCategory значение *PinCategoryStr
83   Записывает в Info.PinType.PinSubCategory значение *PinSubCategoryStr
85   Операция — Ar << Info.PinType.PinSubCategoryObject
88 Операция — Ar << Info.PinDefaultValue
90 Возвращает Ar
```

<a id="sym-866073"></a>

## UDEPRECATED_K2Node_CastPatchToType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 99 · function

```
void UDEPRECATED_K2Node_CastPatchToType::Serialize(FArchive & Ar)
```

AST · строки 99–198

```
101 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
104 Если (Ar.IsSaving() && !UE::IsSavingPackage())
106   Если (Ar.IsObjectReferenceCollector() || Ar.Tell() < 0)
109     Вызывает FixupPinStringDataReferences(&Ar)
114 Вызывает UEdGraphNode::Serialize(Ar)
116 Если (Ar.IsLoading() && ((Ar.GetPortFlags() & PPF_Duplicate) == 0))
119   Вызывает FixupPinDefaultValues()
121   Если (GIsEditor)
124     Вызывает FixupPinStringDataReferences(nullptr)
129 Объявляет — TArray<FUserPinInfo> SerializedItems;
131 Если (Ar.IsLoading())
133   Операция — Ar << SerializedItems
135   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
137   Вызывает UserDefinedPins.Empty(SerializedItems.Num())
139   Цикл — for (int32 Index = 0; Index < SerializedItems.Num(); ++Index)
141     Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShareable(new FUserPinInfo(SerializedItems[Index]));
143     Объявляет — const bool bValidateConstRefPinTypes = Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::EditableEventsUseConstRefParameters && ShouldUseConstRefParams();
146     Если (UEdGraphPin* NodePin = FindPin(PinInfo->PinName))
151       Если (PinInfo->DesiredPinDirection != NodePin->Direction && FindPin(PinInfo->PinName, PinInfo->DesiredPinDirection) == nullptr)
153         Записывает в PinInfo->DesiredPinDirection значение NodePin->Direction
157       Если (bValidateConstRefPinTypes)
160         Если (!NodePin->PinType.bIsConst && NodePin->Direction == EGPD_Output && !K2Schema->IsExecPin(*NodePin) && !K2Schema->IsDelegateCategory(NodePin->PinType.PinCategory))
166           Записывает в NodePin->PinType.bIsConst значение NodePin->PinType.IsArray() || NodePin->PinType.bIsReference
169           Записывает в PinInfo->PinType.bIsConst значение NodePin->PinType.bIsConst
175     Вызывает UserDefinedPins.Add(PinInfo)
178 Иначе
178   Если (Ar.IsSaving())
180     Вызывает SerializedItems.Empty(UserDefinedPins.Num())
182     Цикл — for (int32 PinsIndex = 0; PinsIndex < UserDefinedPins.Num(); ++PinsIndex)
184       Вызывает SerializedItems.Add(*(UserDefinedPins[PinsIndex].Get()))
187     Операция — Ar << SerializedItems
189   Иначе
193     Перебор — for (TSharedPtr<FUserPinInfo>& PinInfo : UserDefinedPins)
195       Операция — Ar << *PinInfo
```

<a id="sym-866074"></a>

## UDEPRECATED_K2Node_CastPatchToType::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 201 · function

```
void UDEPRECATED_K2Node_CastPatchToType::AllocateDefaultPins()
```

AST · строки 201–226

```
203 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
205 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
206 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, TEXT("Success"))
207 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, TEXT("Failure"))
210 Объявляет — UEdGraphPin* InPin_FixturePatch = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UDMXEntityFixturePatch::StaticClass(), InputPinName_FixturePatch);
211 Вызывает K2Schema->ConstructBasicPinTooltip(*InPin_FixturePatch, LOCTEXT("InputDMXFixturePatchPin", "Get the fixture patch reference."), InPin_FixturePatch->PinToolTip)
213 Объявляет — UEdGraphPin* InPin_FixtureTypeRef = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FDMXEntityFixtureTypeRef::StaticStruct(), InputPinName_FixtureTypeRef);
214 Вызывает K2Schema->ConstructBasicPinTooltip(*InPin_FixtureTypeRef, LOCTEXT("InputDMXFixtureTypePin", "Get the fixture Type reference."), InPin_FixtureTypeRef->PinToolTip)
215 Записывает в InPin_FixtureTypeRef->bNotConnectable значение true
218 Объявляет — FCreatePinParams PinParams_OutputAttributes;
219 Записывает в PinParams_OutputAttributes.ContainerType значение EPinContainerType::Map
220 Записывает в PinParams_OutputAttributes.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Int
222 Объявляет — UEdGraphPin* OutputPin_AttributesMapPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FDMXAttributeName::StaticStruct(), OutputPinName_AttributesMap, PinParams_OutputAttributes);
223 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputPin_AttributesMapPin, LOCTEXT("OutputPin_FixtureTypeAttributesMap", "FixtureTypeAttributesMap"), OutputPin_AttributesMapPin->PinToolTip)
225 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-866075"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 228 · function

```
FText UDEPRECATED_K2Node_CastPatchToType::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Cast Fixture Patch to Fixture Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает LOCTEXT("TooltipText", "Cast Fixture Patch to Fixture Type")
```

<a id="sym-866076"></a>

## UDEPRECATED_K2Node_CastPatchToType::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 233 · function

```
void UDEPRECATED_K2Node_CastPatchToType::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST с фрагментами · строки 233–494

```
235 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
237 Объявляет — UEdGraphPin* MeIn_FixturePatch = FindPin(InputPinName_FixturePatch);
238 Если (MeIn_FixturePatch == nullptr)
240   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFixturePatchPin", "FixturePatch: Pin doesn't exists. @@").ToString(), this)
241   Завершает вызов без значения
244 Объявляет — UEdGraphPin* MeIn_FixtureTypeRef = FindPin(InputPinName_FixtureTypeRef);
245 Если (MeIn_FixtureTypeRef == nullptr)
247   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFixtureTypePin", "FixtureType: Pin doesn't exists. @@").ToString(), this)
248   Завершает вызов без значения
251 Объявляет — UEdGraphPin* MeIn_Exec = GetExecPin();
253 Объявляет — UEdGraphPin* MeOut_ThenSuccess = FindPin(TEXT("Success"));
254 Если (MeOut_ThenSuccess == nullptr)
256   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSuccessPin", "Success: Pin doesn't exists. @@").ToString(), this)
257   Завершает вызов без значения
260 Объявляет — UEdGraphPin* MeOut_ThenFailure = FindPin(TEXT("Failure"));
261 Если (MeOut_ThenFailure == nullptr)
263   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFailurePin", "Failure: Pin doesn't exists. @@").ToString(), this)
264   Завершает вызов без значения
267 Объявляет — UEdGraphPin* MeOut_AttributesMap = FindPin(OutputPinName_AttributesMap);
268 Если (MeOut_AttributesMap == nullptr)
270   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("AttributesMapPin", "Failure: Pin doesn't exists. @@").ToString(), this)
271   Завершает вызов без значения
274 Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
277 Объявляет — UEdGraphPin* LastThenPin = nullptr;
281 Объявляет — FName FunName_GetDMXSubsystem = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetDMXSubsystem_Callable);
282 Объявляет — UK2Node_CallFunction* DMXSubsystem_Node = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
283 Вызывает DMXSubsystem_Node->FunctionReference.SetExternalMember(FunName_GetDMXSubsystem, UDMXSubsystem::StaticClass())
284 Вызывает DMXSubsystem_Node->AllocateDefaultPins()
287 Вызывает CompilerContext.MovePinLinksToIntermediate(*MeIn_Exec, *DMXSubsystem_Node->GetExecPin())
289 Объявляет — UEdGraphPin* DMXSubsytem_ReturnValue = DMXSubsystem_Node->GetReturnValuePin();
290 Записывает в LastThenPin значение DMXSubsystem_Node->GetThenPin()
293 Объявляет — FName FunName_IsPatchOfType = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, PatchIsOfSelectedType);
294 Объявляет — const UFunction* Fun_IsPatchOfType = FindUField<UFunction>(UDMXSubsystem::StaticClass(), FunName_IsPatchOfType);
295 Вызывает check(nullptr != Fun_IsPatchOfType)
297 Объявляет — UK2Node_CallFunction * PatchIsOfType_Node = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
298 Вызывает PatchIsOfType_Node->SetFromFunction(Fun_IsPatchOfType)
299 Вызывает PatchIsOfType_Node->AllocateDefaultPins()
301 Вызывает K2Schema->TryCreateConnection(LastThenPin, PatchIsOfType_Node->GetExecPin())
302 Вызывает K2Schema->TryCreateConnection(PatchIsOfType_Node->FindPin(UEdGraphSchema_K2::PN_Self), DMXSubsytem_ReturnValue)
304 Объявляет — UEdGraphPin* PatchIsOfType_IN_FixturePatch = PatchIsOfType_Node->FindPin(TEXT("InFixturePatch"));
305 Если (PatchIsOfType_IN_FixturePatch == nullptr)
307   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
308   Завершает вызов без значения
311 Объявляет — UEdGraphPin* PatchIsOfType_IN_FixtureTypeRef = PatchIsOfType_Node->FindPin(TEXT("RefTypeValue"));
312 Если (PatchIsOfType_IN_FixtureTypeRef == nullptr)
314   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
315   Завершает вызов без значения
318 Вызывает CompilerContext.CopyPinLinksToIntermediate(*MeIn_FixturePatch, *PatchIsOfType_IN_FixturePatch)
320 Объявляет — UEdGraphPin* FixturePatchPin = FindPin(InputPinName_FixtureTypeRef);
321 Если (FixturePatchPin == nullptr)
323   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InFixtureTypePin", "FixtureType: Pin doesn't exists. @@").ToString(), this)
324   Завершает вызов без значения
327 Вызывает K2Schema->TrySetDefaultValue(*PatchIsOfType_IN_FixtureTypeRef, FixturePatchPin->DefaultValue)
328 Если (PatchIsOfType_IN_FixturePatch == nullptr)
330   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
331   Завершает вызов без значения
334 Объявляет — UEdGraphPin* PatchIsOfType_Out_Result = PatchIsOfType_Node->GetReturnValuePin();
336 Записывает в LastThenPin значение PatchIsOfType_Node->GetThenPin()
339 Объявляет — UK2Node_IfThenElse* Branch_Node = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
340 Вызывает Branch_Node->AllocateDefaultPins()
342 Объявляет — UEdGraphPin* Branch_In_Condition = Branch_Node->FindPin(UEdGraphSchema_K2::PN_Condition);
343 Если (Branch_In_Condition == nullptr)
345   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ConditionPin", "Condition: Pin doesn't exists. @@").ToString(), this)
346   Завершает вызов без значения
349 Вызывает K2Schema->TryCreateConnection(Branch_In_Condition, PatchIsOfType_Out_Result)
351 Вызывает K2Schema->TryCreateConnection(Branch_Node->GetExecPin(), LastThenPin)
353 Вызывает CompilerContext.MovePinLinksToIntermediate(*MeOut_ThenFailure, *Branch_Node->GetElsePin())
355 Записывает в LastThenPin значение Branch_Node->GetThenPin()
358 Объявляет — static const FName FuncName_GetFunctionsMap = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFunctionsMap);
359 Объявляет — UFunction* FuncPtr_GetFunctionsMap = FindUField<UFunction>(UDMXSubsystem::StaticClass(), FuncName_GetFunctionsMap);
360 Вызывает check(FuncPtr_GetFunctionsMap)
362 Объявляет — UK2Node_CallFunction* GetFunctionsMap_Node = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
363 Вызывает GetFunctionsMap_Node->SetFromFunction(FuncPtr_GetFunctionsMap)
364 Вызывает GetFunctionsMap_Node->AllocateDefaultPins()
366 Объявляет — UEdGraphPin* GetAttributesMap_In_Self = GetFunctionsMap_Node->FindPin(UEdGraphSchema_K2::PN_Self);
367 Если (GetAttributesMap_In_Self == nullptr)
369   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
370   Завершает вызов без значения
373 Объявляет — UEdGraphPin* GetAttributesMap_In_Exec = GetFunctionsMap_Node->GetExecPin();
374 Объявляет — UEdGraphPin* GetAttributesMap_In_FixturePatch = GetFunctionsMap_Node->FindPin(TEXT("InFixturePatch"));
375 Если (GetAttributesMap_In_FixturePatch == nullptr)
377   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
378   Завершает вызов без значения
381 Объявляет — UEdGraphPin* GetAttributesMap_InOut_AttributesMap = GetFunctionsMap_Node->FindPin(TEXT("OutAttributesMap"));
382 Если (GetAttributesMap_InOut_AttributesMap == nullptr)
384   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("OutAttributesMapPin", "OutAttributesMap: Pin doesn't exists. @@").ToString(), this)
385   Завершает вызов без значения
388 Объявляет — UEdGraphPin* GetAttributesMap_Out_Then = GetFunctionsMap_Node->GetThenPin();
391 Вызывает K2Schema->TryCreateConnection(GetAttributesMap_In_Self, DMXSubsytem_ReturnValue)
392 Вызывает CompilerContext.CopyPinLinksToIntermediate(*MeIn_FixturePatch, *GetAttributesMap_In_FixturePatch)
393 Вызывает K2Schema->TryCreateConnection(LastThenPin, GetAttributesMap_In_Exec)
396 Вызывает CompilerContext.MovePinLinksToIntermediate(*MeOut_AttributesMap, *GetAttributesMap_InOut_AttributesMap)
397 Записывает в LastThenPin значение GetAttributesMap_Out_Then
399 Если (UserDefinedPins.Num() > 0)
401   Объявляет — TArray<UEdGraphPin*> Map_OUT_Ints;
402   Объявляет — TArray<UEdGraphPin*> Map_IN_Names;
405   Перебор — for (const TSharedPtr<FUserPinInfo>& PinInfo : UserDefinedPins)
407     Объявляет — UEdGraphPin* Pin = FindPin(PinInfo->PinName);
408     Если (Pin != nullptr)
410       Если (Pin->Direction == EGPD_Output)
412         Вызывает Map_OUT_Ints.Add(Pin)
414       Иначе
414         Если (Pin->Direction == EGPD_Input)
416           Вызывает Map_IN_Names.Add(Pin)
419     Иначе
421       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("UserDefinedPin", "UserDefined: Pin doesn't exists. @@").ToString(), this)
422       Завершает вызов без значения
426   Вызывает check(Map_OUT_Ints.Num() == Map_IN_Names.Num())
428   Цикл — for (int32 PairIndex = 0; PairIndex < Map_IN_Names.Num(); ++PairIndex)
430     Объявляет — UEdGraphPin* IN_FuncName = Map_IN_Names[PairIndex];
431     Объявляет — UEdGraphPin* OUT_FuncInt = Map_OUT_Ints[PairIndex];
433     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName FuncName_GetAttributesValue = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFunctionsValue);
435     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UFunction* FuncPtr_GetAttributesValue = FindUField<UFunction>(UDMXSubsystem::StaticClass(), FuncName_GetAttributesValue);
438     Вызывает check(FuncPtr_GetAttributesValue)
440     Объявляет — UK2Node_CallFunction* GetAttributesValue_Node = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
441     Вызывает GetAttributesValue_Node->SetFromFunction(FuncPtr_GetAttributesValue)
442     Вызывает GetAttributesValue_Node->AllocateDefaultPins()
444     Объявляет — UEdGraphPin* GetAttributesValue_In_Self = GetAttributesValue_Node->FindPin(UEdGraphSchema_K2::PN_Self);
445     Если (GetAttributesValue_In_Self == nullptr)
447       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("SelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
448       Завершает вызов без значения
451     Объявляет — UEdGraphPin* GetAttributesValue_In_Exec = GetAttributesValue_Node->GetExecPin();
452     Объявляет — UEdGraphPin* GetAttributesValue_In_FunctionAttribute = GetAttributesValue_Node->FindPin(TEXT("FunctionAttributeName"));
453     Если (GetAttributesValue_In_FunctionAttribute == nullptr)
455       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("FunctionAttributeNamePin", "FunctionAttributeName: Pin doesn't exists. @@").ToString(), this)
456       Завершает вызов без значения
459     Объявляет — UEdGraphPin* GetAttributesValue_In_InAttributesMapPin = GetAttributesValue_Node->FindPin(TEXT("InAttributesMap"));
460     Если (GetAttributesValue_In_InAttributesMapPin == nullptr)
462       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InAttributesMapPin", "InAttributesMap: Pin doesn't exists. @@").ToString(), this)
463       Завершает вызов без значения
466     Объявляет — UEdGraphPin* GetAttributesValue_Out_ReturnValue = GetAttributesValue_Node->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
467     Если (GetAttributesValue_Out_ReturnValue == nullptr)
469       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ReturnPin", "Return: Pin doesn't exists. @@").ToString(), this)
470       Завершает вызов без значения
473     Объявляет — UEdGraphPin* GetAttributesValue_Out_Then= GetAttributesValue_Node->GetThenPin();
476     Вызывает K2Schema->TryCreateConnection(GetAttributesValue_In_Self, DMXSubsytem_ReturnValue)
477     Вызывает CompilerContext.MovePinLinksToIntermediate(*IN_FuncName, *GetAttributesValue_In_FunctionAttribute)
480     Вызывает K2Schema->TryCreateConnection(GetAttributesValue_In_InAttributesMapPin, GetAttributesMap_InOut_AttributesMap)
481     Вызывает CompilerContext.MovePinLinksToIntermediate(*OUT_FuncInt, *GetAttributesValue_Out_ReturnValue)
484     Вызывает K2Schema->TryCreateConnection(LastThenPin, GetAttributesValue_In_Exec)
485     Записывает в LastThenPin значение GetAttributesValue_Out_Then
488   Вызывает CompilerContext.MovePinLinksToIntermediate(*MeOut_ThenSuccess, *LastThenPin)
490 Иначе
492   Вызывает CompilerContext.MovePinLinksToIntermediate(*MeOut_ThenSuccess, *LastThenPin)
```

<a id="sym-866077"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 496 · function

```
void UDEPRECATED_K2Node_CastPatchToType::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 496–506

```
498 Объявляет — UClass* ActionKey = GetClass();
499 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
501   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
502   Вызывает check(NodeSpawner != nullptr)
504   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-866078"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 508 · function

```
FText UDEPRECATED_K2Node_CastPatchToType::GetMenuCategory() const
```

Возвращает результат FText::FromString с аргументами DMX_K2_CATEGORY_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает FText::FromString(DMX_K2_CATEGORY_NAME)
```

<a id="sym-866079"></a>

## UDEPRECATED_K2Node_CastPatchToType::NotifyPinConnectionListChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 513 · function

```
void UDEPRECATED_K2Node_CastPatchToType::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::NotifyPinConnectionListChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Super::NotifyPinConnectionListChanged(Pin)
```

<a id="sym-866080"></a>

## UDEPRECATED_K2Node_CastPatchToType::CreatePinFromUserDefinition

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 519 · function

```
UEdGraphPin * UDEPRECATED_K2Node_CastPatchToType::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

AST · строки 519–531

```
521 Объявляет — UEdGraphPin* NewPin = CreatePin(NewPinInfo->DesiredPinDirection, NewPinInfo->PinType, NewPinInfo->PinName);
522 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
523 Вызывает Schema->SetPinAutogeneratedDefaultValue(NewPin, NewPinInfo->PinDefaultValue)
525 Если (NewPinInfo->DesiredPinDirection == EEdGraphPinDirection::EGPD_Input)
527   Записывает в NewPin->bHidden значение true
530 Возвращает NewPin
```

<a id="sym-866081"></a>

## UDEPRECATED_K2Node_CastPatchToType::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 533 · function

```
bool UDEPRECATED_K2Node_CastPatchToType::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

AST · строки 533–543

```
535 Если (Super::ModifyUserDefinedPinDefaultValue(PinInfo, NewDefaultValue))
537   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
538   Вызывает K2Schema->HandleParameterDefaultValueChanged(this)
540   Возвращает true
542 Возвращает false
```

<a id="sym-866082"></a>

## UDEPRECATED_K2Node_CastPatchToType::ExposeAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 545 · function

```
void UDEPRECATED_K2Node_CastPatchToType::ExposeAttributes()
```

AST · строки 545–601

```
547 Вызывает ResetAttributes()
549 Если (bIsExposed && UserDefinedPins.Num())
551   Завершает вызов без значения
554 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
556 Если (const UDMXEntityFixtureType* SelectedFixtureType = GetSelectedFixtureType())
558   Перебор — for(const FDMXFixtureMode& Mode : SelectedFixtureType->Modes)
560     Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
562       Объявляет — FDMXAttributeName AttributeName = Function.Attribute;
564       Если (AttributeName.Name.IsNone())
566         Переходит к следующей итерации — continue;
569       Объявляет — FString EnumString = StaticEnum<EDMXFixtureSignalFormat>()->GetDisplayNameTextByIndex((int64)Function.DataType).ToString();
570       Объявляет — FString PinFunctionName = *FString::Printf(TEXT("%s_%s"), *Function.Attribute.Name.ToString(), *EnumString);
573       Объявляет — FEdGraphPinType PinType;
574       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
575       Объявляет — UEdGraphPin* Pin = CreateUserDefinedPin(*PinFunctionName, PinType, EGPD_Output);
580       Объявляет — FEdGraphPinType PinType;
581       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
582       Объявляет — UEdGraphPin* Pin = CreateUserDefinedPin(*(PinFunctionName + FString("_Input")), PinType, EGPD_Input);
583       Вызывает Schema->TrySetDefaultValue(*Pin, Function.Attribute.Name.ToString())
586       Объявляет — UBlueprint* BP = GetBlueprint();
587       Если (!BP->bBeingCompiled)
589         Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
594   Вызывает Modify()
595   Записывает в bIsExposed значение true
597 Иначе
599   Вызывает ResetAttributes()
```

<a id="sym-866083"></a>

## UDEPRECATED_K2Node_CastPatchToType::ResetAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 603 · function

```
void UDEPRECATED_K2Node_CastPatchToType::ResetAttributes()
```

AST · строки 603–621

```
605 Если (bIsExposed)
608   Цикл с условием — while(UserDefinedPins.Num())
610     Объявляет — TSharedPtr<FUserPinInfo> Pin = UserDefinedPins[0];
611     Вызывает RemoveUserDefinedPin(Pin)
614   Записывает в bDisableOrphanPinSaving значение true
616   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
617   Вызывает K2Schema->HandleParameterDefaultValueChanged(this)
620 Записывает в bIsExposed значение false
```

<a id="sym-866084"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetSelectedFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 623 · function

```
UDMXEntityFixtureType * UDEPRECATED_K2Node_CastPatchToType::GetSelectedFixtureType()
```

AST · строки 623–648

```
625 Объявляет — UEdGraphPin* InPin_FixtureTypeRef = FindPin(InputPinName_FixtureTypeRef);
626 Если (InPin_FixtureTypeRef == nullptr)
628   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No FixtureTypePin found"))
629   Возвращает nullptr
632 Если (InPin_FixtureTypeRef->DefaultValue.Len() && InPin_FixtureTypeRef->LinkedTo.Num() == 0)
634   Объявляет — FString StringValue = InPin_FixtureTypeRef->DefaultValue;
636   Объявляет — FDMXEntityFixtureTypeRef FixtureTypeRef;
638   Вызывает FDMXEntityReference::StaticStruct() ->ImportText(*StringValue, &FixtureTypeRef, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXEntityReference::StaticStruct()->GetName())
641   Если (FixtureTypeRef.DMXLibrary != nullptr)
643     Возвращает FixtureTypeRef.GetFixtureType()
647 Возвращает nullptr
```

<a id="sym-866085"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetFixturePatchValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_CastPatchToType.cpp, строка 650 · function

```
FString UDEPRECATED_K2Node_CastPatchToType::GetFixturePatchValueAsString() const
```

AST · строки 650–676

```
652 Объявляет — UEdGraphPin* FixturePatchPin = FindPin(InputPinName_FixtureTypeRef);
654 Объявляет — FString PatchRefString;
656 Если (FixturePatchPin == nullptr)
658   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No FixturePatchPin found"))
659   Возвращает PatchRefString
665 Если (FixturePatchPin->LinkedTo.Num() == 0)
667   Записывает в PatchRefString значение FixturePatchPin->GetDefaultAsString()
670 Иначе
672   Записывает в PatchRefString значение FixturePatchPin->LinkedTo[0]->GetDefaultAsString()
675 Возвращает PatchRefString
```

<a id="sym-866086"></a>

## UK2Node_GetDMXAttributeValues::UK2Node_GetDMXAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 26 · function

```
UK2Node_GetDMXAttributeValues::UK2Node_GetDMXAttributeValues()
```

AST · строки 26–30

```
28 Записывает в bIsEditable значение true
29 Записывает в bIsExposed значение false
```

<a id="sym-866087"></a>

## UK2Node_GetDMXAttributeValues::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 32 · function

```
void UK2Node_GetDMXAttributeValues::OnFixturePatchChanged()
```

AST · строки 32–39

```
35 Если (Pins.Num() > 0)
37   Вызывает ResetAttributes()
```

<a id="sym-866088"></a>

## UK2Node_GetDMXAttributeValues::RemovePinsRecursive

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 41 · function

```
void UK2Node_GetDMXAttributeValues::RemovePinsRecursive(UEdGraphPin * PinToRemove)
```

AST · строки 41–54

```
43 Цикл — for (int32 SubPinIndex = PinToRemove->SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex)
45   Вызывает RemovePinsRecursive(PinToRemove->SubPins[SubPinIndex])
48 Объявляет — int32 PinRemovalIndex = INDEX_NONE;
49 Если (Pins.Find(PinToRemove, PinRemovalIndex))
51   Вызывает Pins.RemoveAt(PinRemovalIndex)
52   Вызывает PinToRemove->MarkAsGarbage()
```

<a id="sym-866089"></a>

## UK2Node_GetDMXAttributeValues::RemoveOutputPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 56 · function

```
void UK2Node_GetDMXAttributeValues::RemoveOutputPin(UEdGraphPin * Pin)
```

AST · строки 56–67

```
58 Вызывает checkSlow(Pins.Contains(Pin))
60 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePinTx", "RemovePin"));
61 Вызывает Modify()
63 Вызывает RemovePinsRecursive(Pin)
64 Вызывает PinConnectionListChanged(Pin)
66 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-866090"></a>

## UK2Node_GetDMXAttributeValues::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 69 · function

```
FText UK2Node_GetDMXAttributeValues::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get DMX Attribute Values". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("NodeTitle", "Get DMX Attribute Values")
```

<a id="sym-866091"></a>

## UK2Node_GetDMXAttributeValues::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 74 · function

```
void UK2Node_GetDMXAttributeValues::AllocateDefaultPins()
```

AST · строки 74–98

```
76 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
79 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
80 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
83 Объявляет — UEdGraphPin* InputDMXFixturePatchPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UDMXEntityFixturePatch::StaticClass(), InputDMXFixturePatchPinName);
84 Вызывает K2Schema->ConstructBasicPinTooltip(*InputDMXFixturePatchPin, LOCTEXT("InputDMXFixturePatch", "Input DMX Fixture Patch"), InputDMXFixturePatchPin->PinToolTip)
87 Объявляет — FCreatePinParams OutputAttributesMapPinParams;
88 Записывает в OutputAttributesMapPinParams.ContainerType значение EPinContainerType::Map
89 Записывает в OutputAttributesMapPinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Int
91 Объявляет — UEdGraphPin* OutputAttributesMapPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FDMXAttributeName::StaticStruct(), OutputAttributesMapPinName, OutputAttributesMapPinParams);
92 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputAttributesMapPin, LOCTEXT("OutputAttributesMap", "Output Attribute Map."), OutputAttributesMapPin->PinToolTip)
94 Объявляет — UEdGraphPin* OutputIsSuccessPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Boolean, TEXT(""), OutputIsSuccessPinName);
95 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputIsSuccessPin, LOCTEXT("OutputIsSuccessPin", "Is Success"), OutputIsSuccessPin->PinToolTip)
97 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-866092"></a>

## UK2Node_GetDMXAttributeValues::PostPasteNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 100 · function

```
void UK2Node_GetDMXAttributeValues::PostPasteNode()
```

Передаёт управление ResetAttributes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает ResetAttributes()
```

<a id="sym-866093"></a>

## UK2Node_GetDMXAttributeValues::PinConnectionListChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 105 · function

```
void UK2Node_GetDMXAttributeValues::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 105–117

```
107 Если (Pin == GetInputDMXFixturePatchPin())
109   Вызывает ResetAttributes()
112   Если (UBlueprint* BP = GetBlueprint())
114     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-866094"></a>

## UK2Node_GetDMXAttributeValues::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 119 · function

```
void UK2Node_GetDMXAttributeValues::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 119–283

```
121 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
123 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
126 Объявляет — FName GetDMXSubsystemFunctionName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetDMXSubsystem_Callable);
127 Объявляет — UK2Node_CallFunction* DMXSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
128 Вызывает DMXSubsystemNode->FunctionReference.SetExternalMember(GetDMXSubsystemFunctionName, UDMXSubsystem::StaticClass())
129 Вызывает DMXSubsystemNode->AllocateDefaultPins()
131 Объявляет — UEdGraphPin* DMXSubsystemExecPin = DMXSubsystemNode->GetExecPin();
132 Объявляет — UEdGraphPin* DMXSubsystemThenPin = DMXSubsystemNode->GetThenPin();
133 Объявляет — UEdGraphPin* DMXSubsystemResult = DMXSubsystemNode->GetReturnValuePin();
136 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *DMXSubsystemExecPin)
139 Объявляет — UEdGraphPin* LastThenPin = DMXSubsystemThenPin;
140 Вызывает Schema->TryCreateConnection(LastThenPin, DMXSubsystemThenPin)
143 Объявляет — static const FName FunctionName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFunctionsMap);
144 Объявляет — UFunction* GetAttributesMapPointer = FindUField<UFunction>(UDMXSubsystem::StaticClass(), FunctionName);
145 Вызывает check(GetAttributesMapPointer)
147 Объявляет — UK2Node_CallFunction* GetAttributesMapNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
148 Вызывает GetAttributesMapNode->FunctionReference.SetExternalMember(FunctionName, UDMXSubsystem::StaticClass())
149 Вызывает GetAttributesMapNode->AllocateDefaultPins()
152 Объявляет — UEdGraphPin* GetAttributesMapNodeSelfPin = GetAttributesMapNode->FindPin(UEdGraphSchema_K2::PN_Self);
153 Если (GetAttributesMapNodeSelfPin == nullptr)
155   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
156   Завершает вызов без значения
159 Объявляет — UEdGraphPin* GetAttributesMapNodeExecPin = GetAttributesMapNode->GetExecPin();
160 Объявляет — UEdGraphPin* GetAttributesMapNodeInFixturePatchPin = GetAttributesMapNode->FindPin(TEXT("InFixturePatch"));
161 Если (GetAttributesMapNodeInFixturePatchPin == nullptr)
163   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingInFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
164   Завершает вызов без значения
167 Объявляет — UEdGraphPin* GetAttributesMapNodeOutAttributesMapPin = GetAttributesMapNode->FindPin(TEXT("OutAttributesMap"));
168 Если (GetAttributesMapNodeOutAttributesMapPin == nullptr)
170   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingOutAttributesMapPin", "OutAttributesMap: Pin doesn't exists. @@").ToString(), this)
171   Завершает вызов без значения
174 Объявляет — UEdGraphPin* GetAttributesMapNodeOutIsSuccessPin = GetAttributesMapNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
175 Если (GetAttributesMapNodeOutIsSuccessPin == nullptr)
177   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingReturnValuePin", "ReturnValueMap: Pin doesn't exists. @@").ToString(), this)
178   Завершает вызов без значения
181 Объявляет — UEdGraphPin* GetAttributesMapNodeThenPin = GetAttributesMapNode->GetThenPin();
184 Вызывает Schema->TryCreateConnection(GetAttributesMapNodeSelfPin, DMXSubsystemResult)
185 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetInputDMXFixturePatchPin(), *GetAttributesMapNodeInFixturePatchPin)
188 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutputAttributesMapPin(), *GetAttributesMapNodeOutAttributesMapPin)
189 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutputIsSuccessPin(), *GetAttributesMapNodeOutIsSuccessPin)
190 Вызывает Schema->TryCreateConnection(LastThenPin, GetAttributesMapNodeExecPin)
191 Записывает в LastThenPin значение GetAttributesMapNodeThenPin
194 Если (UserDefinedPins.Num() > 0)
196   Объявляет — TArray<UEdGraphPin*> IntPairs;
197   Объявляет — TArray<UEdGraphPin*> NamePairs;
200   Перебор — for (const TSharedPtr<FUserPinInfo>& PinInfo : UserDefinedPins)
202     Объявляет — UEdGraphPin* Pin = FindPin(PinInfo->PinName);
203     Если (Pin != nullptr)
205       Если (Pin->Direction == EGPD_Output)
207         Вызывает IntPairs.Add(Pin)
209       Иначе
209         Если (Pin->Direction == EGPD_Input)
211           Вызывает NamePairs.Add(Pin)
214     Иначе
216       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingDefinedPinPin", "DefinedPin: Pin doesn't exists. @@").ToString(), this)
217       Завершает вызов без значения
221   Вызывает check(IntPairs.Num() == NamePairs.Num())
223   Объявляет — bool bResult = false;
224   Цикл — for (int32 PairIndex = 0; PairIndex < NamePairs.Num(); ++PairIndex)
226     Объявляет — const FName GetAttributesValueName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFunctionsValue);
227     Объявляет — UFunction* GetAttributesValuePointer = FindUField<UFunction>(UDMXSubsystem::StaticClass(), GetAttributesValueName);
228     Вызывает check(GetAttributesValuePointer)
230     Объявляет — UK2Node_CallFunction* GetAttributesValueNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
231     Вызывает GetAttributesValueNode->FunctionReference.SetExternalMember(GetAttributesValueName, UDMXSubsystem::StaticClass())
232     Вызывает GetAttributesValueNode->AllocateDefaultPins()
234     Объявляет — UEdGraphPin* GetAttributesValueSelfPin = GetAttributesValueNode->FindPin(UEdGraphSchema_K2::PN_Self);
235     Если (GetAttributesValueSelfPin == nullptr)
237       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
238       Завершает вызов без значения
241     Объявляет — UEdGraphPin* GetAttributesValueExecPin = GetAttributesValueNode->GetExecPin();
242     Объявляет — UEdGraphPin* GetAttributesValueNodeOutInAttributePin = GetAttributesValueNode->FindPin(TEXT("FunctionAttributeName"));
243     Если (GetAttributesValueNodeOutInAttributePin == nullptr)
245       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingFunctionAttributeNamePin", "FunctionAttributeName: Pin doesn't exists. @@").ToString(), this)
246       Завершает вызов без значения
249     Объявляет — UEdGraphPin* GetAttributesValueNodeOutAttributesMapPin = GetAttributesValueNode->FindPin(TEXT("InAttributesMap"));
250     Если (GetAttributesValueNodeOutAttributesMapPin == nullptr)
252       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingInAttributesMapPin", "InAttributesMap: Pin doesn't exists. @@").ToString(), this)
253       Завершает вызов без значения
256     Объявляет — UEdGraphPin* GetAttributesValueNodeOutValuePin = GetAttributesValueNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
257     Если (GetAttributesValueNodeOutValuePin == nullptr)
259       Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingReturnValuePin", "ReturnValueMap: Pin doesn't exists. @@").ToString(), this)
260       Завершает вызов без значения
262     Объявляет — UEdGraphPin* GetAttributesValueNodeThenPin = GetAttributesValueNode->GetThenPin();
265     Вызывает Schema->TryCreateConnection(GetAttributesValueSelfPin, DMXSubsystemResult)
266     Вызывает CompilerContext.MovePinLinksToIntermediate(*NamePairs[PairIndex], *GetAttributesValueNodeOutInAttributePin)
269     Вызывает Schema->TryCreateConnection(GetAttributesValueNodeOutAttributesMapPin, GetAttributesMapNodeOutAttributesMapPin)
270     Вызывает CompilerContext.MovePinLinksToIntermediate(*IntPairs[PairIndex], *GetAttributesValueNodeOutValuePin)
273     Вызывает Schema->TryCreateConnection(LastThenPin, GetAttributesValueExecPin)
274     Записывает в LastThenPin значение GetAttributesValueNodeThenPin
277   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *LastThenPin)
279 Иначе
281   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *LastThenPin)
```

<a id="sym-866095"></a>

## UK2Node_GetDMXAttributeValues::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 285 · function

```
void UK2Node_GetDMXAttributeValues::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 285–296

```
287 Объявляет — UClass* ActionKey = GetClass();
289 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
291   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
292   Вызывает check(NodeSpawner != nullptr)
294   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-866096"></a>

## UK2Node_GetDMXAttributeValues::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 298 · function

```
FText UK2Node_GetDMXAttributeValues::GetMenuCategory() const
```

Возвращает результат FText::FromString с аргументами DMX_K2_CATEGORY_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает FText::FromString(DMX_K2_CATEGORY_NAME)
```

<a id="sym-866097"></a>

## UK2Node_GetDMXAttributeValues::CreatePinFromUserDefinition

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 303 · function

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

AST · строки 303–315

```
305 Объявляет — UEdGraphPin* NewPin = CreatePin(NewPinInfo->DesiredPinDirection, NewPinInfo->PinType, NewPinInfo->PinName);
306 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
307 Вызывает K2Schema->SetPinAutogeneratedDefaultValue(NewPin, NewPinInfo->PinDefaultValue)
309 Если (NewPinInfo->DesiredPinDirection == EEdGraphPinDirection::EGPD_Input)
311   Записывает в NewPin->bHidden значение true
314 Возвращает NewPin
```

<a id="sym-866098"></a>

## UK2Node_GetDMXAttributeValues::CanCreateUserDefinedPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 317 · function

```
bool UK2Node_GetDMXAttributeValues::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

AST · строки 317–356

```
319 Если (!IsEditable())
321   Возвращает false
325 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
326 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Exec && !CanModifyExecutionWires())
328   Записывает в OutErrorMessage значение LOCTEXT("MultipleExecPinError", "Cannot support more exec pins!")
329   Возвращает false
331 Иначе
333   Объявляет — TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> TypeTree;
334   Вызывает Schema->GetVariableTypeTree(TypeTree, ETypeTreeFilter::RootTypesOnly)
336   Объявляет — bool bIsValid = false;
337   Перебор — for (TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& TypeInfo : TypeTree)
339     Объявляет — FEdGraphPinType CurrentType = TypeInfo->GetPinType(false);
341     Если (CurrentType.PinCategory == InPinType.PinCategory)
343       Записывает в bIsValid значение true
344       Выходит из ближайшего цикла или switch — break;
348   Если (!bIsValid)
350     Записывает в OutErrorMessage значение LOCTEXT("AddInputPinError", "Cannot add pins of this type to custom event node!")
351     Возвращает false
355 Возвращает true
```

<a id="sym-866099"></a>

## UK2Node_GetDMXAttributeValues::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 358 · function

```
bool UK2Node_GetDMXAttributeValues::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

AST · строки 358–368

```
360 Если (Super::ModifyUserDefinedPinDefaultValue(PinInfo, NewDefaultValue))
362   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
363   Вызывает K2Schema->HandleParameterDefaultValueChanged(this)
365   Возвращает true
367 Возвращает false
```

<a id="sym-866100"></a>

## UK2Node_GetDMXAttributeValues::GetInputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 370 · function

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetInputDMXFixturePatchPin() const
```

AST · строки 370–382

```
372 Объявляет — UEdGraphPin* Pin = FindPin(InputDMXFixturePatchPinName);
373 Если (Pin == nullptr)
375   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No InputDMXFixturePatchPin found"))
376   Возвращает nullptr
379 Вызывает check(Pin->Direction == EGPD_Input)
381 Возвращает Pin
```

<a id="sym-866101"></a>

## UK2Node_GetDMXAttributeValues::GetOutputAttributesMapPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 384 · function

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetOutputAttributesMapPin() const
```

AST · строки 384–396

```
386 Объявляет — UEdGraphPin* Pin = FindPin(OutputAttributesMapPinName);
387 Если (Pin == nullptr)
389   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No OutputAttributesMapPin found"))
390   Возвращает nullptr
393 Вызывает check(Pin->Direction == EGPD_Output)
395 Возвращает Pin
```

<a id="sym-866102"></a>

## UK2Node_GetDMXAttributeValues::GetOutputIsSuccessPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 398 · function

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetOutputIsSuccessPin() const
```

AST · строки 398–410

```
400 Объявляет — UEdGraphPin* Pin = FindPin(OutputIsSuccessPinName);
401 Если (Pin == nullptr)
403   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No OutputIsSuccessPin found"))
404   Возвращает nullptr
407 Вызывает check(Pin->Direction == EGPD_Output)
409 Возвращает Pin
```

<a id="sym-866103"></a>

## UK2Node_GetDMXAttributeValues::ExposeAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 412 · function

```
void UK2Node_GetDMXAttributeValues::ExposeAttributes()
```

AST · строки 412–458

```
414 Если (bIsExposed == true && UserDefinedPins.Num())
416   Завершает вызов без значения
419 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
420 Если (const FDMXFixtureMode* ActiveFixtureMode = GetActiveFixtureMode())
422   Перебор — for (const FDMXFixtureFunction& Function : ActiveFixtureMode->Functions)
424     Если (!Function.Attribute.IsValid())
426       Переходит к следующей итерации — continue;
430     Объявляет — FEdGraphPinType PinType;
431     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
432     Объявляет — UEdGraphPin* Pin = CreateUserDefinedPin(GetPinName(Function), PinType, EGPD_Output);
436     Объявляет — FEdGraphPinType PinType;
437     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
438     Объявляет — UEdGraphPin* Pin = CreateUserDefinedPin(*(GetPinName(Function).ToString() + FString("_Input")), PinType, EGPD_Input);
439     Вызывает K2Schema->TrySetDefaultValue(*Pin, Function.Attribute.Name.ToString())
442     Объявляет — const bool bIsCompiling = GetBlueprint()->bBeingCompiled;
443     Если (!bIsCompiling)
445       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
449 Иначе
451   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Verbose, TEXT("No active mode found"))
452   Завершает вызов без значения
456 Вызывает Modify()
457 Записывает в bIsExposed значение true
```

<a id="sym-866104"></a>

## UK2Node_GetDMXAttributeValues::ResetAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 460 · function

```
void UK2Node_GetDMXAttributeValues::ResetAttributes()
```

AST · строки 460–479

```
462 Если (bIsExposed)
464   Цикл с условием — while (UserDefinedPins.Num())
466     Объявляет — TSharedPtr<FUserPinInfo> Pin = UserDefinedPins[0];
467     Вызывает RemoveUserDefinedPin(Pin)
471   Записывает в bDisableOrphanPinSaving значение true
473   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
474   Вызывает K2Schema->HandleParameterDefaultValueChanged(this)
478 Записывает в bIsExposed значение false
```

<a id="sym-866105"></a>

## UK2Node_GetDMXAttributeValues::GetFixturePatchFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 481 · function

```
UDMXEntityFixturePatch * UK2Node_GetDMXAttributeValues::GetFixturePatchFromPin() const
```

AST · строки 481–505

```
483 Объявляет — UEdGraphPin* FixturePatchPin = GetInputDMXFixturePatchPin();
484 Если (FixturePatchPin == nullptr)
486   Возвращает nullptr
490 Если (FixturePatchPin->DefaultObject != nullptr && FixturePatchPin->LinkedTo.Num() == 0)
492   Возвращает Cast<UDMXEntityFixturePatch>(FixturePatchPin->DefaultObject)
496 Если (FixturePatchPin->LinkedTo.Num() > 0)
498   Если (UK2Node_GetDMXFixturePatch* NodeGetFixturePatch = Cast<UK2Node_GetDMXFixturePatch>(FixturePatchPin->LinkedTo[0]->GetOwningNode()))
500     Возвращает NodeGetFixturePatch->GetFixturePatchRefFromPin().GetFixturePatch()
504 Возвращает nullptr
```

<a id="sym-866106"></a>

## UK2Node_GetDMXAttributeValues::GetPinName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 507 · function

```
FName UK2Node_GetDMXAttributeValues::GetPinName(const FDMXFixtureFunction & Function)
```

AST · строки 507–513

```
509 Объявляет — FString EnumString;
510 Записывает в EnumString значение StaticEnum<EDMXFixtureSignalFormat>()->GetDisplayNameTextByIndex((int64)Function.DataType).ToString()
512 Возвращает *FString::Printf(TEXT("%s_%s"), *Function.Attribute.Name.ToString(), *EnumString)
```

<a id="sym-866107"></a>

## UK2Node_GetDMXAttributeValues::GetActiveFixtureMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 515 · function

```
const FDMXFixtureMode * UK2Node_GetDMXAttributeValues::GetActiveFixtureMode() const
```

AST · строки 515–526

```
517 Если (UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromPin())
519   Если (const FDMXFixtureMode* FixtureMode = FixturePatch->GetActiveMode())
521     Возвращает FixtureMode
525 Возвращает nullptr
```

<a id="sym-866108"></a>

## UK2Node_GetDMXAttributeValues::GetParentFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 528 · function

```
UDMXEntityFixtureType * UK2Node_GetDMXAttributeValues::GetParentFixtureType() const
```

AST · строки 528–536

```
530 Если (UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromPin())
532   Возвращает FixturePatch->GetFixtureType()
535 Возвращает nullptr
```

<a id="sym-866109"></a>

## UK2Node_GetDMXAttributeValues::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 538 · function

```
void UK2Node_GetDMXAttributeValues::OnFixtureTypeChanged(const UDMXEntityFixtureType * InFixtureType)
```

AST · строки 538–563

```
541 Если (Pins.Num() == 0)
543   Завершает вызов без значения
546 Если (const UDMXEntityFixtureType* ParentFixtureType = GetParentFixtureType())
548   Если (const FDMXFixtureMode* ActiveFixtureMode = GetActiveFixtureMode())
551     Если (InFixtureType && (InFixtureType == ParentFixtureType))
553       Вызывает ResetAttributes()
556       Если (UBlueprint* BP = GetBlueprint())
558         Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
```

<a id="sym-866110"></a>

## UK2Node_GetDMXAttributeValues::OnDataTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXAttributeValues.cpp, строка 565 · function

```
void UK2Node_GetDMXAttributeValues::OnDataTypeChanged(const UDMXEntityFixtureType * InFixtureType,const FDMXFixtureMode & InMode)
```

Передаёт управление OnFixtureTypeChanged с аргументами InFixtureType. Сам вызов записан как отдельная инструкция.

AST · строки 565–569

```
568 Вызывает OnFixtureTypeChanged(InFixtureType)
```

<a id="sym-866111"></a>

## UK2Node_GetDMXFixturePatch::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 23 · function

```
void UK2Node_GetDMXFixturePatch::Serialize(FArchive & Ar)
```

AST · строки 23–51

```
25 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
28 Если (Ar.IsSaving() && !UE::IsSavingPackage())
30   Если (Ar.IsObjectReferenceCollector() || Ar.Tell() < 0)
33     Вызывает FixupPinStringDataReferences(&Ar)
38 Вызывает UEdGraphNode::Serialize(Ar)
40 Если (Ar.IsLoading() && ((Ar.GetPortFlags() & PPF_Duplicate) == 0))
43   Вызывает FixupPinDefaultValues()
45   Если (GIsEditor)
48     Вызывает FixupPinStringDataReferences(nullptr)
```

<a id="sym-866112"></a>

## UK2Node_GetDMXFixturePatch::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 53 · function

```
void UK2Node_GetDMXFixturePatch::AllocateDefaultPins()
```

AST · строки 53–70

```
55 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
58 Объявляет — UEdGraphPin* InputDMXFixturePatchPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FDMXEntityFixturePatchRef::StaticStruct(), InputDMXFixturePatchPinName);
59 Вызывает K2Schema->ConstructBasicPinTooltip(*InputDMXFixturePatchPin, LOCTEXT("InputDMXFixtureTypePin", "Get the fixture patch reference."), InputDMXFixturePatchPin->PinToolTip)
60 Записывает в InputDMXFixturePatchPin->bNotConnectable значение true
65 Объявляет — UEdGraphPin* OutputDMXFixturePatchPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, UDMXEntityFixturePatch::StaticClass(), OutputDMXFixturePatchPinName);
66 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputDMXFixturePatchPin, LOCTEXT("OutputDMXFixturePatch", "Fixture patch."), OutputDMXFixturePatchPin->PinToolTip)
67 Записывает в OutputDMXFixturePatchPin->PinType.bIsReference значение true
69 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-866113"></a>

## UK2Node_GetDMXFixturePatch::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 72 · function

```
FText UK2Node_GetDMXFixturePatch::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Get selected Fixture Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("TooltipText", "Get selected Fixture Patch")
```

<a id="sym-866114"></a>

## UK2Node_GetDMXFixturePatch::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 77 · function

```
FText UK2Node_GetDMXFixturePatch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get DMX Fixture Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает LOCTEXT("NodeTitle", "Get DMX Fixture Patch")
```

<a id="sym-866115"></a>

## UK2Node_GetDMXFixturePatch::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 82 · function

```
void UK2Node_GetDMXFixturePatch::PinDefaultValueChanged(UEdGraphPin * FromPin)
```

AST · строки 82–95

```
84 Вызывает Super::PinDefaultValueChanged(FromPin)
86 Если (!FromPin)
88   Завершает вызов без значения
91 Если (FromPin->PinName == InputDMXFixturePatchPinName)
93   Вызывает NotifyInputChanged()
```

<a id="sym-866116"></a>

## UK2Node_GetDMXFixturePatch::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 97 · function

```
void UK2Node_GetDMXFixturePatch::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 97–157

```
99 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
101 Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
104 Объявляет — FName GetDMXSubsystemFunctionName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetDMXSubsystem_Pure);
105 Объявляет — const UFunction* GetDMXSubsystemFunction = UDMXSubsystem::StaticClass()->FindFunctionByName(GetDMXSubsystemFunctionName);
106 Вызывает check(nullptr != GetDMXSubsystemFunction)
107 Объявляет — UK2Node_CallFunction* DMXSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
108 Вызывает DMXSubsystemNode->SetFromFunction(GetDMXSubsystemFunction)
109 Вызывает DMXSubsystemNode->AllocateDefaultPins()
111 Объявляет — UEdGraphPin* DMXSubsystemResult = DMXSubsystemNode->GetReturnValuePin();
114 Объявляет — const FName GetFixturePatchName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFixturePatch);
115 Объявляет — const UFunction* GetFixturePatchFunction = UDMXSubsystem::StaticClass()->FindFunctionByName(GetFixturePatchName);
116 Вызывает check(nullptr != GetFixturePatchFunction)
119 Объявляет — UK2Node_CallFunction* SendDataGetFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
120 Вызывает SendDataGetFunction->FunctionReference.SetExternalMember(GetFixturePatchName, UK2Node_CallFunction::StaticClass())
123 Вызывает SendDataGetFunction->SetFromFunction(GetFixturePatchFunction)
124 Вызывает SendDataGetFunction->AllocateDefaultPins()
127 Объявляет — UEdGraphPin* FunctionInFixturePatchPin = SendDataGetFunction->FindPin(TEXT("InFixturePatch"));
128 Если (FunctionInFixturePatchPin == nullptr)
130   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingInFixturePatchPin", "InFixturePatch: Pin doesn't exists. @@").ToString(), this)
131   Завершает вызов без значения
134 Объявляет — UEdGraphPin* FunctionOutFixturePatchPin = SendDataGetFunction->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
135 Если (FunctionOutFixturePatchPin == nullptr)
137   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingReturnPin", "Return: Pin doesn't exists. @@").ToString(), this)
138   Завершает вызов без значения
141 Объявляет — UEdGraphPin* FunctionSelfPin = SendDataGetFunction->FindPin(UEdGraphSchema_K2::PN_Self);
142 Если (FunctionSelfPin == nullptr)
144   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
145   Завершает вызов без значения
148 Объявляет — const FString&& FixturePatchStr = GetFixturePatchValueAsString();
151 Вызывает K2Schema->TryCreateConnection(FunctionSelfPin, DMXSubsystemResult)
152 Вызывает K2Schema->TrySetDefaultValue(*FunctionInFixturePatchPin, FixturePatchStr)
153 Вызывает check(FunctionInFixturePatchPin->GetDefaultAsString().Equals(FixturePatchStr))
156 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutputDMXFixturePatchPin(), *FunctionOutFixturePatchPin)
```

<a id="sym-866117"></a>

## UK2Node_GetDMXFixturePatch::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 159 · function

```
void UK2Node_GetDMXFixturePatch::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 159–169

```
161 Объявляет — UClass* ActionKey = GetClass();
162 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
164   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
165   Вызывает check(NodeSpawner != nullptr)
167   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-866118"></a>

## UK2Node_GetDMXFixturePatch::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 171 · function

```
FText UK2Node_GetDMXFixturePatch::GetMenuCategory() const
```

Возвращает результат FText::FromString с аргументами DMX_K2_CATEGORY_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FText::FromString(DMX_K2_CATEGORY_NAME)
```

<a id="sym-866119"></a>

## UK2Node_GetDMXFixturePatch::GetInputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 176 · function

```
UEdGraphPin * UK2Node_GetDMXFixturePatch::GetInputDMXFixturePatchPin() const
```

AST · строки 176–187

```
178 Объявляет — UEdGraphPin* Pin = FindPin(InputDMXFixturePatchPinName);
179 Если (Pin == nullptr)
181   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No DMXFixturePatchPin found"))
182   Возвращает nullptr
184 Вызывает check(Pin->Direction == EGPD_Input)
186 Возвращает Pin
```

<a id="sym-866120"></a>

## UK2Node_GetDMXFixturePatch::GetOutputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 189 · function

```
UEdGraphPin * UK2Node_GetDMXFixturePatch::GetOutputDMXFixturePatchPin() const
```

AST · строки 189–200

```
191 Объявляет — UEdGraphPin* Pin = FindPin(OutputDMXFixturePatchPinName);
192 Если (Pin == nullptr)
194   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No DMXFixturePatchPin found"))
195   Возвращает nullptr
197 Вызывает check(Pin->Direction == EGPD_Output)
199 Возвращает Pin
```

<a id="sym-866121"></a>

## UK2Node_GetDMXFixturePatch::GetFixturePatchValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 202 · function

```
FString UK2Node_GetDMXFixturePatch::GetFixturePatchValueAsString() const
```

AST · строки 202–220

```
204 Объявляет — UEdGraphPin* FixturePatchPin = GetInputDMXFixturePatchPin();
206 Объявляет — FString PatchRefString;
209 Если (FixturePatchPin->LinkedTo.Num() == 0)
211   Записывает в PatchRefString значение FixturePatchPin->GetDefaultAsString()
214 Иначе
216   Записывает в PatchRefString значение FixturePatchPin->LinkedTo[0]->GetDefaultAsString()
219 Возвращает PatchRefString
```

<a id="sym-866122"></a>

## UK2Node_GetDMXFixturePatch::GetFixturePatchRefFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 222 · function

```
FDMXEntityFixturePatchRef UK2Node_GetDMXFixturePatch::GetFixturePatchRefFromPin() const
```

AST · строки 222–233

```
224 Объявляет — FDMXEntityFixturePatchRef PatchRef;
226 Объявляет — const FString&& PatchRefString = GetFixturePatchValueAsString();
227 Если (!PatchRefString.IsEmpty())
229   Вызывает FDMXEntityReference::StaticStruct()->ImportText(*PatchRefString, &PatchRef, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXEntityReference::StaticStruct()->GetName())
232 Возвращает PatchRef
```

<a id="sym-866123"></a>

## UK2Node_GetDMXFixturePatch::SetInFixturePatchPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 235 · function

```
void UK2Node_GetDMXFixturePatch::SetInFixturePatchPinValue(const FDMXEntityFixturePatchRef & InPatchRef) const
```

AST · строки 235–241

```
237 Объявляет — FString ValueString;
238 Вызывает FDMXEntityReference::StaticStruct()->ExportText(ValueString, &InPatchRef, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
239 Объявляет — UEdGraphPin* FixturePatchPin = GetInputDMXFixturePatchPin();
240 Вызывает FixturePatchPin->GetSchema()->TrySetDefaultValue(*FixturePatchPin, ValueString)
```

<a id="sym-866124"></a>

## UK2Node_GetDMXFixturePatch::NotifyInputChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixturePatch.cpp, строка 243 · function

```
void UK2Node_GetDMXFixturePatch::NotifyInputChanged()
```

AST · строки 243–262

```
246 Объявляет — const TArray<UEdGraphPin*>& OutputConnections = GetOutputDMXFixturePatchPin()->LinkedTo;
247 Перебор — for (const UEdGraphPin* ConnectedPin : OutputConnections)
249   Если (UK2Node_GetDMXAttributeValues* K2Node_GetDMXAttributeValues = Cast<UK2Node_GetDMXAttributeValues>(ConnectedPin->GetOwningNode()))
251     Вызывает K2Node_GetDMXAttributeValues->OnFixturePatchChanged()
255 Если (UBlueprint* BP = GetBlueprint())
257   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
260 Объявляет — UEdGraph* Graph = GetGraph();
261 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-866125"></a>

## UK2Node_GetDMXFixtureType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 23 · function

```
void UK2Node_GetDMXFixtureType::Serialize(FArchive & Ar)
```

AST · строки 23–51

```
25 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
28 Если (Ar.IsSaving() && !UE::IsSavingPackage())
30   Если (Ar.IsObjectReferenceCollector() || Ar.Tell() < 0)
33     Вызывает FixupPinStringDataReferences(&Ar)
38 Вызывает UEdGraphNode::Serialize(Ar)
40 Если (Ar.IsLoading() && ((Ar.GetPortFlags() & PPF_Duplicate) == 0))
43   Вызывает FixupPinDefaultValues()
45   Если (GIsEditor)
48     Вызывает FixupPinStringDataReferences(nullptr)
```

<a id="sym-866126"></a>

## UK2Node_GetDMXFixtureType::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 53 · function

```
void UK2Node_GetDMXFixtureType::AllocateDefaultPins()
```

AST · строки 53–68

```
55 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
58 Объявляет — UEdGraphPin* InputDMXFixtureTypePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FDMXEntityFixtureTypeRef::StaticStruct(), InputDMXFixtureTypePinName);
59 Вызывает K2Schema->ConstructBasicPinTooltip(*InputDMXFixtureTypePin, LOCTEXT("InputDMXFixtureTypePin", "Get the fixture Type reference."), InputDMXFixtureTypePin->PinToolTip)
60 Записывает в InputDMXFixtureTypePin->bNotConnectable значение true
63 Объявляет — UEdGraphPin* OutputDMXFixtureTypePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, UDMXEntityFixtureType::StaticClass(), OutputDMXFixtureTypePinName);
64 Вызывает K2Schema->ConstructBasicPinTooltip(*OutputDMXFixtureTypePin, LOCTEXT("OutputDMXFixtureType", "Fixture Type."), OutputDMXFixtureTypePin->PinToolTip)
65 Записывает в OutputDMXFixtureTypePin->PinType.bIsReference значение true
67 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-866127"></a>

## UK2Node_GetDMXFixtureType::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 70 · function

```
FText UK2Node_GetDMXFixtureType::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Get selected Fixture Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("TooltipText", "Get selected Fixture Type")
```

<a id="sym-866128"></a>

## UK2Node_GetDMXFixtureType::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 75 · function

```
FText UK2Node_GetDMXFixtureType::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get DMX Fixture Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("NodeTitle", "Get DMX Fixture Type")
```

<a id="sym-866129"></a>

## UK2Node_GetDMXFixtureType::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 80 · function

```
void UK2Node_GetDMXFixtureType::PinDefaultValueChanged(UEdGraphPin * FromPin)
```

AST · строки 80–86

```
82 Вызывает Super::PinDefaultValueChanged(FromPin)
84 Объявляет — UEdGraph* Graph = GetGraph();
85 Вызывает Graph->NotifyNodeChanged(this)
```

<a id="sym-866130"></a>

## UK2Node_GetDMXFixtureType::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 88 · function

```
void UK2Node_GetDMXFixtureType::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 88–148

```
90 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
92 Объявляет — const UEdGraphSchema_K2* K2Schema = CompilerContext.GetSchema();
95 Объявляет — FName GetDMXSubsystemFunctionName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetDMXSubsystem_Pure);
96 Объявляет — const UFunction* GetDMXSubsystemFunction = UDMXSubsystem::StaticClass()->FindFunctionByName(GetDMXSubsystemFunctionName);
97 Вызывает check(nullptr != GetDMXSubsystemFunction)
98 Объявляет — UK2Node_CallFunction* DMXSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
99 Вызывает DMXSubsystemNode->SetFromFunction(GetDMXSubsystemFunction)
100 Вызывает DMXSubsystemNode->AllocateDefaultPins()
102 Объявляет — UEdGraphPin* DMXSubsystemResult = DMXSubsystemNode->GetReturnValuePin();
105 Объявляет — const FName GetFixtureTypeName = GET_FUNCTION_NAME_CHECKED(UDMXSubsystem, GetFixtureType);
106 Объявляет — const UFunction* GetFixtureTypeFunction = UDMXSubsystem::StaticClass()->FindFunctionByName(GetFixtureTypeName);
107 Вызывает check(nullptr != GetFixtureTypeFunction)
110 Объявляет — UK2Node_CallFunction* SendDataGetFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
111 Вызывает SendDataGetFunction->FunctionReference.SetExternalMember(GetFixtureTypeName, UK2Node_CallFunction::StaticClass())
114 Вызывает SendDataGetFunction->SetFromFunction(GetFixtureTypeFunction)
115 Вызывает SendDataGetFunction->AllocateDefaultPins()
118 Объявляет — UEdGraphPin* FunctionInFixtureTypePin = SendDataGetFunction->FindPin(TEXT("InFixtureType"));
119 Если (FunctionInFixtureTypePin == nullptr)
121   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingInFixtureTypePin", "InFixtureType: Pin doesn't exists. @@").ToString(), this)
122   Завершает вызов без значения
125 Объявляет — UEdGraphPin* FunctionOutFixtureTypePin = SendDataGetFunction->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
126 Если (FunctionOutFixtureTypePin == nullptr)
128   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingReturnPin", "Return: Pin doesn't exists. @@").ToString(), this)
129   Завершает вызов без значения
132 Объявляет — UEdGraphPin* FunctionSelfPin = SendDataGetFunction->FindPin(UEdGraphSchema_K2::PN_Self);
133 Если (FunctionSelfPin == nullptr)
135   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingSelfPin", "Self: Pin doesn't exists. @@").ToString(), this)
136   Завершает вызов без значения
139 Объявляет — const FString&& FixtureTypeStr = GetFixtureTypeValueAsString();
142 Вызывает K2Schema->TryCreateConnection(FunctionSelfPin, DMXSubsystemResult)
143 Вызывает K2Schema->TrySetDefaultValue(*FunctionInFixtureTypePin, FixtureTypeStr)
144 Вызывает check(FunctionInFixtureTypePin->GetDefaultAsString().Equals(FixtureTypeStr))
147 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutputDMXFixtureTypePin(), *FunctionOutFixtureTypePin)
```

<a id="sym-866131"></a>

## UK2Node_GetDMXFixtureType::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 150 · function

```
void UK2Node_GetDMXFixtureType::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 150–160

```
152 Объявляет — UClass* ActionKey = GetClass();
153 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
155   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
156   Вызывает check(NodeSpawner != nullptr)
158   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-866132"></a>

## UK2Node_GetDMXFixtureType::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 162 · function

```
FText UK2Node_GetDMXFixtureType::GetMenuCategory() const
```

Возвращает результат FText::FromString с аргументами DMX_K2_CATEGORY_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FText::FromString(DMX_K2_CATEGORY_NAME)
```

<a id="sym-866133"></a>

## UK2Node_GetDMXFixtureType::GetInputDMXFixtureTypePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 167 · function

```
UEdGraphPin * UK2Node_GetDMXFixtureType::GetInputDMXFixtureTypePin() const
```

AST · строки 167–178

```
169 Объявляет — UEdGraphPin* Pin = FindPin(InputDMXFixtureTypePinName);
170 Если (Pin == nullptr)
172   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No DMXFixtureTypePin found"))
173   Возвращает nullptr
175 Вызывает check(Pin->Direction == EGPD_Input)
177 Возвращает Pin
```

<a id="sym-866134"></a>

## UK2Node_GetDMXFixtureType::GetOutputDMXFixtureTypePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 180 · function

```
UEdGraphPin * UK2Node_GetDMXFixtureType::GetOutputDMXFixtureTypePin() const
```

AST · строки 180–191

```
182 Объявляет — UEdGraphPin* Pin = FindPin(OutputDMXFixtureTypePinName);
183 Если (Pin == nullptr)
185   Вызывает UE_LOG_DMXBLUEPRINTGRAPH(Error, TEXT("No DMXFixtureTypePin found"))
186   Возвращает nullptr
188 Вызывает check(Pin->Direction == EGPD_Output)
190 Возвращает Pin
```

<a id="sym-866135"></a>

## UK2Node_GetDMXFixtureType::GetFixtureTypeValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 193 · function

```
FString UK2Node_GetDMXFixtureType::GetFixtureTypeValueAsString() const
```

AST · строки 193–211

```
195 Объявляет — UEdGraphPin* FixtureTypePin = GetInputDMXFixtureTypePin();
197 Объявляет — FString TypeRefString;
200 Если (FixtureTypePin->LinkedTo.Num() == 0)
202   Записывает в TypeRefString значение FixtureTypePin->GetDefaultAsString()
205 Иначе
207   Записывает в TypeRefString значение FixtureTypePin->LinkedTo[0]->GetDefaultAsString()
210 Возвращает TypeRefString
```

<a id="sym-866136"></a>

## UK2Node_GetDMXFixtureType::GetFixtureTypeRefFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 213 · function

```
FDMXEntityFixtureTypeRef UK2Node_GetDMXFixtureType::GetFixtureTypeRefFromPin() const
```

AST · строки 213–224

```
215 Объявляет — FDMXEntityFixtureTypeRef TypeRef;
217 Объявляет — const FString&& TypeRefString = GetFixtureTypeValueAsString();
218 Если (!TypeRefString.IsEmpty())
220   Вызывает FDMXEntityReference::StaticStruct()->ImportText(*TypeRefString, &TypeRef, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXEntityReference::StaticStruct()->GetName())
223 Возвращает TypeRef
```

<a id="sym-866137"></a>

## UK2Node_GetDMXFixtureType::SetInFixtureTypePinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/K2Node_GetDMXFixtureType.cpp, строка 226 · function

```
void UK2Node_GetDMXFixtureType::SetInFixtureTypePinValue(const FDMXEntityFixtureTypeRef & InTypeRef) const
```

AST · строки 226–232

```
228 Объявляет — FString ValueString;
229 Вызывает FDMXEntityReference::StaticStruct()->ExportText(ValueString, &InTypeRef, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
230 Объявляет — UEdGraphPin* FixtureTypePin = GetInputDMXFixtureTypePin();
231 Вызывает FixtureTypePin->GetSchema()->TrySetDefaultValue(*FixtureTypePin, ValueString)
```

<a id="sym-866138"></a>

## SDMXAttributeNameGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.cpp, строка 9 · function

```
void SDMXAttributeNameGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 9–12

```
11 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-866139"></a>

## SDMXAttributeNameGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.cpp, строка 14 · function

```
TSharedRef<SWidget> SDMXAttributeNameGraphPin::GetDefaultValueWidget()
```

AST · строки 14–23

```
16 Возвращает SNew(SNameListPicker) .HasMultipleValues(false) .Value(this, &SDMXAttributeNameGraphPin::GetValue) .OnValueChanged(this, &SDMXAttributeNameGraphPin::SetValue) .OptionsSource(MakeAttributeLambda(&FDMXAttributeName::GetPredefinedValues)) .bDisplayWarningIcon(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-866140"></a>

## SDMXAttributeNameGraphPin::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.cpp, строка 25 · function

```
FName SDMXAttributeNameGraphPin::GetValue() const
```

AST · строки 25–35

```
27 Объявляет — FDMXAttributeName NameItem;
29 Если (!GraphPinObj->GetDefaultAsString().IsEmpty())
31   Вызывает FDMXAttributeName::StaticStruct()->ImportText(*GraphPinObj->GetDefaultAsString(), &NameItem, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXAttributeName::StaticStruct()->GetName())
34 Возвращает NameItem.Name
```

<a id="sym-866141"></a>

## SDMXAttributeNameGraphPin::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.cpp, строка 37 · function

```
void SDMXAttributeNameGraphPin::SetValue(FName NewValue)
```

AST · строки 37–43

```
39 Объявляет — FString ValueString;
40 Объявляет — FDMXAttributeName NewNameItem(NewValue);
41 Вызывает FDMXAttributeName::StaticStruct()->ExportText(ValueString, &NewNameItem, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
42 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
```

<a id="sym-866142"></a>

## SDMXAttributeNameGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.h, строка 14 · function

```
SDMXAttributeNameGraphPin::SLATE_BEGIN_ARGS(SDMXAttributeNameGraphPin)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-866143"></a>

## SDMXAttributeNameGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.h, строка 16 · prototype

```
SDMXAttributeNameGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-866144"></a>

## SDMXAttributeNameGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.h, строка 22 · prototype

```
TSharedRef<SWidget> SDMXAttributeNameGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0867.md#sym-866139)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-866145"></a>

## SDMXAttributeNameGraphPin::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.h, строка 27 · prototype

```
FName SDMXAttributeNameGraphPin::GetValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866140)

Комментарий исходника

```
Gets the currently selected value
```

<a id="sym-866146"></a>

## SDMXAttributeNameGraphPin::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXAttributeNameGraphPin.h, строка 30 · prototype

```
void SDMXAttributeNameGraphPin::SetValue(FName NewValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866141)

Комментарий исходника

```
Sets the currently selected value
```

<a id="sym-866147"></a>

## SDMXEntityReferenceGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 14 · function

```
void SDMXEntityReferenceGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 14–17

```
16 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-866148"></a>

## SDMXEntityReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 19 · function

```
TSharedRef<SWidget> SDMXEntityReferenceGraphPin::GetDefaultValueWidget()
```

AST · строки 19–87

```
22 Объявляет — TSharedRef<SDMXEntityPickerButton<UDMXEntity>> EntityComboButton = SNew(SDMXEntityPickerButton<UDMXEntity>) .CurrentEntity(this, &SDMXEntityReferenceGraphPin::GetEntity) .OnEntitySelected(this, &SDMXEntityReferenceGraphPin::OnEntitySelected) .EntityTypeFilter(this, &SDMXEntityReferenceGraphPin::GetEntityType) .DMXLibrary(this, &SDMXEntityReferenceGraphPin::GetDMXLibrary) .ForegroundColor(this, &SDMXEntityReferenceGraphPin::GetComboForeground) .Visibility(this, &SGraphPin::GetDefaultValueVisibility);
30 Если (GetPinValue().bDisplayLibraryPicker)
35   Объявляет — TArray<FName> AllowedClasses;
36   Объявляет — FString AllowedClassesFilterString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FName(TEXT("AllowedClasses")));
37   Если (!AllowedClassesFilterString.IsEmpty())
40     Объявляет — TArray<FString> AllowedClassesFilterNames;
41     Вызывает AllowedClassesFilterString.ParseIntoArray(AllowedClassesFilterNames, TEXT(","), true)
42     Перебор — for (const FString& AllowedClassesFilterName : AllowedClassesFilterNames)
44       Вызывает AllowedClasses.Add(FName(*AllowedClassesFilterName))
48   Объявляет — TArray<FName> DisallowedClasses;
49   Объявляет — FString DisallowedClassesFilterString = GraphPinObj->GetOwningNode()->GetPinMetaData(GraphPinObj->PinName, FName(TEXT("DisallowedClasses")));
50   Если (!DisallowedClassesFilterString.IsEmpty())
52     Объявляет — TArray<FString> DisallowedClassesFilterNames;
53     Вызывает DisallowedClassesFilterString.ParseIntoArray(DisallowedClassesFilterNames, TEXT(","), true)
54     Перебор — for (const FString& DisallowedClassesFilterName : DisallowedClassesFilterNames)
56       Вызывает DisallowedClasses.Add(FName(*DisallowedClassesFilterName))
60   Объявляет — TSharedRef<SAssetPickerButton> AssetPickerButton = SNew(SAssetPickerButton) .AssetClass(UDMXLibrary::StaticClass()) .OnAssetSelected(this, &SDMXEntityReferenceGraphPin::OnDMXLibrarySelected) .CurrentAssetValue(this, &SDMXEntityReferenceGraphPin::GetCurrentDMXLibrary) .OnParentIsHovered(FOnParentIsHovered::CreateLambda([this]() { return IsHovered(); })) .Visibility(this, &SGraphPin::GetDefaultValueVisibility);
67   Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ AssetPickerButton ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ EntityComboButton ]
83 Иначе
85   Возвращает EntityComboButton
```

<a id="sym-866149"></a>

## SDMXEntityReferenceGraphPin::GetDefaultValueWidget::__anon394980fa0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 64 · function

```
SDMXEntityReferenceGraphPin::GetDefaultValueWidget::__anon394980fa0102()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Возвращает IsHovered()
```

<a id="sym-866150"></a>

## SDMXEntityReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 89 · function

```
FDMXEntityReference SDMXEntityReferenceGraphPin::GetPinValue() const
```

AST · строки 89–110

```
91 Объявляет — FDMXEntityReference EntityReference;
93 Объявляет — const FString&& EntityRefStr = GraphPinObj->GetDefaultAsString();
94 Если (!EntityRefStr.IsEmpty())
96   Вызывает FDMXEntityReference::StaticStruct()->ImportText(*EntityRefStr, &EntityReference, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXEntityReference::StaticStruct()->GetName())
98 Иначе
98   Если (!GraphPinObj->IsPendingKill() && IsValid(GraphPinObj->GetSchema()) && GraphPinObj->GetDefaultAsString().IsEmpty())
103     Объявляет — UScriptStruct* StructClass = CastChecked<UScriptStruct>(GraphPinObj->PinType.PinSubCategoryObject.Get());
104     Вызывает StructClass->InitializeDefaultValue((uint8*)&EntityReference)
109 Возвращает EntityReference
```

<a id="sym-866151"></a>

## SDMXEntityReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 112 · function

```
void SDMXEntityReferenceGraphPin::SetPinValue(const FDMXEntityReference & NewEntityRef) const
```

AST · строки 112–117

```
114 Объявляет — FString ValueString;
115 Вызывает FDMXEntityReference::StaticStruct()->ExportText(ValueString, &NewEntityRef, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
116 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
```

<a id="sym-866152"></a>

## SDMXEntityReferenceGraphPin::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 119 · function

```
TWeakObjectPtr<UDMXEntity> SDMXEntityReferenceGraphPin::GetEntity() const
```

AST · строки 119–122

```
121 Возвращает GetPinValue().GetEntity()
```

<a id="sym-866153"></a>

## SDMXEntityReferenceGraphPin::OnEntitySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 124 · function

```
void SDMXEntityReferenceGraphPin::OnEntitySelected(UDMXEntity * NewEntity) const
```

Передаёт управление SetPinValue с аргументами NewEntity. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает SetPinValue(NewEntity)
```

<a id="sym-866154"></a>

## SDMXEntityReferenceGraphPin::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 129 · function

```
TSubclassOf<UDMXEntity> SDMXEntityReferenceGraphPin::GetEntityType() const
```

AST · строки 129–132

```
131 Возвращает GetPinValue().GetEntityType()
```

<a id="sym-866155"></a>

## SDMXEntityReferenceGraphPin::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 134 · function

```
TWeakObjectPtr<UDMXLibrary> SDMXEntityReferenceGraphPin::GetDMXLibrary() const
```

AST · строки 134–137

```
136 Возвращает GetPinValue().DMXLibrary
```

<a id="sym-866156"></a>

## SDMXEntityReferenceGraphPin::GetComboForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 139 · function

```
FLinearColor SDMXEntityReferenceGraphPin::GetComboForeground() const
```

AST · строки 139–143

```
141 Объявляет — float Alpha = (IsHovered() || bOnlyShowDefaultValue) ? 1.f : 0.6f;
142 Возвращает FLinearColor(1.f, 1.f, 1.f, Alpha)
```

<a id="sym-866157"></a>

## SDMXEntityReferenceGraphPin::GetCurrentDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 145 · function

```
TWeakObjectPtr<UObject> SDMXEntityReferenceGraphPin::GetCurrentDMXLibrary() const
```

AST · строки 145–148

```
147 Возвращает GetPinValue().DMXLibrary
```

<a id="sym-866158"></a>

## SDMXEntityReferenceGraphPin::OnDMXLibrarySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.cpp, строка 150 · function

```
void SDMXEntityReferenceGraphPin::OnDMXLibrarySelected(const FAssetData & InAssetData) const
```

AST · строки 150–159

```
152 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeObjectPinValue", "Select DMX Library"));
153 Вызывает GraphPinObj->Modify()
155 Объявляет — FDMXEntityReference&& EntityRef = GetPinValue();
156 Записывает в EntityRef.DMXLibrary значение Cast<UDMXLibrary>(InAssetData.GetAsset())
158 Вызывает SetPinValue(EntityRef)
```

<a id="sym-866159"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEntitySelected,UDMXEntity *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEntitySelected,UDMXEntity *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-866160"></a>

## SDMXEntityReferenceGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 21 · function

```
SDMXEntityReferenceGraphPin::SLATE_BEGIN_ARGS(SDMXEntityReferenceGraphPin)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-866161"></a>

## SDMXEntityReferenceGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 22 · prototype

```
SDMXEntityReferenceGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-866162"></a>

## SDMXEntityReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 28 · prototype

```
TSharedRef<SWidget> SDMXEntityReferenceGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0867.md#sym-866148)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-866163"></a>

## SDMXEntityReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 32 · prototype

```
FDMXEntityReference SDMXEntityReferenceGraphPin::GetPinValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866150)

<a id="sym-866164"></a>

## SDMXEntityReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 33 · prototype

```
void SDMXEntityReferenceGraphPin::SetPinValue(const FDMXEntityReference & NewEntityRef) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866151)

<a id="sym-866165"></a>

## SDMXEntityReferenceGraphPin::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 35 · prototype

```
TWeakObjectPtr<UDMXEntity> SDMXEntityReferenceGraphPin::GetEntity() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866152)

<a id="sym-866166"></a>

## SDMXEntityReferenceGraphPin::OnEntitySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 36 · prototype

```
void SDMXEntityReferenceGraphPin::OnEntitySelected(UDMXEntity * NewEntity) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866153)

<a id="sym-866167"></a>

## SDMXEntityReferenceGraphPin::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 37 · prototype

```
TSubclassOf<UDMXEntity> SDMXEntityReferenceGraphPin::GetEntityType() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866154)

<a id="sym-866168"></a>

## SDMXEntityReferenceGraphPin::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 38 · prototype

```
TWeakObjectPtr<UDMXLibrary> SDMXEntityReferenceGraphPin::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866155)

<a id="sym-866169"></a>

## SDMXEntityReferenceGraphPin::GetComboForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 40 · prototype

```
FLinearColor SDMXEntityReferenceGraphPin::GetComboForeground() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866156)

<a id="sym-866170"></a>

## SDMXEntityReferenceGraphPin::GetCurrentDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 43 · prototype

```
TWeakObjectPtr<UObject> SDMXEntityReferenceGraphPin::GetCurrentDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866157)

Комментарий исходника

```
~ Asset picker functions
```

<a id="sym-866171"></a>

## SDMXEntityReferenceGraphPin::OnDMXLibrarySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXEntityReferenceGraphPin.h, строка 44 · prototype

```
void SDMXEntityReferenceGraphPin::OnDMXLibrarySelected(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866158)

<a id="sym-866172"></a>

## SDMXFixtureCategoryGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.cpp, строка 10 · function

```
void SDMXFixtureCategoryGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 10–13

```
12 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-866173"></a>

## SDMXFixtureCategoryGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.cpp, строка 15 · function

```
TSharedRef<SWidget> SDMXFixtureCategoryGraphPin::GetDefaultValueWidget()
```

AST · строки 15–24

```
17 Возвращает SNew(SNameListPicker) .HasMultipleValues(false) .Value(this, &SDMXFixtureCategoryGraphPin::GetValue) .OnValueChanged(this, &SDMXFixtureCategoryGraphPin::SetValue) .OptionsSource(MakeAttributeLambda(&FDMXFixtureCategory::GetPredefinedValues)) .bDisplayWarningIcon(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-866174"></a>

## SDMXFixtureCategoryGraphPin::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.cpp, строка 26 · function

```
FName SDMXFixtureCategoryGraphPin::GetValue() const
```

AST · строки 26–36

```
28 Объявляет — FDMXFixtureCategory NameItem;
30 Если (!GraphPinObj->GetDefaultAsString().IsEmpty())
32   Вызывает FDMXFixtureCategory::StaticStruct()->ImportText(*GraphPinObj->GetDefaultAsString(), &NameItem, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXFixtureCategory::StaticStruct()->GetName())
35 Возвращает NameItem.Name
```

<a id="sym-866175"></a>

## SDMXFixtureCategoryGraphPin::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.cpp, строка 38 · function

```
void SDMXFixtureCategoryGraphPin::SetValue(FName NewValue)
```

AST · строки 38–44

```
40 Объявляет — FString ValueString;
41 Объявляет — FDMXFixtureCategory NewNameItem(NewValue);
42 Вызывает FDMXFixtureCategory::StaticStruct()->ExportText(ValueString, &NewNameItem, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
43 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
```

<a id="sym-866176"></a>

## SDMXFixtureCategoryGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.h, строка 14 · function

```
SDMXFixtureCategoryGraphPin::SLATE_BEGIN_ARGS(SDMXFixtureCategoryGraphPin)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-866177"></a>

## SDMXFixtureCategoryGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.h, строка 16 · prototype

```
SDMXFixtureCategoryGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-866178"></a>

## SDMXFixtureCategoryGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.h, строка 22 · prototype

```
TSharedRef<SWidget> SDMXFixtureCategoryGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0867.md#sym-866173)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-866179"></a>

## SDMXFixtureCategoryGraphPin::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.h, строка 27 · prototype

```
FName SDMXFixtureCategoryGraphPin::GetValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866174)

Комментарий исходника

```
Gets the currently selected value
```

<a id="sym-866180"></a>

## SDMXFixtureCategoryGraphPin::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SDMXFixtureCategoryGraphPin.h, строка 30 · prototype

```
void SDMXFixtureCategoryGraphPin::SetValue(FName NewValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866175)

Комментарий исходника

```
Sets the currently selected value
```

<a id="sym-866181"></a>

## SNullGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SNullGraphPin.cpp, строка 7 · function

```
void SNullGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 7–10

```
9 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-866182"></a>

## SNullGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SNullGraphPin.cpp, строка 12 · function

```
TSharedRef<SWidget> SNullGraphPin::GetDefaultValueWidget()
```

AST · строки 12–16

```
15 Возвращает SNullWidget::NullWidget
```

<a id="sym-866183"></a>

## SNullGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SNullGraphPin.h, строка 17 · function

```
SNullGraphPin::SLATE_BEGIN_ARGS(SNullGraphPin)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-866184"></a>

## SNullGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SNullGraphPin.h, строка 18 · prototype

```
SNullGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-866185"></a>

## SNullGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Private/Widgets/SNullGraphPin.h, строка 24 · prototype

```
TSharedRef<SWidget> SNullGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0867.md#sym-866182)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-866186"></a>

## FDMXBlueprintGraphModule::StartupModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 20 · prototype

```
void FDMXBlueprintGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866065)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-866187"></a>

## FDMXBlueprintGraphModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 22 · prototype

```
void FDMXBlueprintGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866066)

<a id="sym-866188"></a>

## FDMXBlueprintGraphModule::Get

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 26 · function

```
FDMXBlueprintGraphModule & FDMXBlueprintGraphModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FDMXBlueprintGraphModule >("DMXBlueprintGraphModule")
```

<a id="sym-866189"></a>

## FDMXBlueprintGraphModule::IsAvailable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 31 · function

```
bool FDMXBlueprintGraphModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded( "IDMXBlueprintGraphModule" )
```

<a id="sym-866190"></a>

## FDMXBlueprintGraphModule::RegisterObjectCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 37 · prototype

```
void FDMXBlueprintGraphModule::RegisterObjectCustomizations()
```

[Разбор связанной реализации](symbols-0867.md#sym-866067)

<a id="sym-866191"></a>

## FDMXBlueprintGraphModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 45 · prototype

```
void FDMXBlueprintGraphModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866068)

Комментарий исходника

```
Registers a custom class

@param ClassName				The class name to register for property customization
@param DetailLayoutDelegate	The delegate to call to get the custom detail layout instance
```

<a id="sym-866192"></a>

## FDMXBlueprintGraphModule::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXBlueprintGraphModule.h, строка 55 · prototype

```
void FDMXBlueprintGraphModule::OnFixtureTypeChanged(const UDMXEntityFixtureType * InFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866069)

Комментарий исходника

```
Called when a fixture type changed

@param	InFixtureType	Fixture type UObject
@param	InMode			Changed mode
```

<a id="sym-866193"></a>

## FDMXGraphPanelPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/DMXGraphPanelPinFactory.h, строка 12 · prototype

```
TSharedPtr<class SGraphPin> FDMXGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866070)

Комментарий исходника

```
~ Begin FGraphPanelPinFactory implementation
```

<a id="sym-866194"></a>

## UDEPRECATED_K2Node_CastPatchToType::UDEPRECATED_K2Node_CastPatchToType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 46 · prototype

```
UDEPRECATED_K2Node_CastPatchToType::UDEPRECATED_K2Node_CastPatchToType()
```

[Разбор связанной реализации](symbols-0867.md#sym-866071)

<a id="sym-866195"></a>

## UDEPRECATED_K2Node_CastPatchToType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 49 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0867.md#sym-866073)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-866196"></a>

## UDEPRECATED_K2Node_CastPatchToType::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 55 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0867.md#sym-866074)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-866197"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 56 · prototype

```
FText UDEPRECATED_K2Node_CastPatchToType::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866075)

<a id="sym-866198"></a>

## UDEPRECATED_K2Node_CastPatchToType::IsNodePure

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 60 · function

```
bool UDEPRECATED_K2Node_CastPatchToType::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-866199"></a>

## UDEPRECATED_K2Node_CastPatchToType::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 61 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0867.md#sym-866076)

<a id="sym-866200"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 62 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866077)

<a id="sym-866201"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 63 · prototype

```
FText UDEPRECATED_K2Node_CastPatchToType::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866078)

<a id="sym-866202"></a>

## UDEPRECATED_K2Node_CastPatchToType::NotifyPinConnectionListChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 64 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866079)

<a id="sym-866203"></a>

## UDEPRECATED_K2Node_CastPatchToType::CreatePinFromUserDefinition

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 68 · prototype

```
UEdGraphPin * UDEPRECATED_K2Node_CastPatchToType::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-0867.md#sym-866080)

Комментарий исходника

```
~ Begin UK2Node_EditablePinBase Interface
```

<a id="sym-866204"></a>

## UDEPRECATED_K2Node_CastPatchToType::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 69 · prototype

```
bool UDEPRECATED_K2Node_CastPatchToType::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866081)

<a id="sym-866205"></a>

## UDEPRECATED_K2Node_CastPatchToType::CanCreateUserDefinedPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 72 · function

```
bool UDEPRECATED_K2Node_CastPatchToType::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-866206"></a>

## UDEPRECATED_K2Node_CastPatchToType::ExposeAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 78 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::ExposeAttributes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866082)

<a id="sym-866207"></a>

## UDEPRECATED_K2Node_CastPatchToType::ResetAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 81 · prototype

```
void UDEPRECATED_K2Node_CastPatchToType::ResetAttributes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866083)

<a id="sym-866208"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetSelectedFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 83 · prototype

```
UDMXEntityFixtureType * UDEPRECATED_K2Node_CastPatchToType::GetSelectedFixtureType()
```

[Разбор связанной реализации](symbols-0867.md#sym-866084)

<a id="sym-866209"></a>

## UDEPRECATED_K2Node_CastPatchToType::GetFixturePatchValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 85 · prototype

```
FString UDEPRECATED_K2Node_CastPatchToType::GetFixturePatchValueAsString() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866085)

<a id="sym-866210"></a>

## UDEPRECATED_K2Node_CastPatchToType::IsExposed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_CastPatchToType.h, строка 87 · function

```
bool UDEPRECATED_K2Node_CastPatchToType::IsExposed() const
```

AST · строки 87–87

```
87 Возвращает bIsExposed
```

<a id="sym-866211"></a>

## UK2Node_GetDMXAttributeValues::UK2Node_GetDMXAttributeValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 28 · prototype

```
UK2Node_GetDMXAttributeValues::UK2Node_GetDMXAttributeValues()
```

[Разбор связанной реализации](symbols-0867.md#sym-866086)

<a id="sym-866212"></a>

## UK2Node_GetDMXAttributeValues::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 31 · prototype

```
FText UK2Node_GetDMXAttributeValues::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866090)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-866213"></a>

## UK2Node_GetDMXAttributeValues::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 32 · prototype

```
void UK2Node_GetDMXAttributeValues::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0867.md#sym-866091)

<a id="sym-866214"></a>

## UK2Node_GetDMXAttributeValues::PostPasteNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 33 · prototype

```
void UK2Node_GetDMXAttributeValues::PostPasteNode()
```

[Разбор связанной реализации](symbols-0867.md#sym-866092)

<a id="sym-866215"></a>

## UK2Node_GetDMXAttributeValues::PinConnectionListChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 34 · prototype

```
void UK2Node_GetDMXAttributeValues::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866093)

<a id="sym-866216"></a>

## UK2Node_GetDMXAttributeValues::ShouldShowNodeProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 38 · function

```
bool UK2Node_GetDMXAttributeValues::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-866217"></a>

## UK2Node_GetDMXAttributeValues::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 39 · prototype

```
void UK2Node_GetDMXAttributeValues::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0867.md#sym-866094)

<a id="sym-866218"></a>

## UK2Node_GetDMXAttributeValues::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 40 · prototype

```
void UK2Node_GetDMXAttributeValues::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866095)

<a id="sym-866219"></a>

## UK2Node_GetDMXAttributeValues::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 41 · prototype

```
FText UK2Node_GetDMXAttributeValues::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866096)

<a id="sym-866220"></a>

## UK2Node_GetDMXAttributeValues::ShouldUseConstRefParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 45 · function

```
bool UK2Node_GetDMXAttributeValues::ShouldUseConstRefParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-866221"></a>

## UK2Node_GetDMXAttributeValues::CreatePinFromUserDefinition

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 46 · prototype

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> NewPinInfo)
```

[Разбор связанной реализации](symbols-0867.md#sym-866097)

<a id="sym-866222"></a>

## UK2Node_GetDMXAttributeValues::CanCreateUserDefinedPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 47 · prototype

```
bool UK2Node_GetDMXAttributeValues::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0867.md#sym-866098)

<a id="sym-866223"></a>

## UK2Node_GetDMXAttributeValues::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 48 · prototype

```
bool UK2Node_GetDMXAttributeValues::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> PinInfo,const FString & NewDefaultValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866099)

<a id="sym-866224"></a>

## UK2Node_GetDMXAttributeValues::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 52 · prototype

```
void UK2Node_GetDMXAttributeValues::OnFixturePatchChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866087)

Комментарий исходника

```
Triggers when FixturePatch from input pin has been changed
```

<a id="sym-866225"></a>

## UK2Node_GetDMXAttributeValues::RemovePinsRecursive

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 54 · prototype

```
void UK2Node_GetDMXAttributeValues::RemovePinsRecursive(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866088)

<a id="sym-866226"></a>

## UK2Node_GetDMXAttributeValues::RemoveOutputPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 55 · prototype

```
void UK2Node_GetDMXAttributeValues::RemoveOutputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866089)

<a id="sym-866227"></a>

## UK2Node_GetDMXAttributeValues::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 63 · prototype

```
void UK2Node_GetDMXAttributeValues::OnFixtureTypeChanged(const UDMXEntityFixtureType * InFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866109)

Комментарий исходника

```
Called when the Fixture Type changed 

@param	InFixtureType		The changed Fixture Type
```

<a id="sym-866228"></a>

## UK2Node_GetDMXAttributeValues::OnDataTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 67 · prototype

```
void UK2Node_GetDMXAttributeValues::OnDataTypeChanged(const UDMXEntityFixtureType * InFixtureType,const FDMXFixtureMode & InMode)
```

[Разбор связанной реализации](symbols-0867.md#sym-866110)

Комментарий исходника

```
DEPRECATED 5.0
```

<a id="sym-866229"></a>

## UK2Node_GetDMXAttributeValues::IsExposed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 70 · function

```
bool UK2Node_GetDMXAttributeValues::IsExposed() const
```

AST · строки 70–70

```
70 Возвращает bIsExposed
```

<a id="sym-866230"></a>

## UK2Node_GetDMXAttributeValues::GetFixturePatchFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 72 · prototype

```
UDMXEntityFixturePatch * UK2Node_GetDMXAttributeValues::GetFixturePatchFromPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866105)

<a id="sym-866231"></a>

## UK2Node_GetDMXAttributeValues::GetInputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 74 · prototype

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetInputDMXFixturePatchPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866100)

<a id="sym-866232"></a>

## UK2Node_GetDMXAttributeValues::GetOutputAttributesMapPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 75 · prototype

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetOutputAttributesMapPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866101)

<a id="sym-866233"></a>

## UK2Node_GetDMXAttributeValues::GetOutputIsSuccessPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 76 · prototype

```
UEdGraphPin * UK2Node_GetDMXAttributeValues::GetOutputIsSuccessPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866102)

<a id="sym-866234"></a>

## UK2Node_GetDMXAttributeValues::ExposeAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 79 · prototype

```
void UK2Node_GetDMXAttributeValues::ExposeAttributes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866103)

Комментарий исходника

```
Expose DMX function pins from fixture patch active mode
```

<a id="sym-866235"></a>

## UK2Node_GetDMXAttributeValues::ResetAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 82 · prototype

```
void UK2Node_GetDMXAttributeValues::ResetAttributes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866104)

Комментарий исходника

```
Removes DMX function node pins
```

<a id="sym-866236"></a>

## UK2Node_GetDMXAttributeValues::GetPinName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 86 · prototype

```
FName UK2Node_GetDMXAttributeValues::GetPinName(const FDMXFixtureFunction & Function)
```

[Разбор связанной реализации](symbols-0867.md#sym-866106)

Комментарий исходника

```
Get pin name based on FixtureFunction input
```

<a id="sym-866237"></a>

## UK2Node_GetDMXAttributeValues::GetActiveFixtureMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 89 · prototype

```
const FDMXFixtureMode * UK2Node_GetDMXAttributeValues::GetActiveFixtureMode() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866107)

Комментарий исходника

```
Get pinter to active mode, never cache this pointer and keep it dynamic
```

<a id="sym-866238"></a>

## UK2Node_GetDMXAttributeValues::GetParentFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXAttributeValues.h, строка 92 · prototype

```
UDMXEntityFixtureType * UK2Node_GetDMXAttributeValues::GetParentFixtureType() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866108)

Комментарий исходника

```
Get the fixture type from active fixture mode
```

<a id="sym-866239"></a>

## UK2Node_GetDMXFixturePatch::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 24 · prototype

```
void UK2Node_GetDMXFixturePatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0867.md#sym-866111)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-866240"></a>

## UK2Node_GetDMXFixturePatch::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 28 · prototype

```
void UK2Node_GetDMXFixturePatch::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0867.md#sym-866112)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-866241"></a>

## UK2Node_GetDMXFixturePatch::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 29 · prototype

```
FText UK2Node_GetDMXFixturePatch::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866113)

<a id="sym-866242"></a>

## UK2Node_GetDMXFixturePatch::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 30 · prototype

```
FText UK2Node_GetDMXFixturePatch::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866114)

<a id="sym-866243"></a>

## UK2Node_GetDMXFixturePatch::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 31 · prototype

```
void UK2Node_GetDMXFixturePatch::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866115)

<a id="sym-866244"></a>

## UK2Node_GetDMXFixturePatch::IsNodePure

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 35 · function

```
bool UK2Node_GetDMXFixturePatch::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-866245"></a>

## UK2Node_GetDMXFixturePatch::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 36 · prototype

```
void UK2Node_GetDMXFixturePatch::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0867.md#sym-866116)

<a id="sym-866246"></a>

## UK2Node_GetDMXFixturePatch::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 37 · prototype

```
void UK2Node_GetDMXFixturePatch::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866117)

<a id="sym-866247"></a>

## UK2Node_GetDMXFixturePatch::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 38 · prototype

```
FText UK2Node_GetDMXFixturePatch::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866118)

<a id="sym-866248"></a>

## UK2Node_GetDMXFixturePatch::GetInputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_GetDMXFixturePatch::GetInputDMXFixturePatchPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866119)

<a id="sym-866249"></a>

## UK2Node_GetDMXFixturePatch::GetOutputDMXFixturePatchPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 43 · prototype

```
UEdGraphPin * UK2Node_GetDMXFixturePatch::GetOutputDMXFixturePatchPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866120)

<a id="sym-866250"></a>

## UK2Node_GetDMXFixturePatch::GetFixturePatchValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 46 · prototype

```
FString UK2Node_GetDMXFixturePatch::GetFixturePatchValueAsString() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866121)

Комментарий исходника

```
Gets the DMX Fixture Patch pin value as String
```

<a id="sym-866251"></a>

## UK2Node_GetDMXFixturePatch::GetFixturePatchRefFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 48 · prototype

```
FDMXEntityFixturePatchRef UK2Node_GetDMXFixturePatch::GetFixturePatchRefFromPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866122)

Комментарий исходника

```
Gets the DMX Fixture Patch Reference from input pin
```

<a id="sym-866252"></a>

## UK2Node_GetDMXFixturePatch::SetInFixturePatchPinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 50 · prototype

```
void UK2Node_GetDMXFixturePatch::SetInFixturePatchPinValue(const FDMXEntityFixturePatchRef & InPatchRef) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866123)

Комментарий исходника

```
Updates values in the Fixture Patch input pin struct
```

<a id="sym-866253"></a>

## UK2Node_GetDMXFixturePatch::NotifyInputChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixturePatch.h, строка 53 · prototype

```
void UK2Node_GetDMXFixturePatch::NotifyInputChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866124)

<a id="sym-866254"></a>

## UK2Node_GetDMXFixtureType::Serialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 24 · prototype

```
void UK2Node_GetDMXFixtureType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0867.md#sym-866125)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-866255"></a>

## UK2Node_GetDMXFixtureType::AllocateDefaultPins

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 28 · prototype

```
void UK2Node_GetDMXFixtureType::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0867.md#sym-866126)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-866256"></a>

## UK2Node_GetDMXFixtureType::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 29 · prototype

```
FText UK2Node_GetDMXFixtureType::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866127)

<a id="sym-866257"></a>

## UK2Node_GetDMXFixtureType::GetNodeTitle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 30 · prototype

```
FText UK2Node_GetDMXFixtureType::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866128)

<a id="sym-866258"></a>

## UK2Node_GetDMXFixtureType::PinDefaultValueChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 31 · prototype

```
void UK2Node_GetDMXFixtureType::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0867.md#sym-866129)

<a id="sym-866259"></a>

## UK2Node_GetDMXFixtureType::IsNodePure

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 35 · function

```
bool UK2Node_GetDMXFixtureType::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-866260"></a>

## UK2Node_GetDMXFixtureType::ExpandNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 36 · prototype

```
void UK2Node_GetDMXFixtureType::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0867.md#sym-866130)

<a id="sym-866261"></a>

## UK2Node_GetDMXFixtureType::GetMenuActions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 37 · prototype

```
void UK2Node_GetDMXFixtureType::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866131)

<a id="sym-866262"></a>

## UK2Node_GetDMXFixtureType::GetMenuCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 38 · prototype

```
FText UK2Node_GetDMXFixtureType::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866132)

<a id="sym-866263"></a>

## UK2Node_GetDMXFixtureType::GetInputDMXFixtureTypePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 42 · prototype

```
UEdGraphPin * UK2Node_GetDMXFixtureType::GetInputDMXFixtureTypePin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866133)

<a id="sym-866264"></a>

## UK2Node_GetDMXFixtureType::GetOutputDMXFixtureTypePin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 43 · prototype

```
UEdGraphPin * UK2Node_GetDMXFixtureType::GetOutputDMXFixtureTypePin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866134)

<a id="sym-866265"></a>

## UK2Node_GetDMXFixtureType::GetFixtureTypeValueAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 46 · prototype

```
FString UK2Node_GetDMXFixtureType::GetFixtureTypeValueAsString() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866135)

Комментарий исходника

```
Gets the DMX Fixture Type pin value as String
```

<a id="sym-866266"></a>

## UK2Node_GetDMXFixtureType::GetFixtureTypeRefFromPin

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 48 · prototype

```
FDMXEntityFixtureTypeRef UK2Node_GetDMXFixtureType::GetFixtureTypeRefFromPin() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866136)

Комментарий исходника

```
Gets the DMX Fixture Type Reference from input pin
```

<a id="sym-866267"></a>

## UK2Node_GetDMXFixtureType::SetInFixtureTypePinValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/Public/K2Node_GetDMXFixtureType.h, строка 50 · prototype

```
void UK2Node_GetDMXFixtureType::SetInFixtureTypePinValue(const FDMXEntityFixtureTypeRef & InTypeRef) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866137)

Комментарий исходника

```
Updates values in the Fixture Type input pin struct
```

<a id="sym-866268"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::FDMXEditorToolAnalyticsProvider

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Analytics/DMXEditorToolAnalyticsProvider.h, строка 16 · prototype

```
UE::DMX::FDMXEditorToolAnalyticsProvider::FDMXEditorToolAnalyticsProvider(const FName & InToolName)
```

[Разбор связанной реализации](symbols-0867.md#sym-866284)

<a id="sym-866269"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::~FDMXEditorToolAnalyticsProvider

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Analytics/DMXEditorToolAnalyticsProvider.h, строка 17 · prototype

```
UE::DMX::FDMXEditorToolAnalyticsProvider::~FDMXEditorToolAnalyticsProvider()
```

[Разбор связанной реализации](symbols-0867.md#sym-866285)

<a id="sym-866270"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordEvent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Analytics/DMXEditorToolAnalyticsProvider.h, строка 25 · prototype

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordEvent(const FName & Name,const TArray<FAnalyticsEventAttribute> & InAttributes)
```

[Разбор связанной реализации](symbols-0867.md#sym-866286)

Комментарий исходника

```
Records a telemetry event.

@param Name						The name of the specific event. Will be appended to the tool specific event name.
@param Attributes				The attributes recorded with this event.
```

<a id="sym-866271"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolStarted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Analytics/DMXEditorToolAnalyticsProvider.h, строка 29 · prototype

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolStarted()
```

[Разбор связанной реализации](symbols-0867.md#sym-866287)

Комментарий исходника

```
Records analytics for when the tool started.
```

<a id="sym-866272"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolEnded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Analytics/DMXEditorToolAnalyticsProvider.h, строка 32 · prototype

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolEnded()
```

[Разбор связанной реализации](symbols-0867.md#sym-866288)

Комментарий исходника

```
Records analytics for when the tool ended.
```

<a id="sym-866273"></a>

## FDMXReadOnlyFixturePatchListItem::FDMXReadOnlyFixturePatchListItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 20 · prototype

```
FDMXReadOnlyFixturePatchListItem::FDMXReadOnlyFixturePatchListItem(const FDMXEntityFixturePatchRef & FixturePatchReference)
```

[Разбор связанной реализации](symbols-0868.md#sym-867330)

<a id="sym-866274"></a>

## FDMXReadOnlyFixturePatchListItem::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 23 · function

```
UDMXEntityFixturePatch * FDMXReadOnlyFixturePatchListItem::GetFixturePatch() const
```

AST · строки 23–23

```
23 Возвращает FixturePatch
```

<a id="sym-866275"></a>

## FDMXReadOnlyFixturePatchListItem::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 26 · prototype

```
UDMXLibrary * FDMXReadOnlyFixturePatchListItem::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867331)

Комментарий исходника

```
Returns the dmx library this item uses
```

<a id="sym-866276"></a>

## FDMXReadOnlyFixturePatchListItem::GetNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 29 · prototype

```
FText FDMXReadOnlyFixturePatchListItem::GetNameText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867332)

Комментарий исходника

```
Returns the name of the patch this item uses, as text
```

<a id="sym-866277"></a>

## FDMXReadOnlyFixturePatchListItem::GetUniverseChannelText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 32 · prototype

```
FText FDMXReadOnlyFixturePatchListItem::GetUniverseChannelText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867333)

Комментарий исходника

```
Returns universe and channel of the patch this item uses, as text
```

<a id="sym-866278"></a>

## FDMXReadOnlyFixturePatchListItem::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 35 · prototype

```
FText FDMXReadOnlyFixturePatchListItem::GetFixtureIDText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867334)

Комментарий исходника

```
Returns fixture ID of the patch this item uses, as text
```

<a id="sym-866279"></a>

## FDMXReadOnlyFixturePatchListItem::GetFixtureTypeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 38 · prototype

```
FText FDMXReadOnlyFixturePatchListItem::GetFixtureTypeText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867335)

Комментарий исходника

```
Returns fixture type name of the patch this item uses, as text
```

<a id="sym-866280"></a>

## FDMXReadOnlyFixturePatchListItem::GetModeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 41 · prototype

```
FText FDMXReadOnlyFixturePatchListItem::GetModeText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867336)

Комментарий исходника

```
Returns mode name of the patch this item uses, as text
```

<a id="sym-866281"></a>

## FDMXReadOnlyFixturePatchListItem::GetEditorColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 44 · prototype

```
FSlateColor FDMXReadOnlyFixturePatchListItem::GetEditorColor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867337)

Комментарий исходника

```
Returns the editor color of the patch this item uses
```

<a id="sym-866282"></a>

## FDMXReadOnlyFixturePatchListItem::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 48 · prototype

```
void FDMXReadOnlyFixturePatchListItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0868.md#sym-867338)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-866283"></a>

## FDMXReadOnlyFixturePatchListItem::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Internal/Widgets/DMXReadOnlyFixturePatchListItem.h, строка 49 · prototype

```
FString FDMXReadOnlyFixturePatchListItem::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867339)

<a id="sym-866284"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::FDMXEditorToolAnalyticsProvider

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Analytics/DMXEditorToolAnalyticsProvider.cpp, строка 14 · function

```
UE::DMX::FDMXEditorToolAnalyticsProvider::FDMXEditorToolAnalyticsProvider(const FName & InToolName)
```

AST · строки 14–20

```
15 Инициализирует — : ToolName(InToolName)
17 Вызывает RecordToolStarted()
19 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FDMXEditorToolAnalyticsProvider::RecordToolEnded)
```

<a id="sym-866285"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::~FDMXEditorToolAnalyticsProvider

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Analytics/DMXEditorToolAnalyticsProvider.cpp, строка 22 · function

```
UE::DMX::FDMXEditorToolAnalyticsProvider::~FDMXEditorToolAnalyticsProvider()
```

AST · строки 22–27

```
24 Вызывает RecordToolEnded()
26 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-866286"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordEvent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Analytics/DMXEditorToolAnalyticsProvider.cpp, строка 29 · function

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordEvent(const FName & Name,const TArray<FAnalyticsEventAttribute> & InAttributes)
```

AST · строки 29–41

```
31 Если (!FEngineAnalytics::IsAvailable())
33   Завершает вызов без значения
36 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
37 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ToolName"), ToolName))
38 Вызывает Attributes.Append(InAttributes)
40 Вызывает FEngineAnalytics::GetProvider().RecordEvent(DMXToolEventName, Attributes)
```

<a id="sym-866287"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolStarted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Analytics/DMXEditorToolAnalyticsProvider.cpp, строка 43 · function

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolStarted()
```

AST · строки 43–58

```
45 Если (!FEngineAnalytics::IsAvailable())
47   Завершает вызов без значения
50 Записывает в ToolStartTimestamp значение FDateTime::UtcNow()
52 Объявляет — const TArray<FAnalyticsEventAttribute> Attributes = { FAnalyticsEventAttribute(TEXT("ToolName"), ToolName) };
57 Вызывает FEngineAnalytics::GetProvider().RecordEvent(DMXToolEventName, Attributes)
```

<a id="sym-866288"></a>

## UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolEnded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Analytics/DMXEditorToolAnalyticsProvider.cpp, строка 60 · function

```
void UE::DMX::FDMXEditorToolAnalyticsProvider::RecordToolEnded()
```

AST · строки 60–79

```
62 Если (!FEngineAnalytics::IsAvailable() || bEnded)
64   Завершает вызов без значения
67 Объявляет — const FDateTime Now = FDateTime::UtcNow();
68 Объявляет — const FTimespan ToolUsageDuration = Now - ToolStartTimestamp;
70 Объявляет — const TArray<FAnalyticsEventAttribute> Attributes = { FAnalyticsEventAttribute(TEXT("ToolName"), ToolName), FAnalyticsEventAttribute(TEXT("DurationSeconds"), static_cast<float>(ToolUsageDuration.GetTotalSeconds())) };
76 Вызывает FEngineAnalytics::GetProvider().RecordEvent(DMXToolEventName, Attributes)
78 Записывает в bEnded значение true
```

<a id="sym-866289"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.cpp, строка 10 · function

```
FText UAssetDefinition_DMXEditorLibrary::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DMXEditorLibrary_AssetName", "DMX Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("DMXEditorLibrary_AssetName", "DMX Library")
```

<a id="sym-866290"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DMXEditorLibrary::GetAssetClass() const
```

Возвращает результат UDMXLibrary::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UDMXLibrary::StaticClass()
```

<a id="sym-866291"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_DMXEditorLibrary::GetAssetColor() const
```

Возвращает результат FColor с аргументами 62, 140, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(62, 140, 35)
```

<a id="sym-866292"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXEditorLibrary::GetAssetCategories() const
```

AST · строки 25–33

```
27 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("DMXEditorLibrary_AssetCategory", "Virtual Production")), LOCTEXT("DMXEditorLibrary_CategorySection", "DMX"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-866293"></a>

## UAssetDefinition_DMXEditorLibrary::OpenAssets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.cpp, строка 35 · function

```
EAssetCommandResult UAssetDefinition_DMXEditorLibrary::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 35–55

```
37 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
38 Объявляет — TArray<UDMXLibrary*> LibrariesToOpen;
39 Перебор — for (UObject* Obj : Objects)
41   Объявляет — UDMXLibrary* Library = Cast<UDMXLibrary>(Obj);
42   Если (Library)
44     Вызывает LibrariesToOpen.Add(Library)
48 Объявляет — FDMXEditorModule& DMXEditorModule = FDMXEditorModule::Get();
49 Перебор — for (UDMXLibrary* Library : LibrariesToOpen)
51   Вызывает DMXEditorModule.CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Library)
54 Возвращает EAssetCommandResult::Handled
```

<a id="sym-866294"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.h, строка 16 · prototype

```
FText UAssetDefinition_DMXEditorLibrary::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866289)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-866295"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DMXEditorLibrary::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866290)

<a id="sym-866296"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_DMXEditorLibrary::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866291)

<a id="sym-866297"></a>

## UAssetDefinition_DMXEditorLibrary::GetAssetCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DMXEditorLibrary::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866292)

<a id="sym-866298"></a>

## UAssetDefinition_DMXEditorLibrary::OpenAssets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/AssetDefinition/AssetDefinition_DMXEditorLibrary.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_DMXEditorLibrary::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866293)

<a id="sym-866299"></a>

## FDMXConflictMonitorCommands::FDMXConflictMonitorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXConflictMonitorCommands.cpp, строка 7 · function

```
FDMXConflictMonitorCommands::FDMXConflictMonitorCommands()
```

AST · строки 7–9

```
8 Инициализирует — : TCommands<FDMXConflictMonitorCommands>(TEXT("DMXConflictMonitor"), LOCTEXT("DMXConflictMonitor", "DMX Conflict Monitor"), NAME_None, FAppStyle::GetAppStyleSetName())
9 Пустое тело функции.
```

<a id="sym-866300"></a>

## FDMXConflictMonitorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXConflictMonitorCommands.cpp, строка 11 · function

```
void FDMXConflictMonitorCommands::RegisterCommands()
```

AST · строки 11–21

```
13 Вызывает UI_COMMAND(StartScan, "Start Scan", "Scans DMX Output Ports for conflicts. Does not scan inputs.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(PauseScan, "Pause Scan", "Pauses scanning for DMX conflicts.", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(ResumeScan, "Resume Scan", "Resumes scanning for DMX conflicts. ", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(StopScan, "Stop Scan", "Stops scanning for DMX conflicts.", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(ToggleAutoPause, "Auto Pause", "When active, the monitor pauses when a conflict was detected..", EUserInterfaceActionType::ToggleButton, FInputChord())
19 Вызывает UI_COMMAND(TogglePrintToLog, "Print to Log", "When active, prints conflicts to log. Only available when Auto Pause is enabled.", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND(ToggleRunWhenOpened, "Run when opened", "When enabled, the monitor automatically starts when opened..", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-866301"></a>

## FDMXConflictMonitorCommands::FDMXConflictMonitorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXConflictMonitorCommands.h, строка 13 · prototype

```
FDMXConflictMonitorCommands::FDMXConflictMonitorCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866299)

<a id="sym-866302"></a>

## FDMXConflictMonitorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXConflictMonitorCommands.h, строка 16 · prototype

```
void FDMXConflictMonitorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866300)

Комментарий исходника

```
~ Begin TCommands implementation
```

<a id="sym-866303"></a>

## FDMXEditorCommands::FDMXEditorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXEditorCommands.cpp, строка 7 · function

```
FDMXEditorCommands::FDMXEditorCommands()
```

AST · строки 7–9

```
8 Инициализирует — : TCommands<FDMXEditorCommands>(TEXT("DMXEditor"), LOCTEXT("DMXEditor", "DMX Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
9 Пустое тело функции.
```

<a id="sym-866304"></a>

## FDMXEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Commands/DMXEditorCommands.cpp, строка 11 · function

```
void FDMXEditorCommands::RegisterCommands()
```

AST · строки 11–34

```
13 Вызывает UI_COMMAND(GoToDocumentation, "View Documentation", "View documentation about DMX editor", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(ImportDMXLibrary, "Import", "Import the DMX Library from an MVR File", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(ExportDMXLibrary, "Export", "Exports the DMX Library to an MVR File", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(AddNewEntityFixtureType, "New Fixture Type", "Creates a new Fixture Type in this library", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(AddNewEntityFixturePatch, "Add Fixture", "Creates a new Fixture Patch in this library", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(AddNewFixtureTypeMode, "Add Mode", "Creates a new Mode in the Fixture Type", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(AddNewModeFunction, "Add Function", "Creates a new Function in the Mode", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(OpenChannelsMonitor, "Channel Monitor", "Open the Monitor for all DMX Channels in a Universe", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(OpenActivityMonitor, "Activity Monitor", "Open the Monitor for all DMX activity in a range of Universes", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(OpenConflictMonitor, "Conflict Monitor", "Open the Monitor to identify conflicting DMX being sent by the engine", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(OpenPatchTool, "Patch Tool", "Open the patch tool - Useful to patch many fixtures at once.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ToggleReceiveDMX, "Receive DMX", "Sets whether DMX is received in editor", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::M))
29 Вызывает UI_COMMAND(ToggleSendDMX, "Send DMX", "Sets whether DMX is sent from editor", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::N))
31 Вызывает UI_COMMAND(Align, "Align", "Aligns selected patches", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(Stack, "Stack", "Stacks selected patches", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(AutoAssignSelectedUniverse, "Auto-Assign in selected Universe", "Auto-assigns selected patches to first consecutive range of free channels, starting from the selected Universe.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-866305"></a>

## FDMXAttributeNameCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXAttributeNameCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDMXAttributeNameCustomization>()
```

<a id="sym-866306"></a>

## FDMXAttributeNameCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 21 · function

```
void FDMXAttributeNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–67

```
23 Записывает в StructPropertyHandle значение InPropertyHandle
24 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FDMXAttributeName::StaticStruct())
26 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
28 Записывает в NameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXAttributeName, Name))
30 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
31 Если (!ProtocolSettings)
33   Завершает вызов без значения
36 Объявляет — TArray<FName> Attributes;
37 Перебор — for (const FDMXAttribute& Attribute : ProtocolSettings->Attributes)
39   Вызывает Attributes.Add(Attribute.Name)
42 Операция — InHeaderRow .IsEnabled(MakeAttributeLambda([this, InPropertyHandle] { return !InPropertyHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled(); })) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(0.0f) [ SNew(SNameListPicker) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FDMXAttributeNameCustomization::HasMultipleValues) .OptionsSource(Attributes) .Value(this, &FDMXAttributeNameCustomization::GetValue) .bDisplayWarningIcon(true) .OnValueChanged(this, &FDMXAttributeNameCustomization::SetValue) ]
64 Вызывает ProtocolSettings->GetOnDefaultAttributesChanged().AddSP(this, &FDMXAttributeNameCustomization::RequestRefresh)
66 Вызывает NameHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXAttributeNameCustomization::RequestRefresh))
```

<a id="sym-866307"></a>

## FDMXAttributeNameCustomization::CustomizeHeader::__anon7c1080450102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 44 · function

```
FDMXAttributeNameCustomization::CustomizeHeader::__anon7c1080450102
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this, InPropertyHandle]
45 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled()
```

<a id="sym-866308"></a>

## FDMXAttributeNameCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 69 · function

```
void FDMXAttributeNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 69–72

```
70 Пустое тело функции.
```

<a id="sym-866309"></a>

## FDMXAttributeNameCustomization::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 74 · function

```
FName FDMXAttributeNameCustomization::GetValue() const
```

AST · строки 74–80

```
76 Объявляет — FName Name;
77 Вызывает NameHandle->GetValue(Name)
79 Возвращает Name
```

<a id="sym-866310"></a>

## FDMXAttributeNameCustomization::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 82 · function

```
void FDMXAttributeNameCustomization::SetValue(FName NewValue)
```

AST · строки 82–87

```
84 Объявляет — const FScopedTransaction SetAttributeValueTransaction(NSLOCTEXT("DMXAttributeNameCustomization", "SetAttributeValueTransaction", "Set Fixture Function Attribute Name"));
86 Вызывает NameHandle->SetValue(NewValue)
```

<a id="sym-866311"></a>

## FDMXAttributeNameCustomization::HasMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 89 · function

```
bool FDMXAttributeNameCustomization::HasMultipleValues() const
```

AST · строки 89–124

```
91 Объявляет — TArray<const void*> RawData;
92 Вызывает StructPropertyHandle->AccessRawData(RawData)
93 Если (RawData.Num() == 1)
95   Возвращает false
98 Объявляет — TOptional<FDMXAttributeName> CompareAgainst;
99 Перебор — for (const void* RawPtr : RawData)
101   Если (RawPtr == nullptr)
103     Если (CompareAgainst.IsSet())
105       Возвращает false
108   Иначе
110     Объявляет — const FDMXAttributeName* ThisValue = reinterpret_cast<const FDMXAttributeName*>(RawPtr);
112     Если (!CompareAgainst.IsSet())
114       Записывает в CompareAgainst значение *ThisValue
116     Иначе
116       Если (!(*ThisValue == CompareAgainst.GetValue()))
118         Возвращает true
123 Возвращает false
```

<a id="sym-866312"></a>

## FDMXAttributeNameCustomization::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 126 · function

```
void FDMXAttributeNameCustomization::RequestRefresh()
```

AST · строки 126–132

```
128 Если (!RefreshHandle.IsValid())
130   Записывает в RefreshHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &FDMXAttributeNameCustomization::Refresh))
```

<a id="sym-866313"></a>

## FDMXAttributeNameCustomization::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.cpp, строка 134 · function

```
void FDMXAttributeNameCustomization::Refresh()
```

AST · строки 134–138

```
136 Вызывает RefreshHandle.Invalidate()
137 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-866314"></a>

## FDMXAttributeNameCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 25 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXAttributeNameCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866305)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-866315"></a>

## FDMXAttributeNameCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 28 · prototype

```
void FDMXAttributeNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866306)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-866316"></a>

## FDMXAttributeNameCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 29 · prototype

```
void FDMXAttributeNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866308)

<a id="sym-866317"></a>

## FDMXAttributeNameCustomization::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 34 · prototype

```
FName FDMXAttributeNameCustomization::GetValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866309)

Комментарий исходника

```
Returns the value as FName
```

<a id="sym-866318"></a>

## FDMXAttributeNameCustomization::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 37 · prototype

```
void FDMXAttributeNameCustomization::SetValue(FName NewValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866310)

Комментарий исходника

```
Sets the value
```

<a id="sym-866319"></a>

## FDMXAttributeNameCustomization::HasMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 40 · prototype

```
bool FDMXAttributeNameCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866311)

Комментарий исходника

```
True if the customization displays multiple values
```

<a id="sym-866320"></a>

## FDMXAttributeNameCustomization::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 43 · prototype

```
void FDMXAttributeNameCustomization::RequestRefresh()
```

[Разбор связанной реализации](symbols-0867.md#sym-866312)

Комментарий исходника

```
Requests a refresh of the customization
```

<a id="sym-866321"></a>

## FDMXAttributeNameCustomization::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAttributeNameCustomization.h, строка 46 · prototype

```
void FDMXAttributeNameCustomization::Refresh()
```

[Разбор связанной реализации](symbols-0867.md#sym-866313)

Комментарий исходника

```
Refreshes instantly
```

<a id="sym-866322"></a>

## FDMXAutoExpandedStructCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXAutoExpandedStructCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDMXAutoExpandedStructCustomization>()
```

<a id="sym-866323"></a>

## FDMXAutoExpandedStructCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.cpp, строка 15 · function

```
void FDMXAutoExpandedStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–32

```
17 Объявляет — constexpr TCHAR ShowOnlyInnerPropertiesMetaDataName[] = TEXT("ShowOnlyInnerProperties");
18 Объявляет — bool bShowHeader = !InPropertyHandle->HasMetaData(ShowOnlyInnerPropertiesMetaDataName);
19 Если (bShowHeader)
21   Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-866324"></a>

## FDMXAutoExpandedStructCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.cpp, строка 34 · function

```
void FDMXAutoExpandedStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–47

```
36 Объявляет — uint32 NumChildren;
37 Если (InPropertyHandle->GetNumChildren(NumChildren) != FPropertyAccess::Success)
39   Завершает вызов без значения
42 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
44   Объявляет — const TSharedRef<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
45   Вызывает InChildBuilder.AddProperty(ChildHandle).ShouldAutoExpand(true)
```

<a id="sym-866325"></a>

## FDMXAutoExpandedStructCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXAutoExpandedStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866322)

Комментарий исходника

```
Creates an instance of the property type customization
```

<a id="sym-866326"></a>

## FDMXAutoExpandedStructCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.h, строка 18 · prototype

```
void FDMXAutoExpandedStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866323)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-866327"></a>

## FDMXAutoExpandedStructCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXAutoExpandedStructCustomization.h, строка 19 · prototype

```
void FDMXAutoExpandedStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866324)

<a id="sym-866328"></a>

## FDMXEntityFixturePatchDetails::FDMXEntityFixturePatchDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 17 · function

```
FDMXEntityFixturePatchDetails::FDMXEntityFixturePatchDetails(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

AST · строки 17–19

```
18 Инициализирует — : DMXEditorPtr(InDMXEditorPtr)
19 Пустое тело функции.
```

<a id="sym-866329"></a>

## FDMXEntityFixturePatchDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> FDMXEntityFixturePatchDetails::MakeInstance(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FDMXEntityFixturePatchDetails>(InDMXEditorPtr)
```

<a id="sym-866330"></a>

## FDMXEntityFixturePatchDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 26 · function

```
void FDMXEntityFixturePatchDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–81

```
28 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
30 Записывает в ParentFixtureTypeHandle значение DetailBuilder.GetProperty(UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked())
31 Записывает в ActiveModeHandle значение DetailBuilder.GetProperty(UDMXEntityFixturePatch::GetActiveModePropertyNameChecked())
34 Записывает в UniverseIDHandle значение DetailBuilder.GetProperty(UDMXEntityFixturePatch::GetUniverseIDPropertyNameChecked())
35 Вызывает UniverseIDHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXEntityFixturePatchDetails::OnUniverseIDChanged))
38 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &FDMXEntityFixturePatchDetails::OnFixtureTypeChanged)
41 Операция — DetailBuilder.EditDefaultProperty(ParentFixtureTypeHandle)->CustomWidget(false) .NameContent() [ ParentFixtureTypeHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(400.0f) [ SNew(SDMXEntityPickerButton<UDMXEntityFixtureType>) .DMXEditor(DMXEditorPtr) .CurrentEntity(this, &FDMXEntityFixturePatchDetails::GetParentFixtureType) .OnEntitySelected(this, &FDMXEntityFixturePatchDetails::OnParentFixtureTypeChanged) .HasMultipleValues(this, &FDMXEntityFixturePatchDetails::IsParentFixtureTypeMultipleValues) ]
58 Объявляет — TSharedPtr<uint32> DefaultSelectedActiveMode = nullptr;
59 Вызывает GenerateActiveModesSource()
61 Операция — DetailBuilder.EditDefaultProperty(ActiveModeHandle)->CustomWidget(false) .NameContent() [ ActiveModeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(ActiveModeComboBox, SComboBox<TSharedPtr<uint32>>) .IsEnabled(this, &FDMXEntityFixturePatchDetails::IsActiveModeEditable) .OptionsSource(&ActiveModesSource) .OnGenerateWidget(this, &FDMXEntityFixturePatchDetails::GenerateActiveModeWidget) .OnSelectionChanged(this, &FDMXEntityFixturePatchDetails::OnActiveModeChanged) .InitiallySelectedItem(DefaultSelectedActiveMode) [ SNew(STextBlock) .MinDesiredWidth(50.0f) .Text(this, &FDMXEntityFixturePatchDetails::GetCurrentActiveModeLabel) .Font(DetailBuilder.GetDetailFont()) ] ]
```

<a id="sym-866331"></a>

## FDMXEntityFixturePatchDetails::GenerateActiveModeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 83 · function

```
TSharedRef<SWidget> FDMXEntityFixturePatchDetails::GenerateActiveModeWidget(const TSharedPtr<uint32> InMode) const
```

AST · строки 83–102

```
85 Объявляет — UObject* Object = nullptr;
87 Если (ParentFixtureTypeHandle->GetValue(Object) == FPropertyAccess::Success && Object != nullptr)
89   Если (UDMXEntityFixtureType* Patch = Cast<UDMXEntityFixtureType>(Object))
91     Если (InMode.IsValid() && Patch->Modes.IsValidIndex(*InMode))
94       Возвращает SNew(STextBlock) .Text(FText::FromString(Patch->Modes[*InMode].ModeName))
101 Возвращает SNullWidget::NullWidget
```

<a id="sym-866332"></a>

## FDMXEntityFixturePatchDetails::OnParentFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 104 · function

```
void FDMXEntityFixturePatchDetails::OnParentFixtureTypeChanged(UDMXEntity * NewTemplate) const
```

AST · строки 104–108

```
106 Вызывает ParentFixtureTypeHandle->SetValue(Cast<UDMXEntityFixtureType>(NewTemplate))
107 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-866333"></a>

## FDMXEntityFixturePatchDetails::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 110 · function

```
void FDMXEntityFixturePatchDetails::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 110–116

```
112 Вызывает GenerateActiveModesSource()
113 Вызывает ActiveModeComboBox->RefreshOptions()
115 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-866334"></a>

## FDMXEntityFixturePatchDetails::OnUniverseIDChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 118 · function

```
void FDMXEntityFixturePatchDetails::OnUniverseIDChanged()
```

AST · строки 118–131

```
120 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = DMXEditorPtr.Pin();
121 Если (!DMXEditor.IsValid())
123   Завершает вызов без значения
126 Объявляет — int32 UniverseID;
127 Если (UniverseIDHandle->GetValue(UniverseID) == FPropertyAccess::Success)
129   Вызывает DMXEditor->GetFixturePatchSharedData()->SelectUniverse(UniverseID)
```

<a id="sym-866335"></a>

## FDMXEntityFixturePatchDetails::OnActiveModeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 133 · function

```
void FDMXEntityFixturePatchDetails::OnActiveModeChanged(const TSharedPtr<uint32> InSelectedMode,ESelectInfo::Type SelectInfo)
```

AST · строки 133–139

```
135 Если (InSelectedMode.IsValid())
137   Вызывает ActiveModeHandle->SetValue(*InSelectedMode)
```

<a id="sym-866336"></a>

## FDMXEntityFixturePatchDetails::GenerateActiveModesSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 141 · function

```
void FDMXEntityFixturePatchDetails::GenerateActiveModesSource()
```

AST · строки 141–157

```
143 Вызывает ActiveModesSource.Reset()
145 Объявляет — UObject* Object = nullptr;
146 Если (ParentFixtureTypeHandle->GetValue(Object) == FPropertyAccess::Success)
148   Если (UDMXEntityFixtureType* Fixture = Cast<UDMXEntityFixtureType>(Object))
150     Объявляет — const uint32 NumModes = Fixture->Modes.Num();
151     Цикл — for (uint32 ModeIndex = 0; ModeIndex < NumModes; ++ModeIndex)
153       Вызывает ActiveModesSource.Add(MakeShared<uint32>(ModeIndex))
```

<a id="sym-866337"></a>

## FDMXEntityFixturePatchDetails::GetParentFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 159 · function

```
TWeakObjectPtr<UDMXEntityFixtureType> FDMXEntityFixturePatchDetails::GetParentFixtureType() const
```

AST · строки 159–167

```
161 Объявляет — UObject* Object;
162 Если (ParentFixtureTypeHandle->GetValue(Object) == FPropertyAccess::Success)
164   Возвращает Cast<UDMXEntityFixtureType>(Object)
166 Возвращает nullptr
```

<a id="sym-866338"></a>

## FDMXEntityFixturePatchDetails::IsParentFixtureTypeMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 169 · function

```
bool FDMXEntityFixturePatchDetails::IsParentFixtureTypeMultipleValues() const
```

AST · строки 169–173

```
171 Объявляет — UObject* Object;
172 Возвращает ParentFixtureTypeHandle->GetValue(Object) == FPropertyAccess::MultipleValues
```

<a id="sym-866339"></a>

## FDMXEntityFixturePatchDetails::IsActiveModeEditable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 175 · function

```
bool FDMXEntityFixturePatchDetails::IsActiveModeEditable() const
```

AST · строки 175–189

```
177 Объявляет — UObject* Object = nullptr;
178 Если (ParentFixtureTypeHandle->GetValue(Object) == FPropertyAccess::Success && Object)
180   Если (UDMXEntityFixtureType* Fixture = Cast<UDMXEntityFixtureType>(Object))
182     Возвращает Fixture->Modes.Num() > 0
185   Возвращает false
188 Возвращает false
```

<a id="sym-866340"></a>

## FDMXEntityFixturePatchDetails::GetCurrentActiveModeLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 191 · function

```
FText FDMXEntityFixturePatchDetails::GetCurrentActiveModeLabel() const
```

AST · строки 191–232

```
193 Объявляет — static const FText MultipleValuesLabel = LOCTEXT("MultipleValuesLabel", "Multiple Values");
194 Объявляет — static const FText NullTypeLabel = LOCTEXT("NullFixtureTypeLabel", "No Fixture Type selected");
195 Объявляет — static const FText MultipleTypesLabel = LOCTEXT("MultipleFixtureTypesLabel", "Multiple Fixture Types Selected");
196 Объявляет — static const FText NoModesLabel = LOCTEXT("NoModesLabel", "No Modes in Fixture Type");
198 Объявляет — UObject* Object = nullptr;
199 Объявляет — const FPropertyAccess::Result FixtureTemplateAccessResult = ParentFixtureTypeHandle->GetValue(Object);
200 Объявляет — UDMXEntityFixtureType* FixtureTemplate = Cast<UDMXEntityFixtureType>(Object);
203 Если (FixtureTemplateAccessResult == FPropertyAccess::Success)
206   Если (FixtureTemplate != nullptr)
209     Объявляет — int32 ModeValue = 0;
210     Если (ActiveModeHandle->GetValue(ModeValue) == FPropertyAccess::Success)
212       Объявляет — const TArray<FDMXFixtureMode>& CurrentModes = FixtureTemplate->Modes;
213       Если (CurrentModes.Num() > 0 && CurrentModes.IsValidIndex(ModeValue))
215         Возвращает FText::FromString( CurrentModes[ModeValue].ModeName )
219       Иначе
221         Возвращает NoModesLabel
225     Возвращает MultipleValuesLabel
228   Возвращает NullTypeLabel
231 Возвращает MultipleTypesLabel
```

<a id="sym-866341"></a>

## FDMXEntityFixturePatchDetails::SetActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.cpp, строка 234 · function

```
void FDMXEntityFixturePatchDetails::SetActiveMode(int32 ModeIndex)
```

AST · строки 234–257

```
236 Объявляет — TArray<UObject*> OuterObjects;
237 Вызывает ActiveModeHandle->GetOuterObjects(OuterObjects)
239 Если (OuterObjects.Num() > 0)
241   Перебор — for (UObject* Object : OuterObjects)
243     Объявляет — UDMXEntityFixturePatch* Patch = CastChecked<UDMXEntityFixturePatch>(Object);
244     Если (Patch->GetActiveModeIndex() == ModeIndex)
246       Переходит к следующей итерации — continue;
249     Вызывает Patch->Modify()
250     Вызывает Patch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetActiveModePropertyNameChecked()))
252     Вызывает Patch->SetActiveModeIndex(ModeIndex)
254     Вызывает Patch->PostEditChange()
```

<a id="sym-866342"></a>

## FDMXEntityFixturePatchDetails::FDMXEntityFixturePatchDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 26 · prototype

```
FDMXEntityFixturePatchDetails::FDMXEntityFixturePatchDetails(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

[Разбор связанной реализации](symbols-0867.md#sym-866328)

Комментарий исходника

```
Constructor
```

<a id="sym-866343"></a>

## FDMXEntityFixturePatchDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FDMXEntityFixturePatchDetails::MakeInstance(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

[Разбор связанной реализации](symbols-0867.md#sym-866329)

Комментарий исходника

```
Creates a detail customization instance
```

<a id="sym-866344"></a>

## FDMXEntityFixturePatchDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 33 · prototype

```
void FDMXEntityFixturePatchDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866330)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-866345"></a>

## FDMXEntityFixturePatchDetails::GenerateActiveModeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 38 · prototype

```
TSharedRef<SWidget> FDMXEntityFixturePatchDetails::GenerateActiveModeWidget(const TSharedPtr<uint32> InMode) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866331)

Комментарий исходника

```
Generates the customized ActiveMode property widget
```

<a id="sym-866346"></a>

## FDMXEntityFixturePatchDetails::OnParentFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 41 · prototype

```
void FDMXEntityFixturePatchDetails::OnParentFixtureTypeChanged(UDMXEntity * NewTemplate) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866332)

Комментарий исходника

```
Called when the ParentFixtureType property changed
```

<a id="sym-866347"></a>

## FDMXEntityFixturePatchDetails::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 44 · prototype

```
void FDMXEntityFixturePatchDetails::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866333)

Комментарий исходника

```
Called when a Mode in the Modes Array property changed
```

<a id="sym-866348"></a>

## FDMXEntityFixturePatchDetails::OnUniverseIDChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 47 · prototype

```
void FDMXEntityFixturePatchDetails::OnUniverseIDChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866334)

Комментарий исходника

```
Called when the UniverseID property changed
```

<a id="sym-866349"></a>

## FDMXEntityFixturePatchDetails::OnActiveModeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 50 · prototype

```
void FDMXEntityFixturePatchDetails::OnActiveModeChanged(const TSharedPtr<uint32> InSelectedMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0867.md#sym-866335)

Комментарий исходника

```
Called when the ActiveMode property changed
```

<a id="sym-866350"></a>

## FDMXEntityFixturePatchDetails::GenerateActiveModesSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 53 · prototype

```
void FDMXEntityFixturePatchDetails::GenerateActiveModesSource()
```

[Разбор связанной реализации](symbols-0867.md#sym-866336)

Комментарий исходника

```
Generates the Array of available mode in the ActiveModeSource member array
```

<a id="sym-866351"></a>

## FDMXEntityFixturePatchDetails::GetParentFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 56 · prototype

```
TWeakObjectPtr<UDMXEntityFixtureType> FDMXEntityFixturePatchDetails::GetParentFixtureType() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866337)

Комментарий исходника

```
Returns the Fixture Type the patch uses
```

<a id="sym-866352"></a>

## FDMXEntityFixturePatchDetails::IsParentFixtureTypeMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 59 · prototype

```
bool FDMXEntityFixturePatchDetails::IsParentFixtureTypeMultipleValues() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866338)

Комментарий исходника

```
Returns true if the ParentFixtureType property has multiple values
```

<a id="sym-866353"></a>

## FDMXEntityFixturePatchDetails::IsActiveModeEditable

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 62 · prototype

```
bool FDMXEntityFixturePatchDetails::IsActiveModeEditable() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866339)

Комментарий исходника

```
Returns true if the ActiveMode property is editable
```

<a id="sym-866354"></a>

## FDMXEntityFixturePatchDetails::GetCurrentActiveModeLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 65 · prototype

```
FText FDMXEntityFixturePatchDetails::GetCurrentActiveModeLabel() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866340)

Комментарий исходника

```
Returns a label for the currently active mode
```

<a id="sym-866355"></a>

## FDMXEntityFixturePatchDetails::SetActiveMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixturePatchDetails.h, строка 68 · prototype

```
void FDMXEntityFixturePatchDetails::SetActiveMode(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0867.md#sym-866341)

Комментарий исходника

```
Sets the ActiveMode to specified value
```

<a id="sym-866356"></a>

## FDMXEntityFixtureTypeDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FDMXEntityFixtureTypeDetails::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FDMXEntityFixtureTypeDetails>()
```

<a id="sym-866357"></a>

## FDMXEntityFixtureTypeDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.cpp, строка 24 · function

```
void FDMXEntityFixtureTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–82

```
26 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
30 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes))
35 Записывает в GDTFSourceHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, GDTFSource))
36 Вызывает GDTFSourceHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXEntityFixtureTypeDetails::OnGDTFSourceChanged))
41 Объявляет — const TSharedRef<IPropertyHandle> ExportGeneratedGDTFHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, bExportGeneratedGDTF));
42 Объявляет — const FName GDTFCategory = ExportGeneratedGDTFHandle->GetDefaultCategoryName();
43 Вызывает DetailBuilder.EditCategory(GDTFCategory) .AddProperty(ExportGeneratedGDTFHandle, EPropertyLocation::Advanced) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility))
50 Объявляет — const FName GDTFCategoryName = GDTFSourceHandle->GetDefaultCategoryName();
51 Объявляет — const FText EmptyFilterText = FText::GetEmpty();
53 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(GDTFCategoryName);
55 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
56 Вызывает CategoryBuilder.GetDefaultProperties(DefaultProperties)
58 Перебор — for (const TSharedRef<IPropertyHandle>& DefaultProperty : DefaultProperties)
60   Вызывает CategoryBuilder.AddProperty(DefaultProperty)
63 Вызывает CategoryBuilder .AddCustomRow(EmptyFilterText) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Text(LOCTEXT("ResetToGDTFLabel", "Reset To GDTF")) .ToolTipText(LOCTEXT("ResetToGDTFTooltip", "Resets the Fixture Type to the state defined in the GDTF")) .OnClicked(this, &FDMXEntityFixtureTypeDetails::OnResetToGDTFClicked) ] ] .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility))
```

<a id="sym-866358"></a>

## FDMXEntityFixtureTypeDetails::OnGDTFSourceChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.cpp, строка 84 · function

```
void FDMXEntityFixtureTypeDetails::OnGDTFSourceChanged()
```

AST · строки 84–138

```
86 Объявляет — using namespace UE::DMX::GDTF;
88 Объявляет — TArray<void*> RawDataArray;
89 Вызывает GDTFSourceHandle->AccessRawData(RawDataArray)
91 Объявляет — TSoftObjectPtr<UDMXImportGDTF>* GDTFAssetPtr = nullptr;
92 Если (!RawDataArray.IsEmpty())
94   Записывает в GDTFAssetPtr значение reinterpret_cast<TSoftObjectPtr<UDMXImportGDTF>*>(RawDataArray[0])
97 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyUtilities->GetSelectedObjects();
98 Если (GDTFAssetPtr)
100   Если (UDMXImportGDTF* GDTF = GDTFAssetPtr->LoadSynchronous())
102     Перебор — for (const TWeakObjectPtr<UObject>& WeakFixtureTypeObject : SelectedObjects)
104       Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(WeakFixtureTypeObject.Get()))
106         Вызывает FixtureType->PreEditChange(nullptr)
109         Объявляет — constexpr bool bUpdateFixtureTypeName = true;
110         Вызывает FDMXGDTFToFixtureTypeConverter::ConvertGDTF(*FixtureType, *GDTF, bUpdateFixtureTypeName)
113         Записывает в FixtureType->ActorClassToSpawn значение GDTF->GetActorClass()
115         Вызывает FixtureType->PostEditChange()
119   Иначе
121     Перебор — for (const TWeakObjectPtr<UObject>& WeakFixtureTypeObject : SelectedObjects)
123       Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(WeakFixtureTypeObject.Get()))
125         Вызывает FixtureType->PreEditChange(nullptr)
128         Вызывает FixtureType->Modes.Reset()
131         Вызывает FixtureType->ActorClassToSpawn.Reset()
133         Вызывает FixtureType->PostEditChange()
```

<a id="sym-866359"></a>

## FDMXEntityFixtureTypeDetails::OnResetToGDTFClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.cpp, строка 140 · function

```
FReply FDMXEntityFixtureTypeDetails::OnResetToGDTFClicked()
```

AST · строки 140–148

```
142 Объявляет — const FScopedTransaction ResetToGDTFTransaction(LOCTEXT("ResetToGDTFTransaction", "Reset To GDTF"));
145 Вызывает OnGDTFSourceChanged()
147 Возвращает FReply::Handled()
```

<a id="sym-866360"></a>

## FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.cpp, строка 150 · function

```
EVisibility FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility() const
```

AST · строки 150–164

```
152 Объявляет — TArray<const void*> RawDataArray;
153 Вызывает GDTFSourceHandle->AccessRawData(RawDataArray)
155 Если (!RawDataArray.IsEmpty())
157   Объявляет — const TSoftObjectPtr<UDMXImportGDTF>* GDTFAssetPtr = reinterpret_cast<const TSoftObjectPtr<UDMXImportGDTF>*>(RawDataArray[0]);
159   Объявляет — const bool bHasGDTF = GDTFAssetPtr && GDTFAssetPtr->IsValid();
160   Возвращает bHasGDTF ? EVisibility::Visible : EVisibility::Collapsed
163 Возвращает EVisibility::Collapsed
```

<a id="sym-866361"></a>

## FDMXEntityFixtureTypeDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FDMXEntityFixtureTypeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866356)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-866362"></a>

## FDMXEntityFixtureTypeDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.h, строка 23 · prototype

```
void FDMXEntityFixtureTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866357)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-866363"></a>

## FDMXEntityFixtureTypeDetails::OnGDTFSourceChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.h, строка 28 · prototype

```
void FDMXEntityFixtureTypeDetails::OnGDTFSourceChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866358)

Комментарий исходника

```
Called when the GDTFSource property changed
```

<a id="sym-866364"></a>

## FDMXEntityFixtureTypeDetails::OnResetToGDTFClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.h, строка 31 · prototype

```
FReply FDMXEntityFixtureTypeDetails::OnResetToGDTFClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866359)

Комментарий исходника

```
Called when the Reset To GDTF button was clicked
```

<a id="sym-866365"></a>

## FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityFixtureTypeDetails.h, строка 34 · prototype

```
EVisibility FDMXEntityFixtureTypeDetails::GetGDTFOptionsVisibility() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866360)

Комментарий исходника

```
Returns the visibility of the GDTF options, they're only visible if there is a GDTF
```

<a id="sym-866366"></a>

## FDMXEntityReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXEntityReferenceCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FDMXEntityReferenceCustomization>()
```

<a id="sym-866367"></a>

## FDMXEntityReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 23 · function

```
void FDMXEntityReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 23–49

```
25 Записывает в StructHandle значение InPropertyHandle
27 Объявляет — constexpr TCHAR ShowOnlyInnerPropertiesMetaDataName[] = TEXT("ShowOnlyInnerProperties");
28 Объявляет — bool bShowHeader = !InPropertyHandle->HasMetaData(ShowOnlyInnerPropertiesMetaDataName);
29 Если (bShowHeader)
32   Объявляет — TSharedRef<SWidget> ValueContent = !ShouldDisplayLibrary() ? CreateEntityPickerWidget(InPropertyHandle) : InPropertyHandle->CreatePropertyValueWidget(false);
36   Операция — InHeaderRow .ShouldAutoExpand(true) .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(400.0f) [ ValueContent ]
```

<a id="sym-866368"></a>

## FDMXEntityReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 51 · function

```
void FDMXEntityReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 51–94

```
53 Если (!ShouldDisplayLibrary())
56   Завершает вызов без значения
60 Объявляет — uint32 NumChildren;
61 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
62 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
63 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
65   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
66   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
67   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
71 Перебор — for (const TPair<FName, TSharedPtr<IPropertyHandle>>& PropertyHandlePair : PropertyHandles)
73   Если ((PropertyHandlePair.Key == GET_MEMBER_NAME_CHECKED(FDMXEntityReference, DMXLibrary) && ShouldDisplayLibrary()) || (PropertyHandlePair.Key != GET_MEMBER_NAME_CHECKED(FDMXEntityReference, DMXLibrary) && PropertyHandlePair.Key != "EntityId"))
76     Вызывает InChildBuilder.AddProperty(PropertyHandlePair.Value.ToSharedRef())
81 Операция — InChildBuilder.AddCustomRow(LOCTEXT("EntityReferencePickerSearchText", "Entity")) .NameContent() [ SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) .Text(this, &FDMXEntityReferenceCustomization::GetPickerPropertyLabel) ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(400.0f) [ CreateEntityPickerWidget(InPropertyHandle) ]
```

<a id="sym-866369"></a>

## FDMXEntityReferenceCustomization::ShouldDisplayLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 96 · function

```
bool FDMXEntityReferenceCustomization::ShouldDisplayLibrary() const
```

AST · строки 96–111

```
98 Объявляет — TArray<const void*> RawDataArr;
99 Вызывает StructHandle->AccessRawData(RawDataArr)
101 Перебор — for (const void* RawData : RawDataArr)
103   Объявляет — const FDMXEntityReference* EntityRefPtr = reinterpret_cast<const FDMXEntityReference*>(RawData);
104   Если (!EntityRefPtr->bDisplayLibraryPicker)
106     Возвращает false
110 Возвращает true
```

<a id="sym-866370"></a>

## FDMXEntityReferenceCustomization::CreateEntityPickerWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 113 · function

```
TSharedRef<SWidget> FDMXEntityReferenceCustomization::CreateEntityPickerWidget(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

AST · строки 113–122

```
115 Возвращает SNew(SDMXEntityPickerButton<UDMXEntity>) .CurrentEntity(this, &FDMXEntityReferenceCustomization::GetCurrentEntity) .HasMultipleValues(this, &FDMXEntityReferenceCustomization::GetEntityIsMultipleValues) .OnEntitySelected(this, &FDMXEntityReferenceCustomization::OnEntitySelected) .EntityTypeFilter(this, &FDMXEntityReferenceCustomization::GetEntityType) .DMXLibrary(this, &FDMXEntityReferenceCustomization::GetDMXLibrary) .IsEnabled(this, &FDMXEntityReferenceCustomization::GetPickerEnabled)
```

<a id="sym-866371"></a>

## FDMXEntityReferenceCustomization::GetPickerPropertyLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 124 · function

```
FText FDMXEntityReferenceCustomization::GetPickerPropertyLabel() const
```

AST · строки 124–132

```
126 Если (TSubclassOf<UDMXEntity> EntityType = GetEntityType())
128   Возвращает FDMXEditorUtils::GetEntityTypeNameText(EntityType, false)
131 Возвращает LOCTEXT("GenericTypeEntityLabel", "Entity")
```

<a id="sym-866372"></a>

## FDMXEntityReferenceCustomization::GetPickerEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 134 · function

```
bool FDMXEntityReferenceCustomization::GetPickerEnabled() const
```

AST · строки 134–139

```
136 Возвращает StructHandle->IsEditable() && GetEntityType() != nullptr
```

<a id="sym-866373"></a>

## FDMXEntityReferenceCustomization::GetCurrentEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 141 · function

```
TWeakObjectPtr<UDMXEntity> FDMXEntityReferenceCustomization::GetCurrentEntity() const
```

AST · строки 141–153

```
143 Если (GetEntityIsMultipleValues())
143   Возвращает nullptr
145 Объявляет — void* StructPtr = nullptr;
146 Если (StructHandle->GetValueData(StructPtr) == FPropertyAccess::Success && StructPtr != nullptr)
148   Объявляет — const FDMXEntityReference* EntityRef = reinterpret_cast<FDMXEntityReference*>(StructPtr);
149   Возвращает EntityRef->GetEntity()
152 Возвращает nullptr
```

<a id="sym-866374"></a>

## FDMXEntityReferenceCustomization::GetEntityIsMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 155 · function

```
bool FDMXEntityReferenceCustomization::GetEntityIsMultipleValues() const
```

AST · строки 155–186

```
157 Объявляет — TArray<void*> RawData;
158 Вызывает StructHandle->AccessRawData(RawData)
159 Если (RawData.IsEmpty() || RawData[0] == nullptr)
161   Возвращает true
164 Объявляет — bool bFirstEntitySet = false;
165 Объявляет — UDMXEntity* FirstEntityPtr = nullptr;
167 Перебор — for (const void* StructPtr : RawData)
169   Объявляет — const FDMXEntityReference* EntityRefPtr = reinterpret_cast<const FDMXEntityReference*>(StructPtr);
171   Если (bFirstEntitySet)
173     Если (EntityRefPtr->GetEntity() != FirstEntityPtr)
175       Возвращает true
178   Иначе
180     Записывает в FirstEntityPtr значение EntityRefPtr->GetEntity()
181     Записывает в bFirstEntitySet значение true
185 Возвращает false
```

<a id="sym-866375"></a>

## FDMXEntityReferenceCustomization::OnEntitySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 188 · function

```
void FDMXEntityReferenceCustomization::OnEntitySelected(UDMXEntity * NewEntity) const
```

AST · строки 188–199

```
190 Объявляет — FDMXEntityReference NewStructValues;
191 Вызывает NewStructValues.SetEntity(NewEntity)
194 Объявляет — FString TextValue;
195 Вызывает FDMXEntityReference::StaticStruct()->ExportText(TextValue, &NewStructValues, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
198 Вызывает ensure(StructHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Success)
```

<a id="sym-866376"></a>

## FDMXEntityReferenceCustomization::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 201 · function

```
TSubclassOf<UDMXEntity> FDMXEntityReferenceCustomization::GetEntityType() const
```

AST · строки 201–223

```
203 Объявляет — TArray<void*> RawData;
204 Вызывает StructHandle->AccessRawData(RawData)
205 Если (RawData[0] == nullptr)
207   Возвращает nullptr
210 Объявляет — const TSubclassOf<UDMXEntity> FirstEntityType = reinterpret_cast<FDMXEntityReference*>(RawData[0])->GetEntityType();
212 Перебор — for (const void* StructPtr : RawData)
214   Объявляет — const FDMXEntityReference* EntityRefPtr = reinterpret_cast<const FDMXEntityReference*>(StructPtr);
215   Если (EntityRefPtr->GetEntityType() != FirstEntityType)
218     Возвращает nullptr
222 Возвращает FirstEntityType
```

<a id="sym-866377"></a>

## FDMXEntityReferenceCustomization::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.cpp, строка 225 · function

```
TWeakObjectPtr<UDMXLibrary> FDMXEntityReferenceCustomization::GetDMXLibrary() const
```

AST · строки 225–234

```
227 Объявляет — TSharedPtr<IPropertyHandle> LibraryHandle = StructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXEntityReference, DMXLibrary));
228 Объявляет — UObject* Object = nullptr;
229 Если (LibraryHandle.IsValid() && LibraryHandle->GetValue(Object) == FPropertyAccess::Success)
231   Возвращает Cast<UDMXLibrary>(Object)
233 Возвращает nullptr
```

<a id="sym-866378"></a>

## FDMXEntityReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXEntityReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866366)

Комментарий исходника

```
Creates an instance of the property type customization
```

<a id="sym-866379"></a>

## FDMXEntityReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 25 · prototype

```
void FDMXEntityReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866367)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-866380"></a>

## FDMXEntityReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 26 · prototype

```
void FDMXEntityReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866368)

<a id="sym-866381"></a>

## FDMXEntityReferenceCustomization::ShouldDisplayLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 31 · prototype

```
bool FDMXEntityReferenceCustomization::ShouldDisplayLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866369)

Комментарий исходника

```
Returns whether the library field should be displayed
```

<a id="sym-866382"></a>

## FDMXEntityReferenceCustomization::CreateEntityPickerWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 34 · prototype

```
TSharedRef<SWidget> FDMXEntityReferenceCustomization::CreateEntityPickerWidget(TSharedPtr<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866370)

Комментарий исходника

```
Creates the widget where the entity can be picked
```

<a id="sym-866383"></a>

## FDMXEntityReferenceCustomization::GetPickerPropertyLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 37 · prototype

```
FText FDMXEntityReferenceCustomization::GetPickerPropertyLabel() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866371)

Комментарий исходника

```
Returns the label of the entity property
```

<a id="sym-866384"></a>

## FDMXEntityReferenceCustomization::GetPickerEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 40 · prototype

```
bool FDMXEntityReferenceCustomization::GetPickerEnabled() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866372)

Комментарий исходника

```
Returns true if the picker is enabled
```

<a id="sym-866385"></a>

## FDMXEntityReferenceCustomization::GetCurrentEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 43 · prototype

```
TWeakObjectPtr<UDMXEntity> FDMXEntityReferenceCustomization::GetCurrentEntity() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866373)

Комментарий исходника

```
Returns the currently selected entity
```

<a id="sym-866386"></a>

## FDMXEntityReferenceCustomization::GetEntityIsMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 46 · prototype

```
bool FDMXEntityReferenceCustomization::GetEntityIsMultipleValues() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866374)

Комментарий исходника

```
Returns true if multiple values are customized
```

<a id="sym-866387"></a>

## FDMXEntityReferenceCustomization::OnEntitySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 49 · prototype

```
void FDMXEntityReferenceCustomization::OnEntitySelected(UDMXEntity * NewEntity) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866375)

Комментарий исходника

```
Called when an entity was selected
```

<a id="sym-866388"></a>

## FDMXEntityReferenceCustomization::GetEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 52 · prototype

```
TSubclassOf<UDMXEntity> FDMXEntityReferenceCustomization::GetEntityType() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866376)

Комментарий исходника

```
Returns the type of entities that can be selected
```

<a id="sym-866389"></a>

## FDMXEntityReferenceCustomization::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXEntityReferenceCustomization.h, строка 55 · prototype

```
TWeakObjectPtr<UDMXLibrary> FDMXEntityReferenceCustomization::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866377)

Комментарий исходника

```
Returns the DMX library where the entity resides
```

<a id="sym-866390"></a>

## FDMXFixtureCategoryCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXFixtureCategoryCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FDMXFixtureCategoryCustomization>()
```

<a id="sym-866391"></a>

## FDMXFixtureCategoryCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 19 · function

```
void FDMXFixtureCategoryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–53

```
21 Записывает в StructPropertyHandle значение InPropertyHandle
22 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FDMXFixtureCategory::StaticStruct())
24 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtilities = CustomizationUtils.GetPropertyUtilities();
26 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
27 Если (!ProtocolSettings)
29   Завершает вызов без значения
32 Операция — InHeaderRow .IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled(); })) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(0.0f) [ SNew(SNameListPicker) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FDMXFixtureCategoryCustomization::HasMultipleValues) .OptionsSource(ProtocolSettings->FixtureCategories.Array()) .Value(this, &FDMXFixtureCategoryCustomization::GetValue) .bDisplayWarningIcon(true) .OnValueChanged(this, &FDMXFixtureCategoryCustomization::SetValue) ]
```

<a id="sym-866392"></a>

## FDMXFixtureCategoryCustomization::CustomizeHeader::__anon64f06cf50102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 34 · function

```
FDMXFixtureCategoryCustomization::CustomizeHeader::__anon64f06cf50102
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [=]
35 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtilities->IsPropertyEditingEnabled()
```

<a id="sym-866393"></a>

## FDMXFixtureCategoryCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 55 · function

```
void FDMXFixtureCategoryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-866394"></a>

## FDMXFixtureCategoryCustomization::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 60 · function

```
FName FDMXFixtureCategoryCustomization::GetValue() const
```

AST · строки 60–75

```
62 Объявляет — TArray<const void*> RawData;
63 Вызывает StructPropertyHandle->AccessRawData(RawData)
65 Перебор — for (const void* RawPtr : RawData)
67   Если (RawPtr != nullptr)
70     Возвращает reinterpret_cast<const FDMXFixtureCategory*>(RawPtr)->Name
74 Возвращает FName()
```

<a id="sym-866395"></a>

## FDMXFixtureCategoryCustomization::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 77 · function

```
void FDMXFixtureCategoryCustomization::SetValue(FName NewValue)
```

AST · строки 77–90

```
79 Объявляет — const TSharedPtr<IPropertyHandle> NameHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXFixtureCategory, Name));
82 Объявляет — FName OldValue;
83 Если (NameHandle->GetValue(OldValue) == FPropertyAccess::Success && OldValue != NewValue)
86   Вызывает NameHandle->NotifyPreChange()
87   Вызывает NameHandle->SetValue(NewValue)
88   Вызывает NameHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-866396"></a>

## FDMXFixtureCategoryCustomization::HasMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.cpp, строка 92 · function

```
bool FDMXFixtureCategoryCustomization::HasMultipleValues() const
```

AST · строки 92–127

```
94 Объявляет — TArray<const void*> RawData;
95 Вызывает StructPropertyHandle->AccessRawData(RawData)
96 Если (RawData.Num() == 1)
98   Возвращает false
101 Объявляет — TOptional<FDMXFixtureCategory> CompareAgainst;
102 Перебор — for (const void* RawPtr : RawData)
104   Если (RawPtr == nullptr)
106     Если (CompareAgainst.IsSet())
108       Возвращает false
111   Иначе
113     Объявляет — const FDMXFixtureCategory* ThisValue = reinterpret_cast<const FDMXFixtureCategory*>(RawPtr);
115     Если (!CompareAgainst.IsSet())
117       Записывает в CompareAgainst значение *ThisValue
119     Иначе
119       Если (!(*ThisValue == CompareAgainst.GetValue()))
121         Возвращает true
126 Возвращает false
```

<a id="sym-866397"></a>

## FDMXFixtureCategoryCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXFixtureCategoryCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866390)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-866398"></a>

## FDMXFixtureCategoryCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 25 · prototype

```
void FDMXFixtureCategoryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866391)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-866399"></a>

## FDMXFixtureCategoryCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 26 · prototype

```
void FDMXFixtureCategoryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866393)

<a id="sym-866400"></a>

## FDMXFixtureCategoryCustomization::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 31 · prototype

```
FName FDMXFixtureCategoryCustomization::GetValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866394)

Комментарий исходника

```
Returns the value as FName
```

<a id="sym-866401"></a>

## FDMXFixtureCategoryCustomization::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 34 · prototype

```
void FDMXFixtureCategoryCustomization::SetValue(FName NewValue)
```

[Разбор связанной реализации](symbols-0867.md#sym-866395)

Комментарий исходника

```
Sets the value
```

<a id="sym-866402"></a>

## FDMXFixtureCategoryCustomization::HasMultipleValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureCategoryCustomization.h, строка 37 · prototype

```
bool FDMXFixtureCategoryCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866396)

Комментарий исходника

```
True if the customization displays multiple values
```

<a id="sym-866403"></a>

## UE::DMX::FDMXFixtureFunctionCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureFunctionCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::DMX::FDMXFixtureFunctionCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FDMXFixtureFunctionCustomization>()
```

<a id="sym-866404"></a>

## UE::DMX::FDMXFixtureFunctionCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureFunctionCustomization.cpp, строка 18 · function

```
void UE::DMX::FDMXFixtureFunctionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–43

```
20 Объявляет — uint32 NumChildren;
21 Если (InPropertyHandle->GetNumChildren(NumChildren) != FPropertyAccess::Success)
23   Завершает вызов без значения
26 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
28   Объявляет — const TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
31   Если (!ChildHandle.IsValid() || !ChildHandle->IsValidHandle() || ChildHandle->GetProperty()->GetFName() == FDMXFixtureFunction::GetPhysicalDefaultValuePropertyName() || ChildHandle->GetProperty()->GetFName() == FDMXFixtureFunction::GetPhysicalUnitPropertyName() || ChildHandle->GetProperty()->GetFName() == FDMXFixtureFunction::GetPhysicalFromPropertyName() || ChildHandle->GetProperty()->GetFName() == FDMXFixtureFunction::GetPhysicalToPropertyName())
38     Переходит к следующей итерации — continue;
41   Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-866405"></a>

## UE::DMX::FDMXFixtureFunctionCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureFunctionCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::DMX::FDMXFixtureFunctionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866403)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-866406"></a>

## UE::DMX::FDMXFixtureFunctionCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureFunctionCustomization.h, строка 20 · function

```
void UE::DMX::FDMXFixtureFunctionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-866407"></a>

## UE::DMX::FDMXFixtureFunctionCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureFunctionCustomization.h, строка 21 · prototype

```
void UE::DMX::FDMXFixtureFunctionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866404)

<a id="sym-866408"></a>

## FDMXFixtureSignalFormatCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXFixtureSignalFormatCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FDMXFixtureSignalFormatCustomization>()
```

<a id="sym-866409"></a>

## FDMXFixtureSignalFormatCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.cpp, строка 21 · function

```
void FDMXFixtureSignalFormatCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–50

```
23 Записывает в PropertyHandle значение StructPropertyHandle
25 Объявляет — TArray<EDMXFixtureSignalFormat> SignalFormats = GetSignalFormats();
26 Объявляет — const bool bDisplay32BitOption = SignalFormats.Contains(EDMXFixtureSignalFormat::E32Bit);
27 Объявляет — const EDMXFixtureSignalFormat InitialSelection = SignalFormats.Num() == 1 ? SignalFormats[0] : EDMXFixtureSignalFormat::E8Bit;
29 Операция — HeaderRow .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("SignalFormatLabel", "Data Type")) ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(SignalFormatSelector, SDMXSignalFormatSelector) .HasMultipleValues_Lambda([this]() { return GetSignalFormats().Num() > 1; }) .InitialSelection(InitialSelection) .OnSignalFormatSelected(this, &FDMXFixtureSignalFormatCustomization::SetSignalFormats) ]
```

<a id="sym-866410"></a>

## FDMXFixtureSignalFormatCustomization::CustomizeHeader::__anonb381739e0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.cpp, строка 44 · function

```
FDMXFixtureSignalFormatCustomization::CustomizeHeader::__anonb381739e0102()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Возвращает GetSignalFormats().Num() > 1
```

<a id="sym-866411"></a>

## FDMXFixtureSignalFormatCustomization::GetSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.cpp, строка 52 · function

```
TArray<EDMXFixtureSignalFormat> FDMXFixtureSignalFormatCustomization::GetSignalFormats() const
```

AST · строки 52–73

```
54 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
56   Объявляет — TArray<void*> RawDatas;
57   Вызывает PropertyHandle->AccessRawData(RawDatas)
59   Объявляет — TArray<EDMXFixtureSignalFormat> SignalFormats;
60   Перебор — for (void* RawData : RawDatas)
62     Объявляет — const EDMXFixtureSignalFormat* SignalFormatPtr = reinterpret_cast<EDMXFixtureSignalFormat*>(RawData);
63     Если (SignalFormatPtr)
65       Вызывает SignalFormats.AddUnique(*SignalFormatPtr)
69   Возвращает SignalFormats
72 Возвращает {}
```

<a id="sym-866412"></a>

## FDMXFixtureSignalFormatCustomization::SetSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.cpp, строка 75 · function

```
void FDMXFixtureSignalFormatCustomization::SetSignalFormats(EDMXFixtureSignalFormat NewSignalFormat) const
```

AST · строки 75–93

```
77 Вызывает PropertyHandle->NotifyPreChange()
79 Объявляет — TArray<void*> RawDatas;
80 Вызывает PropertyHandle->AccessRawData(RawDatas)
82 Перебор — for (void* RawData : RawDatas)
84   Объявляет — EDMXFixtureSignalFormat* SignalFormatPtr = reinterpret_cast<EDMXFixtureSignalFormat*>(RawData);
85   Если (SignalFormatPtr)
87     Объявляет — EDMXFixtureSignalFormat& SignalFormatRef = *SignalFormatPtr;
88     Записывает в SignalFormatRef значение NewSignalFormat
92 Вызывает PropertyHandle->NotifyPostChange(EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-866413"></a>

## FDMXFixtureSignalFormatCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXFixtureSignalFormatCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866408)

Комментарий исходника

```
Creates an instance of the property type customization
```

<a id="sym-866414"></a>

## FDMXFixtureSignalFormatCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.h, строка 23 · prototype

```
void FDMXFixtureSignalFormatCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866409)

Комментарий исходника

```
~Begin IPropertyTypeCustomization Interface
```

<a id="sym-866415"></a>

## FDMXFixtureSignalFormatCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.h, строка 24 · function

```
void FDMXFixtureSignalFormatCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-866416"></a>

## FDMXFixtureSignalFormatCustomization::GetSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.h, строка 29 · prototype

```
TArray<EDMXFixtureSignalFormat> FDMXFixtureSignalFormatCustomization::GetSignalFormats() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866411)

Комментарий исходника

```
Returns the Signal Formats currently being edited
```

<a id="sym-866417"></a>

## FDMXFixtureSignalFormatCustomization::SetSignalFormats

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXFixtureSignalFormatCustomization.h, строка 32 · prototype

```
void FDMXFixtureSignalFormatCustomization::SetSignalFormats(EDMXFixtureSignalFormat NewSignalFormat) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866412)

Комментарий исходника

```
Sets the Signal Format
```

<a id="sym-866418"></a>

## FDMXLibraryDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FDMXLibraryDetails::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FDMXLibraryDetails>()
```

<a id="sym-866419"></a>

## FDMXLibraryDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.cpp, строка 24 · function

```
void FDMXLibraryDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–74

```
26 Вызывает DetailBuilder.HideCategory("DMX")
28 Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory("DMX Ports");
31 Операция — DetailCategoryBuilder.AddCustomRow(LOCTEXT("OpenSettingsFilterString", "Settings")) .WholeRowContent() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(LOCTEXT("OpenSettingsTooltip", "Opens the DMX Project Settings")) .ContentPadding(FMargin(4.0f, 1.0f)) .OnClicked_Lambda([]() { FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "DMX"); return FReply::Handled(); }) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 12.f, 0.f)) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("Icons.DMXLibrarySettings")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(STextBlock) .Text(LOCTEXT("OpenSettingsLabel", "Open DMX Project Settings")) ] ] ]
68 Объявляет — const TSharedPtr<IPropertyHandle> PortReferencesHandle = DetailBuilder.GetProperty(UDMXLibrary::GetPortReferencesPropertyName());
69 Вызывает DetailCategoryBuilder .AddProperty(PortReferencesHandle.ToSharedRef()) .ShouldAutoExpand(true)
73 Вызывает PortReferencesHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXLibraryDetails::OnPortReferencesChanged))
```

<a id="sym-866420"></a>

## FDMXLibraryDetails::CustomizeDetails::__anon4c0a82120102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.cpp, строка 42 · function

```
FDMXLibraryDetails::CustomizeDetails::__anon4c0a82120102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "DMX")
43 Возвращает FReply::Handled()
```

<a id="sym-866421"></a>

## FDMXLibraryDetails::OnPortReferencesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.cpp, строка 76 · function

```
void FDMXLibraryDetails::OnPortReferencesChanged()
```

Передаёт управление UDMXSubsystem::ClearDMXBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает UDMXSubsystem::ClearDMXBuffers()
```

<a id="sym-866422"></a>

## FDMXLibraryDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FDMXLibraryDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866418)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-866423"></a>

## FDMXLibraryDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.h, строка 22 · prototype

```
void FDMXLibraryDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866419)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-866424"></a>

## FDMXLibraryDetails::OnPortReferencesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryDetails.h, строка 27 · prototype

```
void FDMXLibraryDetails::OnPortReferencesChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866421)

Комментарий исходника

```
Called when port references changed
```

<a id="sym-866425"></a>

## FDMXLibraryFromMVRImportOptionsDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FDMXLibraryFromMVRImportOptionsDetails::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FDMXLibraryFromMVRImportOptionsDetails>()
```

<a id="sym-866426"></a>

## FDMXLibraryFromMVRImportOptionsDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.cpp, строка 27 · function

```
void FDMXLibraryFromMVRImportOptionsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–86

```
29 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
30 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
31 Если (!ensureAlwaysMsgf(ObjectsBeingCustomized.Num() == 1 || !ObjectsBeingCustomized[0].IsValid(), TEXT("Multi-Editing MVR Import Options is not supported, or invalid customized Object.")))
33   Завершает вызов без значения
36 Записывает в ImportOptions значение CastChecked<UDMXLibraryFromMVRImportOptions>(ObjectsBeingCustomized[0])
37 Если (!ensureAlwaysMsgf(FPaths::FileExists(ImportOptions->Filename), TEXT("Invalid MVR File '%s'."), *ImportOptions->Filename))
39   Завершает вызов без значения
42 Объявляет — IDetailCategoryBuilder& PortsCategoryBuilder = DetailBuilder.EditCategory("Ports");
43 Если (!HasAnyInputPorts())
45   Объявляет — const TSharedRef<IPropertyHandle> InputPortToUpdateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXLibraryFromMVRImportOptions, InputPortToUpdate));
46   Вызывает InputPortToUpdateHandle->MarkHiddenByCustomization()
49   Объявляет — const TSharedRef<IPropertyHandle> UpdateInputPortHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXLibraryFromMVRImportOptions, bUpdateInputPort));
50   Вызывает UpdateInputPortHandle->MarkHiddenByCustomization()
52   Операция — PortsCategoryBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("GenerateInputPortDisplayName", "Generate Input Port")) ] .ValueContent() [ UpdateInputPortHandle->CreatePropertyValueWidget() ]
65 Если (!HasAnyOutputPorts())
67   Объявляет — const TSharedRef<IPropertyHandle> OutputPortToUpdateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXLibraryFromMVRImportOptions, OutputPortToUpdate));
68   Вызывает OutputPortToUpdateHandle->MarkHiddenByCustomization()
71   Объявляет — const TSharedRef<IPropertyHandle> UpdateOutputPortHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDMXLibraryFromMVRImportOptions, bUpdateOutputPort));
72   Вызывает UpdateOutputPortHandle->MarkHiddenByCustomization()
74   Операция — PortsCategoryBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("GenerateOutputPortDisplayName", "Generate Output Port")) ] .ValueContent() [ UpdateOutputPortHandle->CreatePropertyValueWidget() ]
```

<a id="sym-866427"></a>

## FDMXLibraryFromMVRImportOptionsDetails::HasAnyInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.cpp, строка 88 · function

```
bool FDMXLibraryFromMVRImportOptionsDetails::HasAnyInputPorts() const
```

AST · строки 88–91

```
90 Возвращает !FDMXPortManager::Get().GetInputPorts().IsEmpty()
```

<a id="sym-866428"></a>

## FDMXLibraryFromMVRImportOptionsDetails::HasAnyOutputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.cpp, строка 93 · function

```
bool FDMXLibraryFromMVRImportOptionsDetails::HasAnyOutputPorts() const
```

AST · строки 93–96

```
95 Возвращает !FDMXPortManager::Get().GetOutputPorts().IsEmpty()
```

<a id="sym-866429"></a>

## FDMXLibraryFromMVRImportOptionsDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FDMXLibraryFromMVRImportOptionsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866425)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-866430"></a>

## FDMXLibraryFromMVRImportOptionsDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.h, строка 24 · prototype

```
void FDMXLibraryFromMVRImportOptionsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866426)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-866431"></a>

## FDMXLibraryFromMVRImportOptionsDetails::HasAnyInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.h, строка 29 · prototype

```
bool FDMXLibraryFromMVRImportOptionsDetails::HasAnyInputPorts() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866427)

Комментарий исходника

```
Returns true if the project has any input ports defined
```

<a id="sym-866432"></a>

## FDMXLibraryFromMVRImportOptionsDetails::HasAnyOutputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryFromMVRImportOptionsDetails.h, строка 32 · prototype

```
bool FDMXLibraryFromMVRImportOptionsDetails::HasAnyOutputPorts() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866428)

Комментарий исходника

```
Returns true if the project has any output ports defined
```

<a id="sym-866433"></a>

## __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 41 · function

```
__anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::SLATE_BEGIN_ARGS(SDMXLibraryPortReferenceCustomization<PortReferenceType>)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-866434"></a>

## __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 44 · function

```
__anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PortReferenceHandle)
```

Границы Ctags · строки 44–132

```
51 Вызывает check(InArgs._PortReferenceHandle.IsValid() && InArgs._PortReferenceHandle->IsValidHandle())
53 Записывает в PortReferenceHandle значение InArgs._PortReferenceHandle
55 Объявляет — const PortReferenceType PortReference = GetPortReferenceChecked();
57 Объявляет — const FDMXPortSharedRef& Port = FDMXPortManager::Get().FindPortByGuidChecked(PortReference.GetPortGuid());
58 Объявляет — bool bEnabledFlagSet = PortReference.IsEnabledFlagSet();
60 Операция — ChildSlot [ SNew(SVerticalBox) // Port name and Port infos + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .MinDesiredWidth(180.f) [ SNew(STextBlock) .ToolTipText(LOCTEXT("PortReferenceEnabledTextTooltip", "Enables or disables the port for the Library")) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .Text(FText::FromString(Port->GetPortName())) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(FMargin(16.f, 4.f, 4.f, 4.f)) .FillWidth(1.f) [ PortInfoWidget ] ] // Enabled checkbox + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) .AutoHeight() [ SNew(SHorizontalBox) // Enabled checkbox + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() .Padding(FMargin(16.f, 0.f, 4.f, 0.f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("PortReferenceEnabledLabel", "Enabled")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("PortReferenceEnabledCheckboxTooltip", "Enables or disables the port for the Library")) .IsChecked(bEnabledFlagSet) .OnCheckStateChanged(this, &SDMXLibraryPortReferenceCustomization<PortReferenceType>::OnPortReferenceChangedEnabledState) ] ] ]
```

<a id="sym-866435"></a>

## __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::OnPortReferenceChangedEnabledState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 137 · function

```
void __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::OnPortReferenceChangedEnabledState(ECheckBoxState CheckBoxState)
```

AST · строки 137–152

```
139 Вызывает check(PortReferenceHandle.IsValid())
141 Объявляет — TSharedPtr<IPropertyHandle> PortReferenceEnabledFlagHandle = PortReferenceHandle->GetChildHandle(PortReferenceType::GetEnabledFlagPropertyName());
142 Вызывает check(PortReferenceEnabledFlagHandle.IsValid())
144 Если (CheckBoxState == ECheckBoxState::Checked)
146   Вызывает PortReferenceEnabledFlagHandle->SetValue(true)
148 Иначе
150   Вызывает PortReferenceEnabledFlagHandle->SetValue(false)
```

<a id="sym-866436"></a>

## __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::GetPortReferenceChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 155 · function

```
const PortReferenceType & __anon698b2c0c0111::SDMXLibraryPortReferenceCustomization::GetPortReferenceChecked()
```

Границы Ctags · строки 155–166

```
157 Вызывает check(PortReferenceHandle.IsValid())
159 Объявляет — TArray<void*> RawData;
160 Вызывает PortReferenceHandle->AccessRawData(RawData)
163 Вызывает check(RawData.Num() == 1)
165 Возвращает *static_cast<PortReferenceType*>(RawData[0])
```

<a id="sym-866437"></a>

## FDMXLibraryPortReferencesCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 173 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXLibraryPortReferencesCustomization::MakeInstance()
```

AST · строки 173–176

```
175 Возвращает MakeShared<FDMXLibraryPortReferencesCustomization>()
```

<a id="sym-866438"></a>

## FDMXLibraryPortReferencesCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 178 · function

```
void FDMXLibraryPortReferencesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 178–190

```
180 Объявляет — const bool bDisplayResetToDefault = false;
181 Объявляет — const FText DisplayNameOverride = LOCTEXT("HeaderDisplayName", "Ports");
182 Объявляет — const FText DisplayToolTipOverride = LOCTEXT("HeaderToolTip", "The ports to be used with this Library.");
184 Операция — HeaderRow .ShouldAutoExpand(true) .NameContent() [ SNullWidget::NullWidget ]
```

<a id="sym-866439"></a>

## FDMXLibraryPortReferencesCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 192 · function

```
void FDMXLibraryPortReferencesCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 192–272

```
194 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
195 Записывает в LibraryPortReferencesHandle значение StructPropertyHandle
198 Вызывает ChildBuilder.GetParentCategory().InitiallyCollapsed(false)
201 Вызывает LibraryPortReferencesHandle->MarkResetToDefaultCustomized()
205 Операция — ChildBuilder .AddCustomRow(LOCTEXT("InputPortReferenceTitleRowSearchString", "InputPorts")) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("InputPortsLabel", "Input Ports")) ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(InputPortReferenceContentBorder, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ]
223 Операция — ChildBuilder .AddCustomRow(LOCTEXT("SeparatorSearchString", "Separator")) .WholeRowContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ]
235 Операция — ChildBuilder .AddCustomRow(LOCTEXT("OutputPortReferenceTitleRowSearchString", "OutputPorts")) .NameContent() .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("OutputPortsLabel", "Output Ports")) ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(OutputPortReferenceContentBorder, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ]
253 Объявляет — const TSharedPtr<IPropertyHandle> InputPortReferencesHandle = LibraryPortReferencesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXLibraryPortReferences, InputPortReferences));
254 Объявляет — const TSharedPtr<IPropertyHandleArray> InputPortReferencesHandleArray = InputPortReferencesHandle->AsArray();
255 Вызывает check(InputPortReferencesHandleArray.IsValid())
257 Объявляет — FSimpleDelegate OnInputPortArrayChangedDelegate = FSimpleDelegate::CreateSP(this, &FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets);
258 Вызывает InputPortReferencesHandleArray->SetOnNumElementsChanged(OnInputPortArrayChangedDelegate)
260 Объявляет — const TSharedPtr<IPropertyHandle> OutputPortReferencesHandle = LibraryPortReferencesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXLibraryPortReferences, OutputPortReferences));
261 Объявляет — const TSharedPtr<IPropertyHandleArray> OutputPortReferencesHandleArray = OutputPortReferencesHandle->AsArray();
262 Вызывает check(OutputPortReferencesHandleArray.IsValid())
264 Объявляет — FSimpleDelegate OnOutputPortArrayChangedDelegate = FSimpleDelegate::CreateSP(this, &FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets);
265 Вызывает OutputPortReferencesHandleArray->SetOnNumElementsChanged(OnOutputPortArrayChangedDelegate)
268 Вызывает RefreshPortReferenceWidgets()
271 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &FDMXLibraryPortReferencesCustomization::OnPortsChanged)
```

<a id="sym-866440"></a>

## FDMXLibraryPortReferencesCustomization::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 274 · function

```
void FDMXLibraryPortReferencesCustomization::OnPortsChanged()
```

AST · строки 274–280

```
276 Если (PropertyUtilities.IsValid())
278   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-866441"></a>

## FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 282 · function

```
void FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets()
```

AST · строки 282–356

```
284 Вызывает check(InputPortReferenceContentBorder.IsValid())
285 Вызывает check(OutputPortReferenceContentBorder.IsValid())
288 Объявляет — const TSharedRef<SVerticalBox> InputPortReferencesWidget = SNew(SVerticalBox);
290 Объявляет — const TSharedPtr<IPropertyHandle> InputPortReferencesHandle = LibraryPortReferencesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXLibraryPortReferences, InputPortReferences));
291 Объявляет — const TSharedPtr<IPropertyHandleArray> InputPortReferencesHandleArray = InputPortReferencesHandle->AsArray();
292 Вызывает check(InputPortReferencesHandleArray.IsValid())
294 Объявляет — uint32 NumInputPortRefElements = 0;
295 Вызывает InputPortReferencesHandleArray->GetNumElements(NumInputPortRefElements)
296 Цикл — for (uint32 IndexElement = 0; IndexElement < NumInputPortRefElements; IndexElement++)
298   Объявляет — TSharedRef<IPropertyHandle> InputPortReferenceHandle = InputPortReferencesHandleArray->GetElement(IndexElement);
299   Объявляет — FDMXInputPortSharedPtr InputPort = GetInputPort(InputPortReferenceHandle);
302   Если (InputPort.IsValid())
304     Операция — InputPortReferencesWidget->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SDMXLibraryPortReferenceCustomization<FDMXInputPortReference>, GeneratePortInfoWidget(InputPort)) .PortReferenceHandle(InputPortReferenceHandle) ] ]
320 Вызывает InputPortReferenceContentBorder->SetContent(InputPortReferencesWidget)
323 Объявляет — const TSharedRef<SVerticalBox> OutputPortReferencesWidget = SNew(SVerticalBox);
325 Объявляет — const TSharedPtr<IPropertyHandle> OutputPortReferencesHandle = LibraryPortReferencesHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXLibraryPortReferences, OutputPortReferences));
326 Объявляет — const TSharedPtr<IPropertyHandleArray> OutputPortReferencesHandleArray = OutputPortReferencesHandle->AsArray();
327 Вызывает check(OutputPortReferencesHandleArray.IsValid())
329 Объявляет — uint32 NumOutputPortRefElements = 0;
330 Вызывает OutputPortReferencesHandleArray->GetNumElements(NumOutputPortRefElements)
331 Цикл — for (uint32 IndexElement = 0; IndexElement < NumOutputPortRefElements; IndexElement++)
333   Объявляет — TSharedRef<IPropertyHandle> OutputPortReferenceHandle = OutputPortReferencesHandleArray->GetElement(IndexElement);
334   Объявляет — FDMXOutputPortSharedPtr OutputPort = GetOutputPort(OutputPortReferenceHandle);
337   Если (OutputPort.IsValid())
339     Операция — OutputPortReferencesWidget->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SDMXLibraryPortReferenceCustomization<FDMXOutputPortReference>, GeneratePortInfoWidget(OutputPort)) .PortReferenceHandle(OutputPortReferenceHandle) ] ]
355 Вызывает OutputPortReferenceContentBorder->SetContent(OutputPortReferencesWidget)
```

<a id="sym-866442"></a>

## FDMXLibraryPortReferencesCustomization::GeneratePortInfoWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 358 · function

```
TSharedRef<SWidget> FDMXLibraryPortReferencesCustomization::GeneratePortInfoWidget(const FDMXPortSharedPtr & Port) const
```

AST · строки 358–469

```
360 Если (Port.IsValid())
362   Объявляет — IDMXProtocolPtr Protocol = Port->GetProtocol();
363   Если (Protocol.IsValid())
365     Объявляет — static const FSlateFontInfo PropertyWindowNormalFont = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
366     Объявляет — static const FLinearColor FontColor = FLinearColor(0.6f, 0.6f, 0.6f);
368     Объявляет — const int32 LocalUniverseStart = Port->GetLocalUniverseStart();
369     Объявляет — const int32 LocalUniverseEnd = Port->GetLocalUniverseEnd();
370     Объявляет — const int32 ExternUniverseStart = Port->GetExternUniverseStart();
371     Объявляет — const int32 ExternUniverseEnd = Port->GetExternUniverseEnd();
373     Объявляет — const FText PortName = FText::FromString(Port->GetPortName() + TEXT(":"));
374     Объявляет — const FText ProtocolName = FText::FromName(Protocol->GetProtocolName());
375     Объявляет — const FText LocalUniverseStartText = FText::FromString(FString::FromInt(LocalUniverseStart));
376     Объявляет — const FText LocalUniverseEndText = FText::FromString(FString::FromInt(LocalUniverseEnd));
377     Объявляет — const FText ExternUniverseStartText = FText::FromString(FString::FromInt(ExternUniverseStart));
378     Объявляет — const FText ExternUniverseEndText = FText::FromString(FString::FromInt(ExternUniverseEnd));
380     Возвращает SNew(SWrapBox) .InnerSlotPadding(FVector2D(4.f, 4.f)) .UseAllottedSize(true) // Protocol Name + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(ProtocolName) ] // Local Universe Label + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LOCTEXT("LocalUniverseStartLabel", "Local Universe:")) ] // Local Universe Start + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LocalUniverseStartText) ] // Local Universe 'to' Label + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LOCTEXT("LocalUniverseToLabel", "-")) ] // Local Universe End + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LocalUniverseEndText) ] // Extern Universe Label + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LOCTEXT("ExternUniverseStartLabel", "mapped to extern Universe:")) ] // Extern Universe Start + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(ExternUniverseStartText) ] // Extern Universe 'to' Label + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(LOCTEXT("ExternUniverseToLabel", "-")) ] // Extern Universe End + SWrapBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FontColor) .Font(PropertyWindowNormalFont) .Text(ExternUniverseEndText) ]
468 Возвращает SNullWidget::NullWidget
```

<a id="sym-866443"></a>

## FDMXLibraryPortReferencesCustomization::GetInputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 471 · function

```
FDMXInputPortSharedPtr FDMXLibraryPortReferencesCustomization::GetInputPort(const TSharedPtr<IPropertyHandle> & InputPortReferenceHandle)
```

AST · строки 471–495

```
473 Вызывает check(InputPortReferenceHandle.IsValid())
474 Объявляет — const TSharedPtr<IPropertyHandle> PortGuidHandle = InputPortReferenceHandle->GetChildHandle(FDMXInputPortReference::GetPortGuidPropertyName());
476 Вызывает check(PortGuidHandle.IsValid())
478 Объявляет — TArray<void*> RawData;
479 Вызывает PortGuidHandle->AccessRawData(RawData)
481 Если (ensureMsgf(RawData.Num() == 1, TEXT("FDMXLibraryPortReference struct is only ment to be used in DMX library and does not support multi editing.")))
483   Объявляет — const FGuid* PortGuidPtr = reinterpret_cast<FGuid*>(RawData[0]);
484   Если (PortGuidPtr && PortGuidPtr->IsValid())
486     Объявляет — const FDMXInputPortSharedPtr InputPort = FDMXPortManager::Get().FindInputPortByGuid(*PortGuidPtr);
487     Если (InputPort.IsValid())
489       Возвращает InputPort
494 Возвращает nullptr
```

<a id="sym-866444"></a>

## FDMXLibraryPortReferencesCustomization::GetOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.cpp, строка 497 · function

```
FDMXOutputPortSharedPtr FDMXLibraryPortReferencesCustomization::GetOutputPort(const TSharedPtr<IPropertyHandle> & OutputPortReferenceHandle)
```

AST · строки 497–521

```
499 Вызывает check(OutputPortReferenceHandle.IsValid())
500 Объявляет — const TSharedPtr<IPropertyHandle> PortGuidHandle = OutputPortReferenceHandle->GetChildHandle(FDMXOutputPortReference::GetPortGuidPropertyName());
502 Вызывает check(PortGuidHandle.IsValid())
504 Объявляет — TArray<void*> RawData;
505 Вызывает PortGuidHandle->AccessRawData(RawData)
507 Если (ensureMsgf(RawData.Num() == 1, TEXT("FDMXLibraryPortReference struct is only ment to be used in DMX library and does not support multi editing.")))
509   Объявляет — const FGuid* PortGuidPtr = reinterpret_cast<FGuid*>(RawData[0]);
510   Если (PortGuidPtr && PortGuidPtr->IsValid())
512     Объявляет — const FDMXOutputPortSharedPtr OutputPort = FDMXPortManager::Get().FindOutputPortByGuid(*PortGuidPtr);
513     Если (OutputPort.IsValid())
515       Возвращает OutputPort
520 Возвращает nullptr
```

<a id="sym-866445"></a>

## FDMXLibraryPortReferencesCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXLibraryPortReferencesCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866437)

Комментарий исходника

```
Creates an instance of the property type customization
```

<a id="sym-866446"></a>

## FDMXLibraryPortReferencesCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 25 · prototype

```
void FDMXLibraryPortReferencesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866438)

Комментарий исходника

```
~Begin IPropertyTypeCustomization Interface
```

<a id="sym-866447"></a>

## FDMXLibraryPortReferencesCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 26 · prototype

```
void FDMXLibraryPortReferencesCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866439)

<a id="sym-866448"></a>

## FDMXLibraryPortReferencesCustomization::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 31 · prototype

```
void FDMXLibraryPortReferencesCustomization::OnPortsChanged()
```

[Разбор связанной реализации](symbols-0867.md#sym-866440)

Комментарий исходника

```
Called when ports changed
```

<a id="sym-866449"></a>

## FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 34 · prototype

```
void FDMXLibraryPortReferencesCustomization::RefreshPortReferenceWidgets()
```

[Разбор связанной реализации](symbols-0867.md#sym-866441)

Комментарий исходника

```
Generates an port row given the PortReferenceHandles
```

<a id="sym-866450"></a>

## FDMXLibraryPortReferencesCustomization::GeneratePortInfoWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 37 · prototype

```
TSharedRef<SWidget> FDMXLibraryPortReferencesCustomization::GeneratePortInfoWidget(const FDMXPortSharedPtr & Port) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866442)

Комментарий исходника

```
Generates infos about the port
```

<a id="sym-866451"></a>

## FDMXLibraryPortReferencesCustomization::GetInputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 40 · prototype

```
FDMXInputPortSharedPtr FDMXLibraryPortReferencesCustomization::GetInputPort(const TSharedPtr<IPropertyHandle> & InputPortReferenceHandle)
```

[Разбор связанной реализации](symbols-0867.md#sym-866443)

Комментарий исходника

```
Returns the input port from the port refernce handle
```

<a id="sym-866452"></a>

## FDMXLibraryPortReferencesCustomization::GetOutputPort

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXLibraryPortReferencesCustomization.h, строка 43 · prototype

```
FDMXOutputPortSharedPtr FDMXLibraryPortReferencesCustomization::GetOutputPort(const TSharedPtr<IPropertyHandle> & OutputPortReferenceHandle)
```

[Разбор связанной реализации](symbols-0867.md#sym-866444)

Комментарий исходника

```
Returns the output port from the port refernce handle
```

<a id="sym-866453"></a>

## FDMXMVRSceneActorDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 24 · function

```
TSharedRef<IDetailCustomization> FDMXMVRSceneActorDetails::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShared<FDMXMVRSceneActorDetails>()
```

<a id="sym-866454"></a>

## FDMXMVRSceneActorDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 29 · function

```
void FDMXMVRSceneActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–53

```
31 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
33 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
34 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
35 Перебор — for (TWeakObjectPtr<UObject> Object : ObjectsBeingCustomized)
37   Если (ADMXMVRSceneActor* MVRSceneActor = Cast<ADMXMVRSceneActor>(Object))
39     Вызывает OuterSceneActors.Add(MVRSceneActor)
43 Вызывает CreateDMXLibrarySection(DetailBuilder)
44 Вызывает CreateFixtureTypeToActorClassSection(DetailBuilder)
47 Вызывает FEditorDelegates::MapChange.AddSP(this, &FDMXMVRSceneActorDetails::OnMapChange)
49 Если (GEngine)
51   Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &FDMXMVRSceneActorDetails::OnActorDeleted)
```

<a id="sym-866455"></a>

## FDMXMVRSceneActorDetails::CreateDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 55 · function

```
void FDMXMVRSceneActorDetails::CreateDMXLibrarySection(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–130

```
57 Объявляет — IDetailCategoryBuilder& MVRCategory = DetailBuilder.EditCategory("MVR");
60 Вызывает MVRCategory.AddProperty(DetailBuilder.GetProperty(ADMXMVRSceneActor::GetDMXLibraryPropertyNameChecked()))
63 Операция — MVRCategory.AddCustomRow(LOCTEXT("WriteTransformsFilterText", "Write Transforms to DMX Library")) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(8.f, 1.f, 0.f, 1.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SButton) .Text(LOCTEXT("WriteTransformsToDMXLibraryCaption", "Write Transforms to DMX Library")) .ToolTipText(LOCTEXT("WriteTransformsToDMXLibraryTooltip", "Sets the transform of the Fixture Actors as Default Transforms for the Fixture Patches.\n\nThe transforms will be used when the DMX Library is spawned in another level.\nThe transforms will be used when the DMX Library is exported as MVR.")) .OnClicked(this, &FDMXMVRSceneActorDetails::OnWriteTransformsToDMXLibraryClicked) ] ]
79 Операция — MVRCategory.AddCustomRow(LOCTEXT("RefreshSceneFilterText", "Refresh from DMX Library")) .WholeRowContent() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(8.f, 1.f, 0.f, 1.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SButton) .Text(LOCTEXT("RefreshActorsFromDMXLibraryCaption", "Refresh Actors from DMX Library")) .ToolTipText(LOCTEXT("RefreshActorsFromDMXLibraryTooltip", "Updates the MVR Scene to reflect the DMX Library, possibly respwaning deleted actors and reseting to default transforms according to options.")) .OnClicked(this, &FDMXMVRSceneActorDetails::OnRefreshActorsFromDMXLibraryClicked) ] ]
96 Объявляет — const TSharedRef<IPropertyHandle> RespawnDeletedActorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, bRespawnDeletedActorsOnRefresh));
97 Вызывает RespawnDeletedActorHandle->MarkHiddenByCustomization()
98 Операция — MVRCategory.AddCustomRow(LOCTEXT("RespawnDeletedActorsFilterText", "Respawn Deleted Actors")) .NameContent() [ SNew(SBorder) .Padding(8.f, 0.f, 0.f, 0.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ RespawnDeletedActorHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ RespawnDeletedActorHandle->CreatePropertyValueWidget() ]
114 Объявляет — const TSharedRef<IPropertyHandle> UpdateTransformHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ADMXMVRSceneActor, bUpdateTransformsOnRefresh));
115 Вызывает UpdateTransformHandle->MarkHiddenByCustomization()
116 Операция — MVRCategory.AddCustomRow(LOCTEXT("ResetTransformsFilterText", "Reset Transforms")) .NameContent() [ SNew(SBorder) .Padding(8.f, 0.f, 0.f, 0.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ UpdateTransformHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ UpdateTransformHandle->CreatePropertyValueWidget() ]
```

<a id="sym-866456"></a>

## FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 132 · function

```
void FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 132–201

```
134 Объявляет — IDetailCategoryBuilder& ActorTypeForFixtureTypeCategory = DetailBuilder.EditCategory("Fixture Type to Spawned Actor");
135 Вызывает ActorTypeForFixtureTypeCategory.InitiallyCollapsed(false)
137 Объявляет — const TSharedRef<IPropertyHandle> FixtureTypeToActorClassesHandle = DetailBuilder.GetProperty(ADMXMVRSceneActor::GetFixtureTypeToActorClassesPropertyNameChecked());
138 Вызывает FixtureTypeToActorClassesHandle->MarkHiddenByCustomization()
140 Объявляет — const TSharedPtr<IPropertyHandleArray> FixtureTypeToActorClassesHandleArray = FixtureTypeToActorClassesHandle->AsArray();
141 Вызывает FixtureTypeToActorClassesHandleArray->SetOnNumElementsChanged(FSimpleDelegate::CreateSP(this, &FDMXMVRSceneActorDetails::RequestRefresh))
143 Объявляет — uint32 NumFixtureTypeToActorClassElements;
144 Если (!ensure(FixtureTypeToActorClassesHandleArray->GetNumElements(NumFixtureTypeToActorClassElements) == FPropertyAccess::Success))
146   Завершает вызов без значения
149 Цикл — for (uint32 FixtureTypeToActorClassElementIndex = 0; FixtureTypeToActorClassElementIndex < NumFixtureTypeToActorClassElements; FixtureTypeToActorClassElementIndex++)
151   Объявляет — const TSharedPtr<IPropertyHandle> FixtureTypeToActorClassHandle = FixtureTypeToActorClassesHandleArray->GetElement(FixtureTypeToActorClassElementIndex);
152   Объявляет — const TSharedPtr<IPropertyHandle> FixtureTypeHandle = FixtureTypeToActorClassHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXMVRSceneFixtureTypeToActorClassPair, FixtureType));
153   Объявляет — TSharedPtr<IPropertyHandle> ActorClassHandle = FixtureTypeToActorClassHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXMVRSceneFixtureTypeToActorClassPair, ActorClass));
154   Вызывает ActorClassHandle->SetOnChildPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FDMXMVRSceneActorDetails::OnPreEditChangeActorClassInFixtureTypeToActorClasses))
155   Вызывает ActorClassHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXMVRSceneActorDetails::OnPostEditChangeActorClassInFixtureTypeToActorClasses))
157   Объявляет — UObject* FixtureTypeObject = nullptr;
158   Если (!FixtureTypeHandle->GetValue(FixtureTypeObject))
160     Завершает вызов без значения
163   Объявляет — UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(FixtureTypeObject);
164   Если (!FixtureType)
166     Переходит к следующей итерации — continue;
169   Операция — ActorTypeForFixtureTypeCategory.AddCustomRow(LOCTEXT("FixtureTypeToActorClassFilter", "Fixture Type to Spawned Actor")) .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Lambda([WeakFixtureType = TWeakObjectPtr<UDMXEntityFixtureType>(FixtureType)]() { if (WeakFixtureType.IsValid()) { return FText::FromString(WeakFixtureType.Get()->Name); } return LOCTEXT("InvalidFixtureTypeName", "Invalid Fixture Type"); }) ] .ValueContent() [ SNew(SWrapBox) + SWrapBox::Slot() [ ActorClassHandle->CreatePropertyValueWidget() ] + SWrapBox::Slot() [ SNew(SButton) .OnClicked(this, &FDMXMVRSceneActorDetails::OnFixtureTypeToActorClassGroupSelected, FixtureTypeObject) .Text(LOCTEXT("SelectFixtureTypeGroupButtonCaption", "Select")) ] ]
```

<a id="sym-866457"></a>

## FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection::__anon786238790102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 175 · function

```
FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection::__anon786238790102()
```

Лямбда AST · строки 175–182

```
174 Захват лямбды — [WeakFixtureType = TWeakObjectPtr<UDMXEntityFixtureType>(FixtureType)]
176 Если (WeakFixtureType.IsValid())
178   Возвращает FText::FromString(WeakFixtureType.Get()->Name)
181 Возвращает LOCTEXT("InvalidFixtureTypeName", "Invalid Fixture Type")
```

<a id="sym-866458"></a>

## FDMXMVRSceneActorDetails::OnRefreshActorsFromDMXLibraryClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 203 · function

```
FReply FDMXMVRSceneActorDetails::OnRefreshActorsFromDMXLibraryClicked()
```

AST · строки 203–236

```
205 Объявляет — const FScopedTransaction RefreshActorsFromDMXLibraryTransaction(LOCTEXT("RefreshActorsFromDMXLibraryTransaction", "Update MVR Scene form DMX Library"));
207 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyUtilities->GetSelectedObjects();
209 Объявляет — AActor* FirstActor = SelectedObjects.IsEmpty() ? nullptr : Cast<AActor>(SelectedObjects[0]);
210 Объявляет — UWorld* World = FirstActor ? FirstActor->GetWorld() : nullptr;
211 Если (World)
213   Вызывает World->PreEditChange(nullptr)
216 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
218   Если (ADMXMVRSceneActor* MVRSceneActor = Cast<ADMXMVRSceneActor>(SelectedObject.Get()))
220     Вызывает MVRSceneActor->PreEditChange(ADMXMVRSceneActor::StaticClass()->FindPropertyByName(ADMXMVRSceneActor::GetRelatedAcctorsPropertyNameChecked()))
222     Вызывает MVRSceneActor->RefreshFromDMXLibrary()
224     Вызывает MVRSceneActor->PostEditChange()
228 Если (World)
230   Вызывает World->PostEditChange()
233 Вызывает RequestRefresh()
235 Возвращает FReply::Handled()
```

<a id="sym-866459"></a>

## FDMXMVRSceneActorDetails::OnWriteTransformsToDMXLibraryClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 238 · function

```
FReply FDMXMVRSceneActorDetails::OnWriteTransformsToDMXLibraryClicked()
```

AST · строки 238–275

```
240 Объявляет — const FScopedTransaction WriteTransformsToDMXLibraryTransaction(LOCTEXT("WriteTransformsToDMXLibraryTransaction", "Write MVR Scene Transforms to DMX Library"));
242 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyUtilities->GetSelectedObjects();
243 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
245   Объявляет — ADMXMVRSceneActor* MVRSceneActor = Cast<ADMXMVRSceneActor>(SelectedObject.Get());
246   Объявляет — UDMXLibrary* DMXLibrary = MVRSceneActor ? MVRSceneActor->GetDMXLibrary() : nullptr;
248   Если (!MVRSceneActor || !DMXLibrary)
250     Переходит к следующей итерации — continue;
253   Объявляет — const TArray<TSoftObjectPtr<AActor>> SoftRelatedActors = MVRSceneActor->GetRelatedActors();
254   Перебор — for (const TSoftObjectPtr<AActor>& SoftRelatedActor : SoftRelatedActors)
256     Если (!SoftRelatedActor.IsValid())
258       Переходит к следующей итерации — continue;
260     Объявляет — AActor* RelatedActor = SoftRelatedActor.Get();
261     Объявляет — UDMXEntityFixturePatch* FixturePatch = GetFixturePatchFromActor(RelatedActor);
263     Если (FixturePatch)
265       Вызывает FixturePatch->PreEditChange(nullptr)
266       Вызывает FixturePatch->SetDefaultTransform(RelatedActor->GetTransform())
267       Вызывает FixturePatch->PostEditChange()
272 Вызывает RequestRefresh()
274 Возвращает FReply::Handled()
```

<a id="sym-866460"></a>

## FDMXMVRSceneActorDetails::GetFixturePatchFromActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 277 · function

```
UDMXEntityFixturePatch * FDMXMVRSceneActorDetails::GetFixturePatchFromActor(AActor * Actor) const
```

AST · строки 277–290

```
279 Объявляет — TArray<UDMXComponent*> DMXComponents;
280 Вызывает Actor->GetComponents<UDMXComponent>(DMXComponents)
281 Если (!ensureAlwaysMsgf(!DMXComponents.IsEmpty(), TEXT("Cannot find DMX component for Actor '%s'. Cannot get Fixture Patch from Actor."), *Actor->GetName()))
283   Возвращает nullptr
285 Вызывает ensureAlwaysMsgf(DMXComponents.Num() == 1, TEXT("Actor '%s' has more than one DMX component. A single DMX component is required to clearly identify the fixture. Cannot get Fixture Patch from Actor."), *Actor->GetName())
287 Объявляет — UDMXEntityFixturePatch* FixturePatch = DMXComponents[0]->GetFixturePatch();
289 Возвращает FixturePatch
```

<a id="sym-866461"></a>

## FDMXMVRSceneActorDetails::OnFixtureTypeToActorClassGroupSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 292 · function

```
FReply FDMXMVRSceneActorDetails::OnFixtureTypeToActorClassGroupSelected(UObject * FixtureTypeObject)
```

AST · строки 292–325

```
294 Объявляет — UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(FixtureTypeObject);
295 Если (!FixtureType)
297   Возвращает FReply::Unhandled()
300 Объявляет — const TArray<TWeakObjectPtr<UObject>> SelectedObjects = PropertyUtilities->GetSelectedObjects();
302 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
304   Если (ADMXMVRSceneActor* MVRSceneActor = Cast<ADMXMVRSceneActor>(SelectedObject.Get()))
306     Объявляет — const TArray<AActor*> ActorsForThisFixtureType = MVRSceneActor->GetActorsSpawnedForFixtureType(FixtureType);
307     Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
309     Если (EditorActorSubsystem)
311       Вызывает EditorActorSubsystem->SetSelectedLevelActors(ActorsForThisFixtureType)
317 Объявляет — const TWeakPtr<class ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
318 Объявляет — const TSharedPtr<class ISceneOutliner> SceneOutliner = LevelEditor.IsValid() ? LevelEditor.Pin()->GetMostRecentlyUsedSceneOutliner() : nullptr;
319 Если (SceneOutliner.IsValid())
321   Вызывает SceneOutliner->SetKeyboardFocus()
324 Возвращает FReply::Handled()
```

<a id="sym-866462"></a>

## FDMXMVRSceneActorDetails::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 327 · function

```
void FDMXMVRSceneActorDetails::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает RequestRefresh()
```

<a id="sym-866463"></a>

## FDMXMVRSceneActorDetails::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 332 · function

```
void FDMXMVRSceneActorDetails::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает RequestRefresh()
```

<a id="sym-866464"></a>

## FDMXMVRSceneActorDetails::OnMapChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 337 · function

```
void FDMXMVRSceneActorDetails::OnMapChange(uint32 MapChangeFlags)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает RequestRefresh()
```

<a id="sym-866465"></a>

## FDMXMVRSceneActorDetails::OnActorDeleted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 342 · function

```
void FDMXMVRSceneActorDetails::OnActorDeleted(AActor * DeletedActor)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает RequestRefresh()
```

<a id="sym-866466"></a>

## FDMXMVRSceneActorDetails::OnPreEditChangeActorClassInFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 347 · function

```
void FDMXMVRSceneActorDetails::OnPreEditChangeActorClassInFixtureTypeToActorClasses()
```

AST · строки 347–356

```
349 Перебор — for (TWeakObjectPtr<ADMXMVRSceneActor> WeakMVRSceneActor : OuterSceneActors)
351   Если (ADMXMVRSceneActor* MVRSceneActor = WeakMVRSceneActor.Get())
353     Вызывает MVRSceneActor->PreEditChange(FDMXMVRSceneFixtureTypeToActorClassPair::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXMVRSceneFixtureTypeToActorClassPair, ActorClass)))
```

<a id="sym-866467"></a>

## FDMXMVRSceneActorDetails::OnPostEditChangeActorClassInFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 358 · function

```
void FDMXMVRSceneActorDetails::OnPostEditChangeActorClassInFixtureTypeToActorClasses()
```

AST · строки 358–367

```
360 Перебор — for (TWeakObjectPtr<ADMXMVRSceneActor> WeakMVRSceneActor : OuterSceneActors)
362   Если (ADMXMVRSceneActor* MVRSceneActor = WeakMVRSceneActor.Get())
364     Вызывает MVRSceneActor->PostEditChange()
```

<a id="sym-866468"></a>

## FDMXMVRSceneActorDetails::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.cpp, строка 369 · function

```
void FDMXMVRSceneActorDetails::RequestRefresh()
```

Передаёт управление PropertyUtilities->RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-866469"></a>

## FDMXMVRSceneActorDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FDMXMVRSceneActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866453)

Комментарий исходника

```
Creates an instance of this details customization
```

<a id="sym-866470"></a>

## FDMXMVRSceneActorDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 25 · prototype

```
void FDMXMVRSceneActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866454)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-866471"></a>

## FDMXMVRSceneActorDetails::CreateDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 30 · prototype

```
void FDMXMVRSceneActorDetails::CreateDMXLibrarySection(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866455)

Комментарий исходника

```
Creates the DMX Library related section
```

<a id="sym-866472"></a>

## FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 33 · prototype

```
void FDMXMVRSceneActorDetails::CreateFixtureTypeToActorClassSection(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0867.md#sym-866456)

Комментарий исходника

```
Creates the section where the user can select an actor class for each Fixture Type in the MVR Scene
```

<a id="sym-866473"></a>

## FDMXMVRSceneActorDetails::GetFixturePatchFromActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 36 · prototype

```
UDMXEntityFixturePatch * FDMXMVRSceneActorDetails::GetFixturePatchFromActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866460)

Комментарий исходника

```
Returns the Fixture Patch from an Actor, or nullptr if the Actor has no Fixture Patch set
```

<a id="sym-866474"></a>

## FDMXMVRSceneActorDetails::OnRefreshActorsFromDMXLibraryClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 39 · prototype

```
FReply FDMXMVRSceneActorDetails::OnRefreshActorsFromDMXLibraryClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866458)

Комментарий исходника

```
Called when the Refresh Actors from DMX Library button was clicked
```

<a id="sym-866475"></a>

## FDMXMVRSceneActorDetails::OnWriteTransformsToDMXLibraryClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 42 · prototype

```
FReply FDMXMVRSceneActorDetails::OnWriteTransformsToDMXLibraryClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866459)

Комментарий исходника

```
Called when the Write Transforms To DMX Library button was clicked
```

<a id="sym-866476"></a>

## FDMXMVRSceneActorDetails::OnFixtureTypeToActorClassGroupSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 45 · prototype

```
FReply FDMXMVRSceneActorDetails::OnFixtureTypeToActorClassGroupSelected(UObject * FixtureTypeObject)
```

[Разбор связанной реализации](symbols-0867.md#sym-866461)

Комментарий исходника

```
Called when a Fixture Type to Actor Class Group was selected
```

<a id="sym-866477"></a>

## FDMXMVRSceneActorDetails::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 48 · prototype

```
void FDMXMVRSceneActorDetails::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0867.md#sym-866462)

Комментарий исходника

```
Called when a Fixture Patch changed
```

<a id="sym-866478"></a>

## FDMXMVRSceneActorDetails::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 51 · prototype

```
void FDMXMVRSceneActorDetails::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866463)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-866479"></a>

## FDMXMVRSceneActorDetails::OnMapChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 54 · prototype

```
void FDMXMVRSceneActorDetails::OnMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-0867.md#sym-866464)

Комментарий исходника

```
Called when a sub-level is loaded
```

<a id="sym-866480"></a>

## FDMXMVRSceneActorDetails::OnActorDeleted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 57 · prototype

```
void FDMXMVRSceneActorDetails::OnActorDeleted(AActor * DeletedActor)
```

[Разбор связанной реализации](symbols-0867.md#sym-866465)

Комментарий исходника

```
Called when an actor got deleted in editor
```

<a id="sym-866481"></a>

## FDMXMVRSceneActorDetails::OnPreEditChangeActorClassInFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 60 · prototype

```
void FDMXMVRSceneActorDetails::OnPreEditChangeActorClassInFixtureTypeToActorClasses()
```

[Разбор связанной реализации](symbols-0867.md#sym-866466)

Комментарий исходника

```
Called before an Actor Class changed in the FixtureTypeToActorClasses member of the Actor
```

<a id="sym-866482"></a>

## FDMXMVRSceneActorDetails::OnPostEditChangeActorClassInFixtureTypeToActorClasses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 63 · prototype

```
void FDMXMVRSceneActorDetails::OnPostEditChangeActorClassInFixtureTypeToActorClasses()
```

[Разбор связанной реализации](symbols-0867.md#sym-866467)

Комментарий исходника

```
Called after an Actor Class changed in the FixtureTypeToActorClasses member of the Actor
```

<a id="sym-866483"></a>

## FDMXMVRSceneActorDetails::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXMVRSceneActorDetails.h, строка 66 · prototype

```
void FDMXMVRSceneActorDetails::RequestRefresh()
```

[Разбор связанной реализации](symbols-0867.md#sym-866468)

Комментарий исходника

```
Requests this Details Customization to refresh
```

<a id="sym-866484"></a>

## FDMXPixelMappingDistributionCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXPixelMappingDistributionCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShared<FDMXPixelMappingDistributionCustomization>()
```

<a id="sym-866485"></a>

## FDMXPixelMappingDistributionCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.cpp, строка 20 · function

```
void FDMXPixelMappingDistributionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–60

```
22 Записывает в EnumPropertyHandle значение InStructPropertyHandle
24 Объявляет — TSharedRef<SUniformGridPanel> DistributionGridPanel = SNew(SUniformGridPanel) .SlotPadding(FMargin(1.f));
28 Цикл — for (int32 XIndex = 0; XIndex < DistributionGridNumXPanels; ++XIndex)
30   Цикл — for (int32 YIndex = 0; YIndex < DistributionGridNumYPanels; ++YIndex)
32     Объявляет — FString BrushPath = FString::Printf(TEXT("DMXEditor.PixelMapping.DistributionGrid.%d.%d"), XIndex, YIndex);
34     Объявляет — TSharedPtr<SButton> Button = SNew(SButton) .ButtonColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &FDMXPixelMappingDistributionCustomization::GetButtonColorAndOpacity, XIndex, YIndex))) .OnClicked(FOnClicked::CreateSP(this, &FDMXPixelMappingDistributionCustomization::OnGridButtonClicked, XIndex, YIndex)) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush(*BrushPath)) ];
42     Операция — DistributionGridPanel->AddSlot(XIndex, YIndex) [ Button.ToSharedRef() ]
49 Операция — InHeaderRow .NameContent() [ EnumPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(400.0f) [ DistributionGridPanel ]
```

<a id="sym-866486"></a>

## FDMXPixelMappingDistributionCustomization::OnGridButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.cpp, строка 62 · function

```
FReply FDMXPixelMappingDistributionCustomization::OnGridButtonClicked(int32 GridIndexX,int32 GridIndexY)
```

AST · строки 62–74

```
64 Если (EnumPropertyHandle.IsValid())
66   Объявляет — uint8 ChoosenDistribution = (GridIndexX * DistributionGridNumXPanels + GridIndexY);
68   Вызывает EnumPropertyHandle->NotifyPreChange()
69   Вызывает EnumPropertyHandle->SetValue(ChoosenDistribution)
70   Вызывает EnumPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
73 Возвращает FReply::Handled()
```

<a id="sym-866487"></a>

## FDMXPixelMappingDistributionCustomization::GetButtonColorAndOpacity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.cpp, строка 76 · function

```
FSlateColor FDMXPixelMappingDistributionCustomization::GetButtonColorAndOpacity(int32 GridIndexX,int32 GridIndexY)
```

AST · строки 76–91

```
78 Если (EnumPropertyHandle.IsValid())
80   Объявляет — uint8 CurrentDistribution = 0;
81   Если (EnumPropertyHandle->GetValue(CurrentDistribution) == FPropertyAccess::Result::Success)
83     Если (CurrentDistribution == (GridIndexX * DistributionGridNumXPanels + GridIndexY))
85       Возвращает FLinearColor(0.2f, 0.2f, 0.2f, 1.f)
90 Возвращает FLinearColor::Transparent
```

<a id="sym-866488"></a>

## FDMXPixelMappingDistributionCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXPixelMappingDistributionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866484)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-866489"></a>

## FDMXPixelMappingDistributionCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.h, строка 22 · prototype

```
void FDMXPixelMappingDistributionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866485)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-866490"></a>

## FDMXPixelMappingDistributionCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.h, строка 23 · function

```
void FDMXPixelMappingDistributionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-866491"></a>

## FDMXPixelMappingDistributionCustomization::GetButtonColorAndOpacity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.h, строка 28 · prototype

```
FSlateColor FDMXPixelMappingDistributionCustomization::GetButtonColorAndOpacity(int32 GridIndexX,int32 GridIndexY)
```

[Разбор связанной реализации](symbols-0867.md#sym-866487)

Комментарий исходника

```
Gets the color and opacity of the enum value buttons
```

<a id="sym-866492"></a>

## FDMXPixelMappingDistributionCustomization::OnGridButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/DMXPixelMappingDistributionCustomization.h, строка 31 · prototype

```
FReply FDMXPixelMappingDistributionCustomization::OnGridButtonClicked(int32 GridIndexX,int32 GridIndexY)
```

[Разбор связанной реализации](symbols-0867.md#sym-866486)

Комментарий исходника

```
Called when an enum value button in the grid was clicked
```

<a id="sym-866493"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FTakeRecorderDMXLibrarySourceEditorCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FTakeRecorderDMXLibrarySourceEditorCustomization>()
```

<a id="sym-866494"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.cpp, строка 25 · function

```
void FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–71

```
27 Записывает в StructHandle значение PropertyHandle
30 Объявляет — TArray<UObject*> CustomizedObjects;
31 Вызывает PropertyHandle->GetOuterObjects(CustomizedObjects)
32 Вызывает CustomizedDMXRecorders.Reserve(CustomizedObjects.Num())
34 Перебор — for (UObject* Object : CustomizedObjects)
36   Если (Object == nullptr || !Object->IsValidLowLevelFast())
38     Переходит к следующей итерации — continue;
41   Объявляет — UTakeRecorderDMXLibrarySource* DMXSource = Cast<UTakeRecorderDMXLibrarySource>(Object);
42   Если (DMXSource != nullptr)
44     Вызывает CustomizedDMXRecorders.Emplace(DMXSource)
47 Вызывает check(CustomizedDMXRecorders.Num())
50 Операция — HeaderRow .NameContent() [ SNullWidget::NullWidget // Empty label 'cause the button already has its label ] .ValueContent() .MinDesiredWidth(0.0f) .MaxDesiredWidth(0.0f) .HAlign(HAlign_Left) [ SNew(SButton) .IsEnabled(this, &FTakeRecorderDMXLibrarySourceEditorCustomization::GetAddAllEnabled) .OnClicked(this, &FTakeRecorderDMXLibrarySourceEditorCustomization::HandleOnClicked) .ToolTipText(LOCTEXT("ToolTip", "Add all Patches in the DMX Library to be recorded")) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AddAllPatches", "Add all Fixture Patches")) ] ]
```

<a id="sym-866495"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::GetAddAllEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.cpp, строка 73 · function

```
bool FTakeRecorderDMXLibrarySourceEditorCustomization::GetAddAllEnabled() const
```

AST · строки 73–86

```
76 Перебор — for (TWeakObjectPtr<UTakeRecorderDMXLibrarySource> DMXRecorder : CustomizedDMXRecorders)
78   Если (!DMXRecorder.IsValid() || !DMXRecorder->IsValidLowLevelFast() || DMXRecorder->DMXLibrary == nullptr || !DMXRecorder->DMXLibrary->IsValidLowLevelFast())
81     Возвращает false
85 Возвращает true
```

<a id="sym-866496"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::HandleOnClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.cpp, строка 88 · function

```
FReply FTakeRecorderDMXLibrarySourceEditorCustomization::HandleOnClicked()
```

AST · строки 88–115

```
90 Вызывает check(StructHandle.IsValid() && StructHandle->IsValidHandle())
95 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction", "Add all Fixture Patches for recording"));
98 Вызывает StructHandle->NotifyPreChange()
101 Перебор — for (TWeakObjectPtr<UTakeRecorderDMXLibrarySource> DMXRecorder : CustomizedDMXRecorders)
103   Если (DMXRecorder.IsValid() && DMXRecorder->IsValidLowLevelFast())
105     Вызывает DMXRecorder->AddAllPatches()
109 Вызывает StructHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
112 Вызывает StructHandle->NotifyFinishedChangingProperties()
114 Возвращает FReply::Handled()
```

<a id="sym-866497"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FTakeRecorderDMXLibrarySourceEditorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0867.md#sym-866493)

Комментарий исходника

```
Creates an instance of this property type customization
```

<a id="sym-866498"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.h, строка 21 · prototype

```
void FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0867.md#sym-866494)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-866499"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.h, строка 22 · function

```
void FTakeRecorderDMXLibrarySourceEditorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-866500"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::GetAddAllEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.h, строка 27 · prototype

```
bool FTakeRecorderDMXLibrarySourceEditorCustomization::GetAddAllEnabled() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866495)

Комментарий исходника

```
Checks whether all selected DMX Take Recorders have valid DMX Libraries
```

<a id="sym-866501"></a>

## FTakeRecorderDMXLibrarySourceEditorCustomization::HandleOnClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Customizations/TakeRecorderDMXLibrarySourceEditorCustomization.h, строка 29 · prototype

```
FReply FTakeRecorderDMXLibrarySourceEditorCustomization::HandleOnClicked()
```

[Разбор связанной реализации](symbols-0867.md#sym-866496)

Комментарий исходника

```
Add all Patches to be recorded on each DMX Take Recorder
```

<a id="sym-866502"></a>

## FDMXEditor::FDMXEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 36 · function

```
FDMXEditor::FDMXEditor()
```

AST · строки 36–38

```
37 Инициализирует — : AnalyticsProvider("DMXLibraryEditor")
38 Пустое тело функции.
```

<a id="sym-866503"></a>

## FDMXEditor::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 40 · function

```
FName FDMXEditor::GetToolkitFName() const
```

AST · строки 40–43

```
42 Возвращает ToolkitFName
```

<a id="sym-866504"></a>

## FDMXEditor::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 45 · function

```
FText FDMXEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DMXEditor", "DMX Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("DMXEditor", "DMX Editor")
```

<a id="sym-866505"></a>

## FDMXEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 50 · function

```
FString FDMXEditor::GetWorldCentricTabPrefix() const
```

AST · строки 50–53

```
52 Возвращает LOCTEXT("WorldCentricTabPrefix_LevelScript", "Script ").ToString()
```

<a id="sym-866506"></a>

## FDMXEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 55 · function

```
FLinearColor FDMXEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.3f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FLinearColor(0.0f, 0.0f, 0.3f, 0.5f)
```

<a id="sym-866507"></a>

## FDMXEditor::InitEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 60 · function

```
void FDMXEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXLibrary * DMXLibrary)
```

AST · строки 60–92

```
62 Если (!Toolbar.IsValid())
64   Записывает в Toolbar значение MakeShared<FDMXEditorToolbar>(SharedThis(this))
67 Если (!FixtureTypeSharedData.IsValid())
69   Записывает в FixtureTypeSharedData значение MakeShared<FDMXFixtureTypeSharedData>(SharedThis(this))
72 Если (!FixturePatchSharedData.IsValid())
74   Записывает в FixturePatchSharedData значение MakeShared<FDMXFixturePatchSharedData>(SharedThis(this))
78 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
79 Объявляет — const bool bCreateDefaultToolbar = true;
80 Объявляет — const TSharedRef<FTabManager::FLayout> DummyLayout = FTabManager::NewLayout("NullLayout")->AddArea(FTabManager::NewPrimaryArea());
81 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FDMXEditorModule::DMXEditorAppIdentifier, DummyLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, (UObject*)DMXLibrary)
83 Вызывает CommonInitialization(DMXLibrary)
85 Вызывает InitalizeExtenders()
87 Вызывает RegenerateMenusAndToolbars()
89 Объявляет — const bool bShouldOpenInDefaultsMode = true;
90 Объявляет — bool bNewlyCreated = true;
91 Вызывает RegisterApplicationModes(DMXLibrary, bShouldOpenInDefaultsMode, bNewlyCreated)
```

<a id="sym-866508"></a>

## FDMXEditor::CommonInitialization

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 94 · function

```
void FDMXEditor::CommonInitialization(UDMXLibrary * DMXLibrary)
```

AST · строки 94–98

```
96 Вызывает CreateDefaultCommands()
97 Вызывает CreateDefaultTabContents(DMXLibrary)
```

<a id="sym-866509"></a>

## FDMXEditor::InitalizeExtenders

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 100 · function

```
void FDMXEditor::InitalizeExtenders()
```

AST · строки 100–108

```
102 Объявляет — FDMXEditorModule* DMXEditorModule = &FDMXEditorModule::Get();
103 Объявляет — TSharedPtr<FExtender> MenuExtender = DMXEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
104 Вызывает AddMenuExtender(MenuExtender)
106 Объявляет — TSharedPtr<FExtender> ToolbarExtender = DMXEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
107 Вызывает AddToolbarExtender(ToolbarExtender)
```

<a id="sym-866510"></a>

## FDMXEditor::RegisterApplicationModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 110 · function

```
void FDMXEditor::RegisterApplicationModes(UDMXLibrary * DMXLibrary,bool bShouldOpenInDefaultsMode,bool bNewlyCreated)
```

AST · строки 110–117

```
113 Вызывает FWorkflowCentricApplication::AddApplicationMode( FDMXEditorApplicationMode::DefaultsMode, MakeShared<FDMXEditorDefaultApplicationMode>(SharedThis(this)))
116 Вызывает FWorkflowCentricApplication::SetCurrentMode(FDMXEditorApplicationMode::DefaultsMode)
```

<a id="sym-866511"></a>

## FDMXEditor::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 119 · function

```
UDMXLibrary * FDMXEditor::GetDMXLibrary() const
```

AST · строки 119–122

```
121 Возвращает Cast<UDMXLibrary>(GetEditingObject())
```

<a id="sym-866512"></a>

## FDMXEditor::ImportDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 124 · function

```
void FDMXEditor::ImportDMXLibrary() const
```

AST · строки 124–166

```
126 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
127 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
128 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
129 Если (!DMXLibrary || !DesktopPlatform || !DMXEditorSettings)
131   Завершает вызов без значения
134 Если (!DMXLibrary->GetEntities().IsEmpty())
136   Объявляет — const FText MessageText = LOCTEXT("MVRImportDialog", "DMX Library already contains data. Importing the MVR will clear existing data. Do you want to proceed?");
137   Если (FMessageDialog::Open(EAppMsgType::YesNo, MessageText) == EAppReturnType::No)
139     Завершает вызов без значения
143 Объявляет — const FString LastMVRImportPath = DMXEditorSettings->LastMVRImportPath;
144 Объявляет — const FString DefaultPath = FPaths::DirectoryExists(LastMVRImportPath) ? LastMVRImportPath : FPaths::ProjectSavedDir();
146 Объявляет — TArray<FString> OpenFilenames;
147 Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportMVR", "Import MVR").ToString(), DefaultPath, TEXT(""), TEXT("My Virtual Rig (*.mvr)|*.mvr"), EFileDialogFlags::None, OpenFilenames)
156 Если (OpenFilenames.IsEmpty())
158   Завершает вызов без значения
161 Если (ImportObject<UDMXLibrary>(DMXLibrary->GetOuter(), DMXLibrary->GetFName(), RF_Public | RF_Standalone, *OpenFilenames[0], nullptr))
163   Записывает в DMXEditorSettings->LastMVRImportPath значение FPaths::GetPath(OpenFilenames[0])
164   Вызывает DMXEditorSettings->SaveConfig()
```

<a id="sym-866513"></a>

## FDMXEditor::ExportDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 168 · function

```
void FDMXEditor::ExportDMXLibrary() const
```

AST · строки 168–177

```
170 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
171 Если (!DMXLibrary)
173   Завершает вызов без значения
176 Вызывает UE::DMX::FDMXMVRExporter::Export(DMXLibrary)
```

<a id="sym-866514"></a>

## FDMXEditor::RegisterToolbarTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 179 · function

```
void FDMXEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-866515"></a>

## FDMXEditor::CreateDefaultTabContents

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 184 · function

```
void FDMXEditor::CreateDefaultTabContents(UDMXLibrary * DMXLibrary)
```

AST · строки 184–189

```
186 Записывает в DMXLibraryEditorTab значение CreateDMXLibraryEditorTab()
187 Записывает в FixtureTypeEditor значение CreateFixtureTypeEditor()
188 Записывает в FixturePatchEditor значение CreateFixturePatchEditor()
```

<a id="sym-866516"></a>

## FDMXEditor::CreateDefaultCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 191 · function

```
void FDMXEditor::CreateDefaultCommands()
```

AST · строки 191–211

```
193 Вызывает FDMXEditorCommands::Register()
195 Вызывает ToolkitCommands->MapAction( FDMXEditorCommands::Get().ImportDMXLibrary, FExecuteAction::CreateSP(this, &FDMXEditor::ImportDMXLibrary) )
199 Вызывает ToolkitCommands->MapAction( FDMXEditorCommands::Get().ExportDMXLibrary, FExecuteAction::CreateSP(this, &FDMXEditor::ExportDMXLibrary) )
203 Вызывает ToolkitCommands->MapAction( FDMXEditorCommands::Get().AddNewEntityFixtureType, FExecuteAction::CreateLambda([this]() { OnAddNewEntity(UDMXEntityFixtureType::StaticClass()); }) )
207 Вызывает ToolkitCommands->MapAction( FDMXEditorCommands::Get().AddNewEntityFixturePatch, FExecuteAction::CreateLambda([this]() { OnAddNewEntity(UDMXEntityFixturePatch::StaticClass()); }) )
```

<a id="sym-866517"></a>

## FDMXEditor::CreateDefaultCommands::__anonf232ef430102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 205 · function

```
FDMXEditor::CreateDefaultCommands::__anonf232ef430102()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Вызывает OnAddNewEntity(UDMXEntityFixtureType::StaticClass())
```

<a id="sym-866518"></a>

## FDMXEditor::CreateDefaultCommands::__anonf232ef430202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 209 · function

```
FDMXEditor::CreateDefaultCommands::__anonf232ef430202()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Вызывает OnAddNewEntity(UDMXEntityFixturePatch::StaticClass())
```

<a id="sym-866519"></a>

## FDMXEditor::OnAddNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 213 · function

```
void FDMXEditor::OnAddNewEntity(TSubclassOf<UDMXEntity> InEntityClass)
```

AST · строки 213–281

```
215 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
216 Вызывает check(DMXLibrary)
218 Если (InEntityClass == UDMXEntityFixtureType::StaticClass())
220   Объявляет — FDMXEntityFixtureTypeConstructionParams FixtureTypeConstructionParams;
221   Записывает в FixtureTypeConstructionParams.ParentDMXLibrary значение DMXLibrary
223   Объявляет — UDMXEntityFixtureType* FixtureType = UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FixtureTypeConstructionParams);
224   Вызывает FixtureTypeSharedData->SelectFixtureTypes(TArray<TWeakObjectPtr<UDMXEntityFixtureType>>({ FixtureType }))
226 Иначе
226   Если (InEntityClass == UDMXEntityFixturePatch::StaticClass())
228     Если (UDMXEntity* LastAddedEntity = DMXLibrary->GetLastAddedEntity().Get())
230       Объявляет — UDMXEntityFixtureType* LastAddedFixtureType = [LastAddedEntity]() -> UDMXEntityFixtureType* { if (UDMXEntityFixtureType* EntityAsFixtureType = Cast<UDMXEntityFixtureType>(LastAddedEntity)) { return EntityAsFixtureType; } else if (UDMXEntityFixturePatch* EntityAsFixturePatch = Cast<UDMXEntityFixturePatch>(LastAddedEntity)) { return EntityAsFixturePatch->GetFixtureType(); } return nullptr; }();
243       Если (LastAddedFixtureType)
245         Объявляет — FDMXEntityFixturePatchConstructionParams FixturePatchConstructionParams;
246         Записывает в FixturePatchConstructionParams.FixtureTypeRef значение FDMXEntityFixtureTypeRef(LastAddedFixtureType)
248         Объявляет — const FScopedTransaction CreateFixtureTypeTransaction(LOCTEXT("CreateFixtureTypeTransaction", "Create DMX Fixture Type"));
249         Вызывает DMXLibrary->PreEditChange(nullptr)
251         Объявляет — UDMXEntityFixturePatch* NewFixturePatch = UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FixturePatchConstructionParams);
252         Вызывает FixturePatchSharedData->SelectFixturePatch(NewFixturePatch)
254         Вызывает DMXLibrary->PostEditChange()
256         Завершает вызов без значения
259     Иначе
261       Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypesInLibrary = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>();
262       Если (FixtureTypesInLibrary.Num() > 0)
264         Объявляет — FDMXEntityFixturePatchConstructionParams FixturePatchConstructionParams;
265         Записывает в FixturePatchConstructionParams.FixtureTypeRef значение FDMXEntityFixtureTypeRef(FixtureTypesInLibrary[0])
267         Объявляет — const FScopedTransaction CreateFixtureTypeTransaction(LOCTEXT("CreateFixturePatchTransaction", "Create DMX Fixture Patch"));
268         Вызывает DMXLibrary->PreEditChange(nullptr)
270         Объявляет — UDMXEntityFixturePatch* NewFixturePatch = UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FixturePatchConstructionParams);
271         Вызывает FixturePatchSharedData->SelectFixturePatch(NewFixturePatch)
273         Вызывает DMXLibrary->PostEditChange()
275       Иначе
277         Вызывает UE_LOGF(LogDMXRuntime, Warning, "Cannot create a fixture patch in Library %ls when the Library doesn't define any Fixture Types.", *DMXLibrary->GetName())
```

<a id="sym-866520"></a>

## FDMXEditor::OnAddNewEntity::__anonf232ef430302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 231 · function

```
UDMXEntityFixtureType * FDMXEditor::OnAddNewEntity::__anonf232ef430302()
```

Лямбда AST · строки 231–241

```
230 Захват лямбды — [LastAddedEntity]
232 Если (UDMXEntityFixtureType* EntityAsFixtureType = Cast<UDMXEntityFixtureType>(LastAddedEntity))
234   Возвращает EntityAsFixtureType
236 Иначе
236   Если (UDMXEntityFixturePatch* EntityAsFixturePatch = Cast<UDMXEntityFixturePatch>(LastAddedEntity))
238     Возвращает EntityAsFixturePatch->GetFixtureType()
240 Возвращает nullptr
```

<a id="sym-866521"></a>

## FDMXEditor::InvokeEditorTabFromEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 283 · function

```
bool FDMXEditor::InvokeEditorTabFromEntityType(TSubclassOf<UDMXEntity> InEntityClass)
```

AST · строки 283–314

```
285 Объявляет — using namespace UE::DMX;
288 Объявляет — FName TargetTabId = NAME_None;
289 Если (InEntityClass->IsChildOf(UDMXEntityFixtureType::StaticClass()))
291   Записывает в TargetTabId значение FDMXEditorTabNames::DMXFixtureTypesEditor
293 Иначе
293   Если (InEntityClass->IsChildOf(UDMXEntityFixturePatch::StaticClass()))
295     Записывает в TargetTabId значение FDMXEditorTabNames::DMXFixturePatchEditor
297   Иначе
299     Вызывает UE_LOG_DMXEDITOR(Error, TEXT("%S: Unimplemented Entity type. Can't set currect Tab."), __FUNCTION__)
302 Если (!TargetTabId.IsNone())
304   Объявляет — FName CurrentTab = FGlobalTabmanager::Get()->GetActiveTab()->GetLayoutIdentifier().TabType;
305   Если (!CurrentTab.IsEqual(TargetTabId))
307     Вызывает TabManager->TryInvokeTab(MoveTemp(TargetTabId))
310   Возвращает true
313 Возвращает false
```

<a id="sym-866522"></a>

## FDMXEditor::NewEntity_IsVisibleForType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 316 · function

```
bool FDMXEditor::NewEntity_IsVisibleForType(TSubclassOf<UDMXEntity> InEntityClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–319

```
318 Возвращает true
```

<a id="sym-866523"></a>

## FDMXEditor::RenameNewlyAddedEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 321 · function

```
void FDMXEditor::RenameNewlyAddedEntity(UDMXEntity * InEntity,TSubclassOf<UDMXEntity> InEntityClass)
```

AST · строки 321–334

```
323 Объявляет — TSharedPtr<SDMXEntityEditor> EntityEditor = GetEditorWidgetForEntityType(InEntityClass);
324 Если (!EntityEditor.IsValid())
326   Завершает вызов без значения
331 Вызывает check(EntityEditor.IsValid())
333 Вызывает EntityEditor->RequestRenameOnNewEntity(InEntity, ESelectInfo::OnMouseClick)
```

<a id="sym-866524"></a>

## FDMXEditor::GetEditorWidgetForEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 336 · function

```
TSharedPtr<SDMXEntityEditor> FDMXEditor::GetEditorWidgetForEntityType(TSubclassOf<UDMXEntity> InEntityClass) const
```

AST · строки 336–354

```
338 Объявляет — TSharedPtr<SDMXEntityEditor> EntityEditor = nullptr;
340 Если (InEntityClass->IsChildOf(UDMXEntityFixtureType::StaticClass()))
342   Возвращает FixtureTypeEditor
344 Иначе
344   Если (InEntityClass->IsChildOf(UDMXEntityFixturePatch::StaticClass()))
346     Возвращает FixturePatchEditor
348   Иначе
350     Вызывает UE_LOG_DMXEDITOR(Error, TEXT("%S not implemented for %s"), __FUNCTION__, *InEntityClass->GetFName().ToString())
353 Возвращает FixtureTypeEditor
```

<a id="sym-866525"></a>

## FDMXEditor::SelectEntityInItsTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 356 · function

```
void FDMXEditor::SelectEntityInItsTypeTab(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType)
```

AST · строки 356–369

```
358 Вызывает check(InEntity != nullptr)
360 Если (!InvokeEditorTabFromEntityType(InEntity->GetClass()))
362   Завершает вызов без значения
365 Если (TSharedPtr<SDMXEntityEditor> EntityEditor = GetEditorWidgetForEntityType(InEntity->GetClass()))
367   Вызывает EntityEditor->SelectEntity(InEntity, InSelectionType)
```

<a id="sym-866526"></a>

## FDMXEditor::SelectEntitiesInTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 371 · function

```
void FDMXEditor::SelectEntitiesInTypeTab(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type InSelectionType)
```

AST · строки 371–387

```
373 Если (InEntities.Num() == 0 || InEntities[0] == nullptr)
375   Завершает вызов без значения
378 Если (!InvokeEditorTabFromEntityType(InEntities[0]->GetClass()))
380   Завершает вызов без значения
383 Если (TSharedPtr<SDMXEntityEditor> EntityEditor = GetEditorWidgetForEntityType(InEntities[0]->GetClass()))
385   Вызывает EntityEditor->SelectEntities(InEntities, InSelectionType)
```

<a id="sym-866527"></a>

## FDMXEditor::GetSelectedEntitiesFromTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 389 · function

```
TArray<UDMXEntity * > FDMXEditor::GetSelectedEntitiesFromTypeTab(TSubclassOf<UDMXEntity> InEntityClass) const
```

AST · строки 389–397

```
391 Если (TSharedPtr<SDMXEntityEditor> EntityEditor = GetEditorWidgetForEntityType(InEntityClass))
393   Возвращает EntityEditor->GetSelectedEntities()
396 Возвращает TArray<UDMXEntity*>()
```

<a id="sym-866528"></a>

## FDMXEditor::CreateDMXLibraryEditorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 399 · function

```
TSharedRef<SDMXLibraryEditorTab> FDMXEditor::CreateDMXLibraryEditorTab()
```

AST · строки 399–407

```
401 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
402 Вызывает check(DMXLibrary)
404 Возвращает SNew(SDMXLibraryEditorTab) .DMXLibrary(DMXLibrary) .DMXEditor(SharedThis(this))
```

<a id="sym-866529"></a>

## FDMXEditor::CreateFixtureTypeEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 409 · function

```
TSharedRef<SDMXFixtureTypeEditor> FDMXEditor::CreateFixtureTypeEditor()
```

AST · строки 409–412

```
411 Возвращает SNew(SDMXFixtureTypeEditor, SharedThis(this))
```

<a id="sym-866530"></a>

## FDMXEditor::CreateFixturePatchEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 414 · function

```
TSharedRef<SDMXFixturePatchEditor> FDMXEditor::CreateFixturePatchEditor()
```

AST · строки 414–418

```
416 Возвращает SNew(SDMXFixturePatchEditor) .DMXEditor(SharedThis(this))
```

<a id="sym-866531"></a>

## FDMXEditor::GetFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 420 · function

```
TSharedPtr<FDMXFixtureTypeSharedData> FDMXEditor::GetFixtureTypeSharedData() const
```

AST · строки 420–423

```
422 Возвращает FixtureTypeSharedData
```

<a id="sym-866532"></a>

## FDMXEditor::GetFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditor.cpp, строка 425 · function

```
const TSharedPtr<FDMXFixturePatchSharedData> & FDMXEditor::GetFixturePatchSharedData() const
```

Границы Ctags · строки 425–428

```
427 Возвращает FixturePatchSharedData
```

<a id="sym-866533"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDMXEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-866534"></a>

## FDMXEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 59 · function

```
void FDMXEditorModule::StartupModule()
```

AST · строки 59–82

```
61 Вызывает FDMXEditorCommands::Register()
62 Вызывает BindDMXEditorCommands()
64 Вызывает FDMXConflictMonitorCommands::Register()
66 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
67 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
69 Вызывает RegisterAssetTypeCategories()
71 Вызывает RegisterClassCustomizations()
72 Вызывает RegisterPropertyTypeCustomizations()
73 Вызывает RegisterSequencerTypes()
74 Вызывает RegisterNomadTabSpawners()
75 Вызывает ExtendLevelEditorToolbar()
76 Вызывает CreateLevelEditorToolbarDMXMenuExtender()
78 Вызывает StartupPIEManager()
80 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
81 Вызывает AssetRegistry.OnFilesLoaded().AddStatic(&FDMXEditorModule::FixGDTFAssetNames)
```

<a id="sym-866535"></a>

## FDMXEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 84 · function

```
void FDMXEditorModule::ShutdownModule()
```

AST · строки 84–101

```
86 Если (UObjectInitialized())
88   Вызывает UToolMenus::Get()->RemoveSection("LevelEditor.LevelEditorToolBar.User", "DMX")
91 Вызывает FDMXEditorCommands::Unregister()
92 Вызывает FDMXConflictMonitorCommands::Unregister()
94 Вызывает MenuExtensibilityManager.Reset()
95 Вызывает ToolBarExtensibilityManager.Reset()
96 Вызывает DMXLevelEditorMenuCommands.Reset()
98 Вызывает UnregisterCustomClassLayouts()
99 Вызывает UnregisterCustomPropertyTypeLayouts()
100 Вызывает UnregisterCustomSequencerTrackTypes()
```

<a id="sym-866536"></a>

## FDMXEditorModule::Get

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 103 · function

```
FDMXEditorModule & FDMXEditorModule::Get()
```

Границы Ctags · строки 103–106

```
105 Возвращает FModuleManager::GetModuleChecked<FDMXEditorModule>("DMXEditor")
```

<a id="sym-866537"></a>

## FDMXEditorModule::CreateEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 108 · function

```
TSharedRef<FDMXEditor> FDMXEditorModule::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXLibrary * DMXLibrary)
```

AST · строки 108–114

```
110 Объявляет — TSharedRef<FDMXEditor> NewDMXEditor = MakeShared<FDMXEditor>();
111 Вызывает NewDMXEditor->InitEditor(Mode, InitToolkitHost, DMXLibrary)
113 Возвращает NewDMXEditor
```

<a id="sym-866538"></a>

## FDMXEditorModule::ExportDMXLibraryAsMVRFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 116 · function

```
void FDMXEditorModule::ExportDMXLibraryAsMVRFile(UDMXLibrary * DMXLibrary,const FString & DesiredName) const
```

AST · строки 116–122

```
118 Если (DMXLibrary)
120   Вызывает UE::DMX::FDMXMVRExporter::Export(DMXLibrary, DesiredName)
```

<a id="sym-866539"></a>

## FDMXEditorModule::FixGDTFAssetNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 124 · function

```
void FDMXEditorModule::FixGDTFAssetNames()
```

AST · строки 124–188

```
126 Если (!UObjectInitialized())
128   Завершает вызов без значения
131 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
133 Объявляет — constexpr bool bSearchSubclasses = true;
134 Объявляет — TArray<FAssetData> GDTFAssets;
135 Вызывает AssetRegistry.GetAssetsByClass(UDMXImportGDTF::StaticClass()->GetClassPathName(), GDTFAssets, bSearchSubclasses)
137 Объявляет — TArray<UDMXImportGDTF*> InvalidGDTFAssets;
138 Вызывает Algo::TransformIf(GDTFAssets, InvalidGDTFAssets, [](const FAssetData& Asset) { return Asset.IsValid() && ObjectTools::SanitizeObjectName(Asset.AssetName.ToString()) != Asset.AssetName; }, [](const FAssetData& Asset) { return Cast<UDMXImportGDTF>(Asset.GetAsset()); })
150 Если (InvalidGDTFAssets.IsEmpty())
152   Завершает вызов без значения
155 Объявляет — FText MessageText = LOCTEXT("FixGDTFAssetNames", "Detected GDTF assets with invalid asset names.\nWould you like to rename them now?\n\n");
156 Перебор — for (UDMXImportGDTF* GDTF : InvalidGDTFAssets)
158   Записывает в MessageText значение FText::Format(FText::FromString("{0}\n{1} -> {2}"), MessageText, FText::FromString(GDTF->GetName()), FText::FromString(ObjectTools::SanitizeObjectName(GDTF->GetName())))
161 Если (FMessageDialog::Open(EAppMsgType::YesNo, MessageText) == EAppReturnType::No)
163   Завершает вызов без значения
166 Перебор — for (UDMXImportGDTF* GDTF : InvalidGDTFAssets)
168   Если (GDTF->GetOutermostObject() == GDTF->GetPackage() && GDTF->HasAnyFlags(RF_ClassDefaultObject | RF_Standalone | RF_Public))
170     Объявляет — FString SaneName = ObjectTools::SanitizeObjectName(GDTF->GetName());
171     Если (!IsUniqueObjectName(*SaneName, GDTF))
173       Записывает в SaneName значение MakeUniqueObjectName(GDTF->GetOutermost(), GDTF->GetClass(), *SaneName).ToString()
176     Объявляет — const FSoftObjectPath OldObjectPath = FSoftObjectPath(GDTF);
178     Объявляет — const FTopLevelAssetPath NewAssetPath(*GDTF->GetPathName(), *SaneName);
179     Объявляет — const FSoftObjectPath NewObjectPath(NewAssetPath);
181     Объявляет — TArray<FAssetRenameData> AssetToRename;
182     Вызывает AssetToRename.Add(FAssetRenameData(OldObjectPath, NewObjectPath))
184     Объявляет — FAssetToolsModule& Module = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
185     Вызывает Module.Get().RenameAssets(AssetToRename)
```

<a id="sym-866540"></a>

## FDMXEditorModule::FixGDTFAssetNames::__anon77fde6090102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 140 · function

```
FDMXEditorModule::FixGDTFAssetNames::__anon77fde6090102(const FAssetData& Asset)
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — []
141 Возвращает Asset.IsValid() && ObjectTools::SanitizeObjectName(Asset.AssetName.ToString()) != Asset.AssetName
```

<a id="sym-866541"></a>

## FDMXEditorModule::FixGDTFAssetNames::__anon77fde6090202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 146 · function

```
FDMXEditorModule::FixGDTFAssetNames::__anon77fde6090202(const FAssetData& Asset)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Возвращает Cast<UDMXImportGDTF>(Asset.GetAsset())
```

<a id="sym-866542"></a>

## FDMXEditorModule::BindDMXEditorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 190 · function

```
void FDMXEditorModule::BindDMXEditorCommands()
```

AST · строки 190–225

```
192 Вызывает check(!DMXLevelEditorMenuCommands.IsValid())
194 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
195 Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
197 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().OpenChannelsMonitor, FExecuteAction::CreateStatic(&FDMXEditorModule::OpenChannelsMonitor) )
201 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().OpenActivityMonitor, FExecuteAction::CreateStatic(&FDMXEditorModule::OpenActivityMonitor) )
205 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().OpenConflictMonitor, FExecuteAction::CreateStatic(&FDMXEditorModule::OpenConflictMonitor) )
209 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().OpenPatchTool, FExecuteAction::CreateStatic(&FDMXEditorModule::OpenPatchTool) )
213 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().ToggleReceiveDMX, FExecuteAction::CreateStatic(&FDMXEditorModule::OnToggleReceiveDMX), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FDMXEditorModule::IsReceiveDMXEnabled) )
219 Вызывает CommandList->MapAction( FDMXEditorCommands::Get().ToggleSendDMX, FExecuteAction::CreateStatic(&FDMXEditorModule::OnToggleSendDMX), FCanExecuteAction(), FIsActionChecked::CreateStatic(&FDMXEditorModule::IsSendDMXEnabled) )
```

<a id="sym-866543"></a>

## FDMXEditorModule::ExtendLevelEditorToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 227 · function

```
void FDMXEditorModule::ExtendLevelEditorToolbar()
```

AST · строки 227–269

```
229 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.User");
231 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("DMX");
233 Объявляет — FToolMenuEntry DMXEntry = FToolMenuEntry::InitComboButton( "DMXMenu", FUIAction(), FOnGetContent::CreateStatic(&FDMXEditorModule::GenerateDMXLevelEditorToolbarMenu), LOCTEXT("LevelEditorToolbarDMXButtonLabel", "DMX"), LOCTEXT("LevelEditorToolbarDMXButtonTooltip", "DMX Tools"), TAttribute<FSlateIcon>::CreateLambda([]() { bool bSendEnabled = UDMXProtocolBlueprintLibrary::IsSendDMXEnabled(); bool bReceiveEnabled = UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled(); if (bSendEnabled && bReceiveEnabled) { static const FSlateIcon IconSendReceiveDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendReceiveDMXEnabled"); return IconSendReceiveDMXEnabled; } else if (bSendEnabled) { static const FSlateIcon IconSendDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendDMXEnabled"); return IconSendDMXEnabled; } else if (bReceiveEnabled) { static const FSlateIcon IconReceiveDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ReceiveDMXEnabled"); return IconReceiveDMXEnabled; } else { static const FSlateIcon IconSendReceiveDMXDisabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendReceiveDMXDisabled"); return IconSendReceiveDMXDisabled; } }) );
267 Записывает в DMXEntry.StyleNameOverride значение "CalloutToolbar"
268 Вызывает Section.AddEntry(DMXEntry)
```

<a id="sym-866544"></a>

## FDMXEditorModule::ExtendLevelEditorToolbar::__anon77fde6090302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 240 · function

```
FDMXEditorModule::ExtendLevelEditorToolbar::__anon77fde6090302()
```

Лямбда AST · строки 240–264

```
239 Захват лямбды — []
241 Объявляет — bool bSendEnabled = UDMXProtocolBlueprintLibrary::IsSendDMXEnabled();
242 Объявляет — bool bReceiveEnabled = UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled();
244 Если (bSendEnabled && bReceiveEnabled)
246   Объявляет — static const FSlateIcon IconSendReceiveDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendReceiveDMXEnabled");
247   Возвращает IconSendReceiveDMXEnabled
249 Иначе
249   Если (bSendEnabled)
251     Объявляет — static const FSlateIcon IconSendDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendDMXEnabled");
252     Возвращает IconSendDMXEnabled
254   Иначе
254     Если (bReceiveEnabled)
256       Объявляет — static const FSlateIcon IconReceiveDMXEnabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ReceiveDMXEnabled");
257       Возвращает IconReceiveDMXEnabled
259     Иначе
261       Объявляет — static const FSlateIcon IconSendReceiveDMXDisabled = FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendReceiveDMXDisabled");
262       Возвращает IconSendReceiveDMXDisabled
```

<a id="sym-866545"></a>

## FDMXEditorModule::CreateLevelEditorToolbarDMXMenuExtender

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 271 · function

```
void FDMXEditorModule::CreateLevelEditorToolbarDMXMenuExtender()
```

AST · строки 271–274

```
273 Записывает в LevelEditorToolbarDMXMenuExtender значение MakeShared<FExtender>()
```

<a id="sym-866546"></a>

## FDMXEditorModule::GenerateDMXLevelEditorToolbarMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 276 · function

```
TSharedRef<SWidget> FDMXEditorModule::GenerateDMXLevelEditorToolbarMenu()
```

AST · строки 276–330

```
278 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
279 Объявляет — TSharedPtr<FUICommandList> CommandBindings = LevelEditorModule.GetGlobalLevelEditorActions();
281 Объявляет — FMenuBuilder MenuBuilder(true, CommandBindings, LevelEditorToolbarDMXMenuExtender);
283 Объявляет — static const FName NoExtensionHook = NAME_None;
284 Вызывает MenuBuilder.BeginSection(NoExtensionHook, LOCTEXT("MenuSectionDMXTools", "DMX Tools"))
286 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().OpenChannelsMonitor, "ChannelsMonitor", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ChannelsMonitor") )
292 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().OpenActivityMonitor, "ActivityMonitor", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ActivityMonitor") )
298 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().OpenConflictMonitor, "ConflictMonitor", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ConflictMonitor") )
304 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().OpenPatchTool, "PatchTool", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PatchTool") )
312 Вызывает MenuBuilder.BeginSection(NoExtensionHook, LOCTEXT("MenuSectionDMXInputOutput", "DMX IO"))
314 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().ToggleReceiveDMX, "ReceiveDMXEnabled", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ReceiveDMX") )
320 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().ToggleSendDMX, "SendDMXEnabled", TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.SendDMX") )
327 Вызывает MenuBuilder.EndSection()
329 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-866547"></a>

## FDMXEditorModule::RegisterAssetTypeCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 332 · function

```
void FDMXEditorModule::RegisterAssetTypeCategories()
```

AST · строки 332–336

```
334 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
335 Записывает в DMXEditorAssetCategory значение AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
```

<a id="sym-866548"></a>

## FDMXEditorModule::RegisterClassCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 338 · function

```
void FDMXEditorModule::RegisterClassCustomizations()
```

AST · строки 338–351

```
340 Объявляет — using namespace UE::DMX;
343 Вызывает RegisterCustomClassLayout(UDMXEntityFixtureType::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDMXEntityFixtureTypeDetails::MakeInstance) )
348 Вызывает RegisterCustomClassLayout(ADMXMVRSceneActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDMXMVRSceneActorDetails::MakeInstance) )
```

<a id="sym-866549"></a>

## FDMXEditorModule::RegisterPropertyTypeCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 353 · function

```
void FDMXEditorModule::RegisterPropertyTypeCustomizations()
```

AST · строки 353–418

```
355 Объявляет — using namespace UE::DMX;
358 Вызывает RegisterCustomPropertyTypeLayout("EDMXPixelMappingDistribution", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXPixelMappingDistributionCustomization::MakeInstance) )
363 Вызывает RegisterCustomPropertyTypeLayout("EDMXFixtureSignalFormat", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXFixtureSignalFormatCustomization::MakeInstance) )
368 Вызывает RegisterCustomPropertyTypeLayout(FDMXFixtureFunction::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXFixtureFunctionCustomization::MakeInstance) )
373 Вызывает RegisterCustomPropertyTypeLayout(FDMXAttributeName::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXAttributeNameCustomization::MakeInstance) )
378 Вызывает RegisterCustomPropertyTypeLayout(FDMXFixtureCategory::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXFixtureCategoryCustomization::MakeInstance) )
383 Вызывает RegisterCustomPropertyTypeLayout(FDMXEntityFixtureTypeRef::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXEntityReferenceCustomization::MakeInstance) )
388 Вызывает RegisterCustomPropertyTypeLayout(FDMXEntityFixturePatchRef::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXEntityReferenceCustomization::MakeInstance) )
393 Вызывает RegisterCustomPropertyTypeLayout(FDMXLibraryPortReferences::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXLibraryPortReferencesCustomization::MakeInstance) )
398 Вызывает RegisterCustomPropertyTypeLayout(FAddAllPatchesButton::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTakeRecorderDMXLibrarySourceEditorCustomization::MakeInstance) )
403 Объявляет — const TArray<FName> StructNames { FDMXFixtureMode::StaticStruct()->GetFName(), FDMXInputPortReference::StaticStruct()->GetFName(), FDMXOutputPortReference::StaticStruct()->GetFName() };
410 Перебор — for (const FName& StructName : StructNames)
412   Вызывает RegisterCustomPropertyTypeLayout ( StructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXAutoExpandedStructCustomization::MakeInstance) )
```

<a id="sym-866550"></a>

## FDMXEditorModule::RegisterSequencerTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 420 · function

```
void FDMXEditorModule::RegisterSequencerTypes()
```

AST · строки 420–424

```
423 Вызывает RegisterCustomSequencerTrackType(FOnCreateTrackEditor::CreateStatic(&FDMXLibraryTrackEditor::CreateTrackEditor))
```

<a id="sym-866551"></a>

## FDMXEditorModule::RegisterNomadTabSpawners

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 426 · function

```
void FDMXEditorModule::RegisterNomadTabSpawners()
```

AST · строки 426–453

```
428 Объявляет — using namespace UE::DMX;
430 Вызывает RegisterNomadTabSpawner(FDMXEditorTabNames::ChannelsMonitor, FOnSpawnTab::CreateStatic(&FDMXEditorModule::OnSpawnChannelsMonitorTab)) .SetDisplayName(LOCTEXT("ChannelsMonitorTabTitle", "DMX Channel Monitor")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ChannelsMonitor"))
436 Вызывает RegisterNomadTabSpawner(FDMXEditorTabNames::ActivityMonitor, FOnSpawnTab::CreateStatic(&FDMXEditorModule::OnSpawnActivityMonitorTab)) .SetDisplayName(LOCTEXT("ActivityMonitorTabTitle", "DMX Activity Monitor")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ActivityMonitor"))
442 Вызывает RegisterNomadTabSpawner(FDMXEditorTabNames::ConflictMonitor, FOnSpawnTab::CreateStatic(&FDMXEditorModule::OnSpawnConflictMonitorTab)) .SetDisplayName(LOCTEXT("OutputConflictMonitorTabTitle", "DMX Output Conflict Monitor")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ConflictMonitor"))
448 Вызывает RegisterNomadTabSpawner(FDMXEditorTabNames::PatchTool, FOnSpawnTab::CreateStatic(&FDMXEditorModule::OnSpawnPatchToolTab)) .SetDisplayName(LOCTEXT("PatchToolTabTitle", "DMX Patch Tool")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PatchTool"))
```

<a id="sym-866552"></a>

## FDMXEditorModule::StartupPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 455 · function

```
void FDMXEditorModule::StartupPIEManager()
```

AST · строки 455–458

```
457 Записывает в PIEManager значение MakeUnique<FDMXPIEManager>()
```

<a id="sym-866553"></a>

## FDMXEditorModule::OnSpawnChannelsMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 460 · function

```
TSharedRef<SDockTab> FDMXEditorModule::OnSpawnChannelsMonitorTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 460–468

```
462 Возвращает SNew(SDockTab) .Label(LOCTEXT("ChannelsMonitorTitle", "DMX Channel Monitor")) .TabRole(ETabRole::NomadTab) [ SNew(SDMXChannelsMonitor) ]
```

<a id="sym-866554"></a>

## FDMXEditorModule::OnSpawnActivityMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 470 · function

```
TSharedRef<SDockTab> FDMXEditorModule::OnSpawnActivityMonitorTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 470–478

```
472 Возвращает SNew(SDockTab) .Label(LOCTEXT("ActivityMonitorTitle", "DMX Activity Monitor")) .TabRole(ETabRole::NomadTab) [ SNew(SDMXActivityMonitor) ]
```

<a id="sym-866555"></a>

## FDMXEditorModule::OnSpawnConflictMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 480 · function

```
TSharedRef<SDockTab> FDMXEditorModule::OnSpawnConflictMonitorTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 480–489

```
482 Объявляет — using namespace UE::DMX;
483 Возвращает SNew(SDockTab) .Label(LOCTEXT("ConflictMonitorTitle", "DMX Output Conflict Monitor")) .TabRole(ETabRole::NomadTab) [ SNew(SDMXConflictMonitor) ]
```

<a id="sym-866556"></a>

## FDMXEditorModule::OnSpawnPatchToolTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 491 · function

```
TSharedRef<SDockTab> FDMXEditorModule::OnSpawnPatchToolTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 491–499

```
493 Возвращает SNew(SDockTab) .Label(LOCTEXT("PatchToolTitle", "DMX Patch Tool")) .TabRole(ETabRole::NomadTab) [ SNew(UE::DMX::SDMXPatchTool) ]
```

<a id="sym-866557"></a>

## FDMXEditorModule::OpenChannelsMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 501 · function

```
void FDMXEditorModule::OpenChannelsMonitor()
```

AST · строки 501–505

```
503 Объявляет — using namespace UE::DMX;
504 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FDMXEditorTabNames::ChannelsMonitor)
```

<a id="sym-866558"></a>

## FDMXEditorModule::OpenActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 507 · function

```
void FDMXEditorModule::OpenActivityMonitor()
```

AST · строки 507–511

```
509 Объявляет — using namespace UE::DMX;
510 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FDMXEditorTabNames::ActivityMonitor)
```

<a id="sym-866559"></a>

## FDMXEditorModule::OpenConflictMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 513 · function

```
void FDMXEditorModule::OpenConflictMonitor()
```

AST · строки 513–517

```
515 Объявляет — using namespace UE::DMX;
516 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FDMXEditorTabNames::ConflictMonitor)
```

<a id="sym-866560"></a>

## FDMXEditorModule::OpenPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 519 · function

```
void FDMXEditorModule::OpenPatchTool()
```

AST · строки 519–523

```
521 Объявляет — using namespace UE::DMX;
522 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FDMXEditorTabNames::PatchTool)
```

<a id="sym-866561"></a>

## FDMXEditorModule::OnToggleSendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 525 · function

```
void FDMXEditorModule::OnToggleSendDMX()
```

AST · строки 525–537

```
527 Объявляет — bool bAffectEditor = true;
529 Если (UDMXProtocolBlueprintLibrary::IsSendDMXEnabled())
531   Вызывает UDMXProtocolBlueprintLibrary::SetSendDMXEnabled(false, bAffectEditor)
533 Иначе
535   Вызывает UDMXProtocolBlueprintLibrary::SetSendDMXEnabled(true, bAffectEditor)
```

<a id="sym-866562"></a>

## FDMXEditorModule::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 539 · function

```
bool FDMXEditorModule::IsSendDMXEnabled()
```

Возвращает результат UDMXProtocolBlueprintLibrary::IsSendDMXEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает UDMXProtocolBlueprintLibrary::IsSendDMXEnabled()
```

<a id="sym-866563"></a>

## FDMXEditorModule::OnToggleReceiveDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 544 · function

```
void FDMXEditorModule::OnToggleReceiveDMX()
```

AST · строки 544–556

```
546 Объявляет — bool bAffectEditor = true;
548 Если (UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled())
550   Вызывает UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled(false, bAffectEditor)
552 Иначе
554   Вызывает UDMXProtocolBlueprintLibrary::SetReceiveDMXEnabled(true, bAffectEditor)
```

<a id="sym-866564"></a>

## FDMXEditorModule::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 558 · function

```
bool FDMXEditorModule::IsReceiveDMXEnabled()
```

Возвращает результат UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает UDMXProtocolBlueprintLibrary::IsReceiveDMXEnabled()
```

<a id="sym-866565"></a>

## FDMXEditorModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 563 · function

```
void FDMXEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 563–574

```
565 Вызывает check(ClassName != NAME_None)
567 Вызывает RegisteredClassNames.Add(ClassName)
569 Объявляет — static FName PropertyEditor("PropertyEditor");
570 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
571 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, DetailLayoutDelegate)
573 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-866566"></a>

## FDMXEditorModule::UnregisterCustomClassLayouts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 576 · function

```
void FDMXEditorModule::UnregisterCustomClassLayouts()
```

AST · строки 576–589

```
578 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
580   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
582   Перебор — for (const FName& ClassName : RegisteredClassNames)
584     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
588 Вызывает RegisteredClassNames.Reset()
```

<a id="sym-866567"></a>

## FDMXEditorModule::RegisterCustomPropertyTypeLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 591 · function

```
void FDMXEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

AST · строки 591–602

```
593 Вызывает check(PropertyTypeName != NAME_None)
595 Вызывает RegisteredPropertyTypes.Add(PropertyTypeName)
597 Объявляет — static FName PropertyEditor("PropertyEditor");
598 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
599 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(PropertyTypeName, PropertyTypeLayoutDelegate)
601 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-866568"></a>

## FDMXEditorModule::UnregisterCustomPropertyTypeLayouts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 604 · function

```
void FDMXEditorModule::UnregisterCustomPropertyTypeLayouts()
```

AST · строки 604–617

```
606 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
608   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
610   Перебор — for (const FName& PropertyTypeName : RegisteredPropertyTypes)
612     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PropertyTypeName)
616 Вызывает RegisteredPropertyTypes.Reset()
```

<a id="sym-866569"></a>

## FDMXEditorModule::RegisterCustomSequencerTrackType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 619 · function

```
void FDMXEditorModule::RegisterCustomSequencerTrackType(const FOnCreateTrackEditor & CreateTrackEditorDelegate)
```

AST · строки 619–623

```
621 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
622 Вызывает RegisteredSequencerTrackHandles.Add(SequencerModule.RegisterTrackEditor(CreateTrackEditorDelegate))
```

<a id="sym-866570"></a>

## FDMXEditorModule::UnregisterCustomSequencerTrackTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 625 · function

```
void FDMXEditorModule::UnregisterCustomSequencerTrackTypes()
```

AST · строки 625–638

```
627 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(TEXT("Sequencer")))
629   Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
631   Перебор — for (const FDelegateHandle& TrackCreateHandle : RegisteredSequencerTrackHandles)
633     Вызывает SequencerModule->UnRegisterTrackEditor(TrackCreateHandle)
637 Вызывает RegisteredSequencerTrackHandles.Reset()
```

<a id="sym-866571"></a>

## FDMXEditorModule::RegisterNomadTabSpawner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 640 · function

```
FTabSpawnerEntry & FDMXEditorModule::RegisterNomadTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab)
```

Границы Ctags · строки 640–644

```
642 Вызывает RegisteredNomadTabNames.Add(TabId)
643 Возвращает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabId, OnSpawnTab, CanSpawnTab)
```

<a id="sym-866572"></a>

## FDMXEditorModule::UnregisterNomadTabSpawners

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorModule.cpp, строка 646 · function

```
void FDMXEditorModule::UnregisterNomadTabSpawners()
```

AST · строки 646–652

```
648 Перебор — for (const FName& NomadTabName : RegisteredNomadTabNames)
650   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(NomadTabName)
```

<a id="sym-866573"></a>

## FDMXEditorStyle::FDMXEditorStyle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 18 · function

```
FDMXEditorStyle::FDMXEditorStyle()
```

AST · строки 18–214

```
19 Инициализирует — : FSlateStyleSet("DMXEditorStyle")
21 Объявляет — static const FVector2D Icon8x8(8.f, 8.f);
22 Объявляет — static const FVector2D Icon16x16(16.f, 16.f);
23 Объявляет — static const FVector2D Icon64x64(64.f, 64.f);
25 Объявляет — static const FVector2D Icon20x20(20.f, 20.f);
26 Объявляет — static const FVector2D Icon40x40(40.f, 40.f);
27 Объявляет — static const FVector2D Icon50x40(50.f, 40.f);
28 Объявляет — static const FVector2D Icon34x29(34.f, 29.f);
29 Объявляет — static const FVector2D Icon51x30(51.f, 30.f);
30 Объявляет — static const FVector2D Icon51x31(51.f, 31.f);
32 Объявляет — const FSlateColor SelectorColor = FAppStyle::GetSlateColor("SelectorColor");
34 Объявляет — const TSharedPtr<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>(GetStyleSetName());
36 Объявляет — static const TCHAR* DMXEnginePluginName = TEXT("DMXEngine");
37 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(DMXEnginePluginName);
38 Если (ensureMsgf(Plugin.IsValid(), TEXT("Cannot find Plugin 'DMXEngine' hence cannot set the DMXEditorStyle root directory.")))
40   Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Content/Slate"))
42 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
46 Вызывает Set("DMXEditor.WhiteBrush", new FSlateColorBrush(FLinearColor(1.f, 1.f, 1.f, 1.f)))
47 Вызывает Set("DMXEditor.BlackBrush", new FSlateColorBrush(FLinearColor(0.f, 0.f, 0.f, 1.f)))
52 Вызывает Set("DMXEditor.RoundedPropertyBorder", new FSlateRoundedBoxBrush(FLinearColor::Black, 4.f))
53 Вызывает Set("DMXEditor.WhiteRoundedPropertyBorder", new FSlateRoundedBoxBrush(FLinearColor::White, 2.f))
55 Вызывает Set("FixturePatcher.FragmentBorder.Normal", new BORDER_BRUSH("FixturePatch_Border_Full_16x", 2.f / 8.f))
56 Вызывает Set("FixturePatcher.FragmentBorder.L", new BORDER_BRUSH("FixturePatch_Border_L_16x", 2.f / 8.f))
57 Вызывает Set("FixturePatcher.FragmentBorder.R", new BORDER_BRUSH("FixturePatch_Border_R_16x", 2.f / 8.f))
58 Вызывает Set("FixturePatcher.FragmentBorder.TB", new BORDER_BRUSH("FixturePatch_Border_M_16x", 2.f / 8.f))
63 Объявляет — static const TCHAR* FontPathRoboto = TEXT("Font'/Engine/EngineFonts/Roboto.Roboto'");
64 Объявляет — static const UFont* FontRoboto = Cast<UFont>(StaticLoadObject(UFont::StaticClass(), nullptr, FontPathRoboto));
65 Вызывает check(FontRoboto != nullptr)
67 Вызывает Set("DMXEditor.Font.InputChannelID", FSlateFontInfo(FontRoboto, 8, FName(TEXT("Light"))))
68 Вызывает Set("DMXEditor.Font.InputChannelValue", FSlateFontInfo(FontRoboto, 10, FName(TEXT("Regular"))))
70 Вызывает Set("DMXEditor.Font.InputUniverseHeader", FSlateFontInfo(FontRoboto, 10, FName(TEXT("Bold"))))
71 Вызывает Set("DMXEditor.Font.InputUniverseID", FSlateFontInfo(FontRoboto, 10, FName(TEXT("Regular"))))
72 Вызывает Set("DMXEditor.Font.InputUniverseChannelID", FSlateFontInfo(FontRoboto, 10, FName(TEXT("Regular"))))
73 Вызывает Set("DMXEditor.Font.InputUniverseChannelValue", FSlateFontInfo(FontRoboto, 10, FName(TEXT("Light"))))
76 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", 9)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f / 8.f)));
84 Объявляет — const FTextBlockStyle NormalLogText = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Mono", 9.f)) .SetColorAndOpacity(FStyleColors::Foreground) .SetSelectedBackgroundColor(FStyleColors::Highlight) .SetHighlightColor(FStyleColors::Black);
90 Вызывает Set("ConflictLog.Normal", NormalLogText)
92 Вызывает Set("ConflictLog.Title", FTextBlockStyle(NormalLogText) .SetFont(DEFAULT_FONT("Mono", 10.f)))
95 Вызывает Set("ConflictLog.Warning", FTextBlockStyle(NormalLogText) .SetColorAndOpacity(FStyleColors::Warning))
98 Вызывает Set("ConflictLog.Error", FTextBlockStyle(NormalLogText) .SetColorAndOpacity(FStyleColors::Error))
104 Вызывает Set("ClassIcon.DMXLibrary", new IMAGE_BRUSH_SVG("DMXLibrary_16", Icon16x16))
105 Вызывает Set("ClassThumbnail.DMXLibrary", new IMAGE_BRUSH_SVG("DMXLibrary_64", Icon64x64))
110 Вызывает Set("Icons.DMXLibrary", new IMAGE_BRUSH_SVG("DMXLibrary_20", Icon20x20))
112 Вызывает Set("Icons.DMXLibrarySettings", new CORE_IMAGE_BRUSH_SVG("Starship/Common/settings", Icon16x16))
114 Вызывает Set("Icons.DMXLibraryToolbar.Import", new CORE_IMAGE_BRUSH_SVG("Starship/Common/import", Icon20x20))
115 Вызывает Set("Icons.DMXLibraryToolbar.Export", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Export", Icon20x20))
117 Вызывает Set("Icons.FixtureType", new IMAGE_BRUSH_SVG("FixtureType_16", Icon16x16))
118 Вызывает Set("Icons.FixturePatch", new IMAGE_BRUSH_SVG("FixturePatch_16", Icon16x16))
120 Вызывает Set("Icons.SendReceiveDMXEnabled", new IMAGE_BRUSH_SVG("SendReceiveDMXEnabled_20", Icon20x20))
121 Вызывает Set("Icons.ReceiveDMXEnabled", new IMAGE_BRUSH_SVG("ReceiveDMXEnabled_20", Icon20x20))
122 Вызывает Set("Icons.SendDMXEnabled", new IMAGE_BRUSH_SVG("SendDMXEnabled_20", Icon20x20))
123 Вызывает Set("Icons.SendReceiveDMXDisabled", new IMAGE_BRUSH_SVG("SendReceiveDMXDisabled_20", Icon20x20))
125 Вызывает Set("Icons.ChannelsMonitor", new IMAGE_BRUSH_SVG("ChannelsMonitor_16", Icon16x16))
126 Вызывает Set("Icons.ActivityMonitor", new IMAGE_BRUSH_SVG("ActivityMonitor_16", Icon16x16))
127 Вызывает Set("Icons.ConflictMonitor", new CORE_IMAGE_BRUSH_SVG("Starship/Common/OutputLog", Icon16x16))
128 Вызывает Set("Icons.OutputConsole", new IMAGE_BRUSH_SVG("OutputConsole_16", Icon16x16))
129 Вызывает Set("Icons.PatchTool", new IMAGE_BRUSH_SVG("PatchTool_16", Icon16x16))
130 Вызывает Set("Icons.ReceiveDMX", new IMAGE_BRUSH_SVG("ToggleReceiveDMX_16", Icon16x16))
131 Вызывает Set("Icons.SendDMX", new IMAGE_BRUSH_SVG("ToggleSendDMX_16", Icon16x16))
133 Вызывает Set("Icons.WarningExclamationMark", new CORE_IMAGE_BRUSH("Old/Tiles/Outer/alertSolid", Icon16x16, FStyleColors::Warning))
137 Вызывает Set("Icons.Preview", new IMAGE_BRUSH_SVG("Preview", Icon16x16))
138 Вызывает Set("Icons.PlayDMX", new CORE_IMAGE_BRUSH_SVG("Starship/Common/play", Icon20x20))
139 Вызывает Set("Icons.StopDMX", new CORE_IMAGE_BRUSH_SVG("Starship/Common/stop", Icon20x20))
141 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
142 Вызывает Set("Icons.ResumeDMX", new CORE_IMAGE_BRUSH_SVG("Starship/MainToolbar/simulate", Icon20x20))
143 Вызывает Set("Icons.PauseDMX", new CORE_IMAGE_BRUSH_SVG("Starship/MainToolbar/pause", Icon20x20))
144 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
150 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.0.0", new IMAGE_BRUSH("icon_PixelDirection_0_0_161x160", Icon34x29))
151 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.0.1", new IMAGE_BRUSH("icon_PixelDirection_0_1_161x160", Icon34x29))
152 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.0.2", new IMAGE_BRUSH("icon_PixelDirection_0_2_161x160", Icon34x29))
153 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.0.3", new IMAGE_BRUSH("icon_PixelDirection_0_3_161x160", Icon34x29))
155 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.1.0", new IMAGE_BRUSH("icon_PixelDirection_1_0_161x160", Icon34x29))
156 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.1.1", new IMAGE_BRUSH("icon_PixelDirection_1_1_161x160", Icon34x29))
157 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.1.2", new IMAGE_BRUSH("icon_PixelDirection_1_2_161x160", Icon34x29))
158 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.1.3", new IMAGE_BRUSH("icon_PixelDirection_1_3_161x160", Icon34x29))
160 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.2.0", new IMAGE_BRUSH("icon_PixelDirection_2_0_161x160", Icon34x29))
161 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.2.1", new IMAGE_BRUSH("icon_PixelDirection_2_1_161x160", Icon34x29))
162 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.2.2", new IMAGE_BRUSH("icon_PixelDirection_2_2_161x160", Icon34x29))
163 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.2.3", new IMAGE_BRUSH("icon_PixelDirection_2_3_161x160", Icon34x29))
165 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.3.0", new IMAGE_BRUSH("icon_PixelDirection_3_0_161x160", Icon34x29))
166 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.3.1", new IMAGE_BRUSH("icon_PixelDirection_3_1_161x160", Icon34x29))
167 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.3.2", new IMAGE_BRUSH("icon_PixelDirection_3_2_161x160", Icon34x29))
168 Вызывает Set("DMXEditor.PixelMapping.DistributionGrid.3.3", new IMAGE_BRUSH("icon_PixelDirection_3_3_161x160", Icon34x29))
173 Вызывает Set("DMXEditor.OutputConsole.Fader", new FSlateColorBrush(FLinearColor(.2f, .2f, .2f, .2f)))
174 Вызывает Set("DMXEditor.OutputConsole.Fader_Highlighted", new FSlateColorBrush(FLinearColor(.4f, .4f, .4f, .4f)))
176 Вызывает Set("DMXEditor.OutputConsole.MacroSineWave", new IMAGE_BRUSH("icon_MacroSineWave_51x31", Icon51x31))
177 Вызывает Set("DMXEditor.OutputConsole.MacroMin", new IMAGE_BRUSH("icon_MacroMin_51x30", Icon51x30))
178 Вызывает Set("DMXEditor.OutputConsole.MacroMax", new IMAGE_BRUSH("icon_MacroMax_51x30", Icon51x30))
180 Объявляет — static const FLinearColor DefaultFaderBackColor = FLinearColor::FromSRGBColor(FColor::FromHex("191919"));
181 Объявляет — static const FLinearColor DefaultFaderFillColor = FLinearColor::FromSRGBColor(FColor::FromHex("00aeef"));
182 Объявляет — static const FLinearColor DefeaultFaderForeColor = FLinearColor::FromSRGBColor(FColor::FromHex("ffffff"));
184 Вызывает Set("DMXEditor.OutputConsole.Fader", FSpinBoxStyle(FAppStyle::GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .SetBackgroundBrush(CORE_BOX_BRUSH("Common/Spinbox", FMargin(4.f / 16.f), DefaultFaderBackColor)) .SetHoveredBackgroundBrush(CORE_BOX_BRUSH("Common/Spinbox", FMargin(4.f / 16.f), DefaultFaderBackColor)) .SetActiveFillBrush(CORE_BOX_BRUSH("Common/Spinbox_Fill", FMargin(4.f / 16.f), DefaultFaderFillColor)) .SetInactiveFillBrush(CORE_BOX_BRUSH("Common/Spinbox_Fill", FMargin(4.f / 16.f), DefaultFaderFillColor)) .SetForegroundColor(DefeaultFaderForeColor) .SetArrowsImage(FSlateNoResource()))
195 Вызывает Set("FixturePatchList.Row", FTableRowStyle() .SetEvenRowBackgroundBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.1f, .1f, .1f, .1f))) .SetOddRowBackgroundBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.2f, .2f, .2f, .2f))) .SetEvenRowBackgroundHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.1f, .1f, .1f, .3f))) .SetOddRowBackgroundHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.2f, .2f, .2f, .3f))) .SetInactiveBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.3f, .3f, .3f, .5f))) .SetInactiveHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.3f, .3f, .3f, .7f))) .SetActiveBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.3f, .3f, .3f, .6f))) .SetActiveHoveredBrush(CORE_IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(.3f, .3f, .3f, .8f))) .SetSelectorFocusedBrush(CORE_BORDER_BRUSH("Common/Selector", FMargin(4.f / 16.f), FLinearColor(1.f, 1.f, 1.f, .7f))) .SetDropIndicator_Above(CORE_BOX_BRUSH("Common/DropZoneIndicator_Above", FMargin(10.0f / 16.0f, 10.0f / 16.0f, 0, 0), FLinearColor(1.f, 1.f, 1.f, .7f))) .SetDropIndicator_Onto(CORE_BOX_BRUSH("Common/DropZoneIndicator_Onto", FMargin(4.0f / 16.0f), FLinearColor(1.f, 1.f, 1.f, .7f))) .SetDropIndicator_Below(CORE_BOX_BRUSH("Common/DropZoneIndicator_Below", FMargin(10.0f / 16.0f, 0, 0, 10.0f / 16.0f), FLinearColor(1.f, 1.f, 1.f, .7f))) )
210 Вызывает Set("FixturePatchFragment.ConflictBackground", new IMAGE_BRUSH("FixturePatch_ConflictBack_36x", FVector2D(36.f, 36.f), FStyleColors::Warning, ESlateBrushTileType::Both))
213 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-866574"></a>

## FDMXEditorStyle::~FDMXEditorStyle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 216 · function

```
FDMXEditorStyle::~FDMXEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-866575"></a>

## FDMXEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 221 · function

```
const FDMXEditorStyle & FDMXEditorStyle::Get()
```

Границы Ctags · строки 221–225

```
223 Объявляет — static const FDMXEditorStyle Inst;
224 Возвращает Inst
```

<a id="sym-866576"></a>

## FDMXEditorStyle::Initialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 235 · function

```
void FDMXEditorStyle::Initialize()
```

AST · строки 235–243

```
238 Если (!StyleInstance_DEPRECATED.IsValid())
240   Записывает в StyleInstance_DEPRECATED значение MakeShared<FDMXEditorStyle>()
241   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance_DEPRECATED)
```

<a id="sym-866577"></a>

## FDMXEditorStyle::Shutdown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 245 · function

```
void FDMXEditorStyle::Shutdown()
```

AST · строки 245–252

```
248 Вызывает ensureMsgf(StyleInstance_DEPRECATED.IsValid(), TEXT("FDMXEditorStyle::Shutdown called, but StyleInstance wasn't initialized"))
249 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance_DEPRECATED)
250 Вызывает ensure(StyleInstance_DEPRECATED.IsUnique())
251 Вызывает StyleInstance_DEPRECATED.Reset()
```

<a id="sym-866578"></a>

## FDMXEditorStyle::ReloadTextures

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorStyle.cpp, строка 254 · function

```
void FDMXEditorStyle::ReloadTextures()
```

AST · строки 254–261

```
257 Если (FSlateApplication::IsInitialized())
259   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-866579"></a>

## UE::DMX::FDMXEditorTabNames::FDMXEditorTabNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorTabNames.h, строка 35 · prototype

```
UE::DMX::FDMXEditorTabNames::FDMXEditorTabNames()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-866580"></a>

## FDMXEntityObjectTextFactory::CanCreate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 37 · function

```
bool FDMXEntityObjectTextFactory::CanCreate(const FString & InTextBuffer)
```

AST · строки 37–43

```
39 Объявляет — TSharedRef<FDMXEntityObjectTextFactory> Factory = MakeShareable(new FDMXEntityObjectTextFactory());
42 Возвращает Factory->CanCreateObjectsFromText(InTextBuffer)
```

<a id="sym-866581"></a>

## FDMXEntityObjectTextFactory::Create

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 46 · function

```
TSharedPtr<FDMXEntityObjectTextFactory> FDMXEntityObjectTextFactory::Create(const FString & InTextBuffer,UDMXLibrary * InParentLibrary)
```

AST · строки 46–61

```
48 Объявляет — TSharedRef<FDMXEntityObjectTextFactory> Factory = MakeShareable(new FDMXEntityObjectTextFactory());
51 Если (IsValid(InParentLibrary) && Factory->CanCreateObjectsFromText(InTextBuffer))
53   Объявляет — EObjectFlags ObjectFlags = RF_Transactional;
55   Вызывает Factory->ProcessBuffer(InParentLibrary, ObjectFlags, InTextBuffer)
57   Возвращает Factory
60 Возвращает nullptr
```

<a id="sym-866582"></a>

## FDMXEntityObjectTextFactory::FDMXEntityObjectTextFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 65 · function

```
FDMXEntityObjectTextFactory::FDMXEntityObjectTextFactory()
```

AST · строки 65–67

```
66 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
67 Пустое тело функции.
```

<a id="sym-866583"></a>

## FDMXEntityObjectTextFactory::CanCreateClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 70 · function

```
bool FDMXEntityObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 70–74

```
73 Возвращает ObjectClass->IsChildOf(UDMXEntity::StaticClass())
```

<a id="sym-866584"></a>

## FDMXEntityObjectTextFactory::ProcessConstructedObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 76 · function

```
void FDMXEntityObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 76–84

```
78 Вызывает check(NewObject)
80 Если (UDMXEntity* NewEntity = Cast<UDMXEntity>(NewObject))
82   Вызывает NewEntities.Add(NewEntity)
```

<a id="sym-866585"></a>

## FDMXEditorUtils::ValidateEntityName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 88 · function

```
bool FDMXEditorUtils::ValidateEntityName(const FString & NewEntityName,const UDMXLibrary * InLibrary,UClass * InEntityClass,FText & OutReason)
```

AST · строки 88–124

```
90 Если (NewEntityName.Len() >= NAME_SIZE)
92   Записывает в OutReason значение LOCTEXT("NameTooLong", "The name is too long")
93   Возвращает false
96 Если (NewEntityName.TrimStartAndEnd().IsEmpty())
98   Записывает в OutReason значение LOCTEXT("NameEmpty", "The name can't be blank!")
99   Возвращает false
103 Объявляет — bool bNameIsUsed = false;
104 Вызывает InLibrary->ForEachEntityOfTypeWithBreak(InEntityClass, [&bNameIsUsed, &NewEntityName](UDMXEntity* Entity) { if (Entity->GetDisplayName() == NewEntityName) { bNameIsUsed = true; return false; // Break the loop } return true; // Keep checking Entities' names })
114 Если (bNameIsUsed)
116   Записывает в OutReason значение LOCTEXT("ExistingEntityName", "Name already exists")
117   Возвращает false
119 Иначе
121   Записывает в OutReason значение FText::GetEmpty()
122   Возвращает true
```

<a id="sym-866586"></a>

## FDMXEditorUtils::ValidateEntityName::__anon920deed40102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 105 · function

```
FDMXEditorUtils::ValidateEntityName::__anon920deed40102(UDMXEntity* Entity)
```

Лямбда AST · строки 105–112

```
104 Захват лямбды — [&bNameIsUsed, &NewEntityName]
106 Если (Entity->GetDisplayName() == NewEntityName)
108   Записывает в bNameIsUsed значение true
109   Возвращает false
111 Возвращает true
```

<a id="sym-866587"></a>

## FDMXEditorUtils::RenameEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 126 · function

```
void FDMXEditorUtils::RenameEntity(UDMXLibrary * InLibrary,UDMXEntity * InEntity,const FString & NewName)
```

AST · строки 126–141

```
128 Если (InEntity == nullptr)
130   Завершает вызов без значения
133 Если (!NewName.IsEmpty() && !NewName.Equals(InEntity->GetDisplayName()))
135   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameEntity", "Rename Entity"));
136   Вызывает InEntity->Modify()
139   Вызывает InEntity->SetName(NewName)
```

<a id="sym-866588"></a>

## FDMXEditorUtils::IsEntityUsed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 143 · function

```
bool FDMXEditorUtils::IsEntityUsed(const UDMXLibrary * InLibrary,const UDMXEntity * InEntity)
```

AST · строки 143–169

```
145 Если (InLibrary != nullptr && InEntity != nullptr)
147   Если (const UDMXEntityFixtureType* EntityAsFixtureType = Cast<UDMXEntityFixtureType>(InEntity))
149     Объявляет — bool bIsUsed = false;
150     Вызывает InLibrary->ForEachEntityOfTypeWithBreak<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Patch) { if (Patch->GetFixtureType() == InEntity) { bIsUsed = true; return false; } return true; })
160     Возвращает bIsUsed
162   Иначе
164     Возвращает false
168 Возвращает false
```

<a id="sym-866589"></a>

## FDMXEditorUtils::IsEntityUsed::__anon920deed40202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 151 · function

```
FDMXEditorUtils::IsEntityUsed::__anon920deed40202(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 151–158

```
150 Захват лямбды — [&]
152 Если (Patch->GetFixtureType() == InEntity)
154   Записывает в bIsUsed значение true
155   Возвращает false
157 Возвращает true
```

<a id="sym-866590"></a>

## FDMXEditorUtils::CopyEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 171 · function

```
void FDMXEditorUtils::CopyEntities(const TArray<UDMXEntity * > && EntitiesToCopy)
```

AST · строки 171–193

```
174 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
176 Объявляет — const FExportObjectInnerContext Context;
177 Объявляет — FStringOutputDevice Archive;
181 Объявляет — TMap<FName, UDMXEntityFixtureType*> CopiedPatchTemplates;
184 Перебор — for (UDMXEntity* Entity : EntitiesToCopy)
187   Вызывает UExporter::ExportToOutputDevice(&Context, Entity, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, GetTransientPackage())
191 Объявляет — FString ExportedText = Archive;
192 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-866591"></a>

## FDMXEditorUtils::CanPasteEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 195 · function

```
bool FDMXEditorUtils::CanPasteEntities(UDMXLibrary * ParentLibrary)
```

AST · строки 195–202

```
197 Объявляет — FString ClipboardContent;
198 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
201 Возвращает FDMXEntityObjectTextFactory::CanCreate(ClipboardContent)
```

<a id="sym-866592"></a>

## FDMXEditorUtils::CreateEntitiesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 204 · function

```
TArray<UDMXEntity * > FDMXEditorUtils::CreateEntitiesFromClipboard(UDMXLibrary * ParentLibrary)
```

AST · строки 204–217

```
207 Объявляет — FString TextToImport;
208 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
211 Если (TSharedPtr<FDMXEntityObjectTextFactory> Factory = FDMXEntityObjectTextFactory::Create(TextToImport, ParentLibrary))
213   Возвращает Factory->NewEntities
216 Возвращает TArray<UDMXEntity*>()
```

<a id="sym-866593"></a>

## FDMXEditorUtils::AreFixtureTypesIdentical

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 219 · function

```
bool FDMXEditorUtils::AreFixtureTypesIdentical(const UDMXEntityFixtureType * A,const UDMXEntityFixtureType * B)
```

AST · строки 219–294

```
221 Если (A == B)
223   Возвращает true
225 Если (A == nullptr || B == nullptr)
227   Возвращает false
229 Если (A->GetClass() != B->GetClass())
231   Возвращает false
235 Объявляет — const UStruct* Struct = UDMXEntityFixtureType::StaticClass();
236 Объявляет — TPropertyValueIterator<const FProperty> ItA(Struct, A);
237 Объявляет — TPropertyValueIterator<const FProperty> ItB(Struct, B);
239 Объявляет — static const FName NAME_ParentLibrary = TEXT("ParentLibrary");
240 Объявляет — static const FName NAME_Id = TEXT("Id");
242 Цикл — for (; ItA && ItB; ++ItA, ++ItB)
244   Объявляет — const FProperty* PropertyA = ItA->Key;
245   Объявляет — const FProperty* PropertyB = ItB->Key;
247   Если (PropertyA == nullptr || PropertyB == nullptr)
249     Возвращает false
254   Если (!PropertyA->SameType(PropertyB))
256     Возвращает false
260   Если (PropertyA->GetFName() == GET_MEMBER_NAME_CHECKED(UDMXEntity, Name) || PropertyA->GetFName() == NAME_ParentLibrary)
263     Переходит к следующей итерации — continue;
266   Если (PropertyA->GetFName() == NAME_Id)
269     Цикл — for (int32 PropertyCount = 0; PropertyCount < 4; ++PropertyCount)
271       Операция — ++ItA
272       Операция — ++ItB
274     Переходит к следующей итерации — continue;
277   Объявляет — const void* ValueA = ItA->Value;
278   Объявляет — const void* ValueB = ItB->Value;
280   Если (!PropertyA->Identical(ValueA, ValueB))
282     Возвращает false
288 Если (ItA || ItB)
290   Возвращает false
293 Возвращает true
```

<a id="sym-866594"></a>

## FDMXEditorUtils::GetEntityTypeNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 296 · function

```
FText FDMXEditorUtils::GetEntityTypeNameText(TSubclassOf<UDMXEntity> EntityClass,bool bPlural)
```

AST · строки 296–319

```
298 Если (EntityClass->IsChildOf(UDMXEntityFixtureType::StaticClass()))
300   Возвращает FText::Format( LOCTEXT("EntityTypeName_FixtureType", "Fixture {0}|plural(one=Type, other=Types)"), bPlural ? 2 : 1 )
305 Иначе
305   Если (EntityClass->IsChildOf(UDMXEntityFixturePatch::StaticClass()))
307     Возвращает FText::Format( LOCTEXT("EntityTypeName_FixturePatch", "Fixture {0}|plural(one=Patch, other=Patches)"), bPlural ? 2 : 1 )
312   Иначе
314     Возвращает FText::Format( LOCTEXT("EntityTypeName_NotImplemented", "{0}|plural(one=Entity, other=Entities)"), bPlural ? 2 : 1 )
```

<a id="sym-866595"></a>

## FDMXEditorUtils::UpdatePatchColors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 321 · function

```
void FDMXEditorUtils::UpdatePatchColors(UDMXLibrary * Library)
```

AST · строки 321–361

```
323 Вызывает check(Library)
325 Объявляет — TArray<UDMXEntityFixturePatch*> Patches = Library->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
326 Перебор — for (UDMXEntityFixturePatch* Patch : Patches)
328   Если (Patch->EditorColor == FLinearColor(1.0f, 0.0f, 1.0f))
330     Объявляет — FLinearColor NewColor;
332     Объявляет — UDMXEntityFixturePatch** ColoredPatchOfSameType = Patches.FindByPredicate([&](const UDMXEntityFixturePatch* Other) { return Other != Patch && Other->GetFixtureType() == Patch->GetFixtureType() && Other->EditorColor != FLinearColor::White; });
338     Если (ColoredPatchOfSameType)
340       Записывает в NewColor значение (*ColoredPatchOfSameType)->EditorColor
342     Иначе
344       Записывает в NewColor значение FLinearColor::MakeRandomColor()
347       Если (NewColor.R > 0.6f)
349         Записывает в NewColor.R значение FMath::Abs(NewColor.R - 1.0f)
353     Объявляет — FProperty* ColorProperty = FindFProperty<FProperty>(UDMXEntityFixturePatch::StaticClass(), GET_MEMBER_NAME_CHECKED(UDMXEntityFixturePatch, EditorColor));
355     Вызывает Patch->Modify()
356     Вызывает Patch->PreEditChange(ColorProperty)
357     Записывает в Patch->EditorColor значение NewColor
358     Вызывает Patch->PostEditChange()
```

<a id="sym-866596"></a>

## FDMXEditorUtils::UpdatePatchColors::__anon920deed40302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 332 · function

```
FDMXEditorUtils::UpdatePatchColors::__anon920deed40302(const UDMXEntityFixturePatch* Other)
```

Лямбда AST · строки 332–336

```
332 Захват лямбды — [&]
333 Возвращает Other != Patch && Other->GetFixtureType() == Patch->GetFixtureType() && Other->EditorColor != FLinearColor::White
```

<a id="sym-866597"></a>

## FDMXEditorUtils::GetAllAssetsOfClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 363 · function

```
void FDMXEditorUtils::GetAllAssetsOfClass(UClass * Class,TArray<UObject * > & OutObjects)
```

AST · строки 363–375

```
365 Вызывает check(Class)
367 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
368 Объявляет — TArray<FAssetData> OutAssets;
369 Вызывает AssetRegistry.GetAssetsByClass(Class->GetClassPathName(), OutAssets, true)
371 Перебор — for (const FAssetData& Asset : OutAssets)
373   Вызывает OutObjects.Add(Asset.GetAsset())
```

<a id="sym-866598"></a>

## FDMXEditorUtils::DoesLibraryHaveUniverseConflicts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 377 · function

```
bool FDMXEditorUtils::DoesLibraryHaveUniverseConflicts(UDMXLibrary * Library,FText & OutInputPortConflictMessage,FText & OutOutputPortConflictMessage)
```

AST · строки 377–446

```
379 Вызывает check(Library)
381 Записывает в OutInputPortConflictMessage значение FText::GetEmpty()
382 Записывает в OutOutputPortConflictMessage значение FText::GetEmpty()
384 Объявляет — TArray<UObject*> LoadedLibraries;
385 Вызывает GetAllAssetsOfClass(UDMXLibrary::StaticClass(), LoadedLibraries)
387 Перебор — for (UObject* OtherLibrary : LoadedLibraries)
389   Если (OtherLibrary == Library)
391     Переходит к следующей итерации — continue;
394   Объявляет — UDMXLibrary* OtherDMXLibrary = CastChecked<UDMXLibrary>(OtherLibrary);
397   Перебор — for (const FDMXInputPortSharedRef& InputPort : Library->GetInputPorts())
399     Перебор — for (const FDMXInputPortSharedRef& OtherInputPort : OtherDMXLibrary->GetInputPorts())
401       Если (InputPort->GetProtocol() == OtherInputPort->GetProtocol())
403         Если (InputPort->GetLocalUniverseStart() <= OtherInputPort->GetLocalUniverseEnd() && OtherInputPort->GetLocalUniverseStart() <= InputPort->GetLocalUniverseEnd())
406           Переходит к следующей итерации — continue;
409         Если (OutInputPortConflictMessage.IsEmpty())
411           Записывает в OutInputPortConflictMessage значение LOCTEXT("LibraryInputPortUniverseConflictMessageStart", "Libraries use the same Input Port: ")
414         Записывает в OutInputPortConflictMessage значение FText::Format(LOCTEXT("LibraryInputPortUniverseConflictMessage", "{0} {1}"), OutInputPortConflictMessage, FText::FromString(OtherDMXLibrary->GetName()))
420   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : Library->GetOutputPorts())
422     Перебор — for (const FDMXOutputPortSharedRef& OtherOutputPort : OtherDMXLibrary->GetOutputPorts())
424       Если (OutputPort->GetProtocol() == OtherOutputPort->GetProtocol())
426         Если (OutputPort->GetLocalUniverseStart() <= OtherOutputPort->GetLocalUniverseEnd() && OtherOutputPort->GetLocalUniverseStart() <= OutputPort->GetLocalUniverseEnd())
429           Переходит к следующей итерации — continue;
432         Если (OutOutputPortConflictMessage.IsEmpty())
434           Записывает в OutOutputPortConflictMessage значение LOCTEXT("LibraryOutputPortUniverseConflictMessageStart", "Libraries that use the same Output Port: ")
437         Записывает в OutInputPortConflictMessage значение FText::Format(LOCTEXT("LibraryOutputPortUniverseConflictMessage", "{0} {1}"), OutOutputPortConflictMessage, FText::FromString(OtherDMXLibrary->GetName()))
443 Объявляет — bool bNoConflictsFound = OutOutputPortConflictMessage.IsEmpty() && OutInputPortConflictMessage.IsEmpty();
445 Возвращает bNoConflictsFound
```

<a id="sym-866599"></a>

## FDMXEditorUtils::ClearAllDMXPortBuffers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 448 · function

```
void FDMXEditorUtils::ClearAllDMXPortBuffers()
```

AST · строки 448–452

```
451 Вызывает FDMXPortManager::Get().ClearBuffers()
```

<a id="sym-866600"></a>

## FDMXEditorUtils::ClearFixturePatchCachedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 454 · function

```
void FDMXEditorUtils::ClearFixturePatchCachedData()
```

AST · строки 454–471

```
457 Объявляет — UDMXSubsystem* Subsystem = UDMXSubsystem::GetDMXSubsystem_Callable();
458 Если (Subsystem && Subsystem->IsValidLowLevel())
460   Объявляет — TArray<TSoftObjectPtr<UDMXLibrary>> DMXLibraries = Subsystem->GetDMXLibraries();
461   Перебор — for (const TSoftObjectPtr<UDMXLibrary>& Library : DMXLibraries)
463     Если (Library.IsValid())
465       Вызывает Library.Get()->ForEachEntityOfType<UDMXEntityFixturePatch>([](UDMXEntityFixturePatch* Patch) { Patch->RebuildCache(); })
```

<a id="sym-866601"></a>

## FDMXEditorUtils::ClearFixturePatchCachedData::__anon920deed40402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 465 · function

```
FDMXEditorUtils::ClearFixturePatchCachedData::__anon920deed40402(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 465–467

```
465 Захват лямбды — []
466 Вызывает Patch->RebuildCache()
```

<a id="sym-866602"></a>

## FDMXEditorUtils::GetOrCreatePackage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 473 · function

```
UPackage * FDMXEditorUtils::GetOrCreatePackage(TWeakObjectPtr<UObject> Parent,const FString & DesiredName)
```

AST · строки 473–500

```
475 Объявляет — UPackage* Package = nullptr;
476 Объявляет — FString NewPackageName;
478 Если (Parent.IsValid() && Parent->IsA(UPackage::StaticClass()))
480   Записывает в Package значение StaticCast<UPackage*>(Parent.Get())
483 Если (!Package)
485   Если (Parent.IsValid() && Parent->GetOutermost())
487     Записывает в NewPackageName значение FPackageName::GetLongPackagePath(Parent->GetOutermost()->GetName()) + "/" + DesiredName
489   Иначе
491     Возвращает nullptr
494   Записывает в NewPackageName значение UPackageTools::SanitizePackageName(NewPackageName)
495   Записывает в Package значение CreatePackage(*NewPackageName)
496   Вызывает Package->FullyLoad()
499 Возвращает Package
```

<a id="sym-866603"></a>

## FDMXEditorUtils::ParseAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 502 · function

```
TArray<FString> FDMXEditorUtils::ParseAttributeNames(const FString & InputString)
```

AST · строки 502–524

```
505 Объявляет — static const TCHAR* AttributeNameParamDelimiters[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(";") };
513 Объявляет — TArray<FString> AttributeNameStrings;
514 Объявляет — constexpr bool bParseEmpty = false;
515 Вызывает InputString.ParseIntoArray(AttributeNameStrings, AttributeNameParamDelimiters, 4, bParseEmpty)
517 Объявляет — TArray<FString> Result;
518 Перебор — for (const FString& String : AttributeNameStrings)
520   Вызывает Result.Add(String.TrimStartAndEnd())
523 Возвращает Result
```

<a id="sym-866604"></a>

## FDMXEditorUtils::ParseUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 526 · function

```
TArray<int32> FDMXEditorUtils::ParseUniverses(const FString & InputString)
```

AST · строки 526–605

```
528 Объявляет — TArray<int32> Result;
531 Объявляет — static const TCHAR* UniverseAddressParamDelimiters[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(";") };
538 Если (InputString.EndsWith(UniverseAddressParamDelimiters[0]) || InputString.EndsWith(UniverseAddressParamDelimiters[1]) || InputString.EndsWith(UniverseAddressParamDelimiters[2]) || InputString.EndsWith(UniverseAddressParamDelimiters[3]))
543   Объявляет — TArray<FString> UniverseAddressStringArray;
545   Объявляет — constexpr bool bCullEmpty = true;
546   Вызывает InputString.ParseIntoArray(UniverseAddressStringArray, UniverseAddressParamDelimiters, 4, bCullEmpty)
547   Если (UniverseAddressStringArray.Num() == 1)
549     Объявляет — int32 Universe;
550     Если (LexTryParseString(Universe, *UniverseAddressStringArray[0]))
552       Вызывает Result.Add(Universe)
553       Возвращает Result
559 Объявляет — const FRegexPattern UniversesPattern(TEXT("^(?:universe|uni)\\s*(.*)"), ERegexPatternFlags::CaseInsensitive);
560 Объявляет — FRegexMatcher Regex(UniversesPattern, *InputString);
561 Если (Regex.FindNext())
563   Объявляет — FString UniversesString = Regex.GetCaptureGroup(1);
564   Вызывает UniversesString.RemoveSpacesInline()
566   Объявляет — static const TCHAR* UniversesDelimiter[] = { TEXT(",") };
570   Объявляет — TArray<FString> UniveresStringArray;
572   Объявляет — constexpr bool bCullEmpty = true;
573   Вызывает UniversesString.ParseIntoArray(UniveresStringArray, UniversesDelimiter, 1, bCullEmpty)
574   Перебор — for (const FString& UniversesSubstring : UniveresStringArray)
576     Объявляет — static const TCHAR* UniverseRangeDelimiter[] = { TEXT("-") };
581     Объявляет — TArray<FString> UniverseRangeStringArray;
582     Вызывает UniversesSubstring.ParseIntoArray(UniverseRangeStringArray, UniverseRangeDelimiter, 1, bCullEmpty)
584     Объявляет — int32 UniverseStart;
585     Объявляет — int32 UniverseEnd;
586     Объявляет — int32 Universe;
587     Если (UniverseRangeStringArray.Num() == 2 && LexTryParseString(UniverseStart, *UniverseRangeStringArray[0]) && LexTryParseString(UniverseEnd, *UniverseRangeStringArray[1]) && UniverseStart < UniverseEnd)
592       Цикл — for (Universe = UniverseStart; Universe <= UniverseEnd; Universe++)
594         Вызывает Result.Add(Universe)
597     Иначе
597       Если (LexTryParseString(Universe, *UniversesSubstring))
599         Вызывает Result.Add(Universe)
604 Возвращает Result
```

<a id="sym-866605"></a>

## FDMXEditorUtils::ParseAddress

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 607 · function

```
bool FDMXEditorUtils::ParseAddress(const FString & InputString,int32 & OutAddress)
```

AST · строки 607–647

```
610 Объявляет — static const TCHAR* ParamDelimiters[] = { TEXT("."), TEXT(":"), TEXT(";") };
617 Объявляет — TArray<FString> ValueStringArray;
618 Объявляет — constexpr bool bParseEmpty = false;
619 Вызывает InputString.ParseIntoArray(ValueStringArray, ParamDelimiters, 3, bParseEmpty)
621 Если (ValueStringArray.Num() == 2)
623   Если (LexTryParseString<int32>(OutAddress, *ValueStringArray[1]))
625     Возвращает true
630 Если (InputString.StartsWith(TEXT("Uni")) && InputString.Contains(TEXT("Ad")))
633   Объявляет — const FRegexPattern SequenceOfDigitsPattern(TEXT("^[^\\d]*(\\d+)[^\\d]*(\\d+)"));
634   Объявляет — FRegexMatcher Regex(SequenceOfDigitsPattern, *InputString);
635   Если (Regex.FindNext())
637     Объявляет — const FString AddressString = Regex.GetCaptureGroup(2);
638     Если (LexTryParseString<int32>(OutAddress, *AddressString))
640       Возвращает true
645 Записывает в OutAddress значение -1
646 Возвращает false
```

<a id="sym-866606"></a>

## FDMXEditorUtils::ParseFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 649 · function

```
bool FDMXEditorUtils::ParseFixtureID(const FString & InputString,int32 & OutFixtureID)
```

AST · строки 649–658

```
651 Если (LexTryParseString<int32>(OutFixtureID, *InputString))
653   Возвращает true
656 Записывает в OutFixtureID значение -1
657 Возвращает false
```

<a id="sym-866607"></a>

## FDMXEditorUtils::ParseFixtureIDs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXEditorUtils.cpp, строка 660 · function

```
TArray<int32> FDMXEditorUtils::ParseFixtureIDs(const FString & FixtureIDsString)
```

AST · строки 660–702

```
662 Объявляет — static const TCHAR* FixtureIDsDelimiter[] = { TEXT(",") };
666 Объявляет — TArray<FString> FixtureIDsStringArray;
668 Объявляет — TArray<int32> Result;
670 Объявляет — constexpr bool bCullEmpty = true;
671 Вызывает FixtureIDsString.ParseIntoArray(FixtureIDsStringArray, FixtureIDsDelimiter, 1, bCullEmpty)
672 Перебор — for (const FString& FixtureIDsSubstring : FixtureIDsStringArray)
674   Объявляет — static const TCHAR* FixtureIDRangeDelimiter[] = { TEXT("-") };
679   Объявляет — TArray<FString> FixtureIDRangeStringArray;
680   Вызывает FixtureIDsSubstring.ParseIntoArray(FixtureIDRangeStringArray, FixtureIDRangeDelimiter, 1, bCullEmpty)
682   Объявляет — int32 FixtureIDStart;
683   Объявляет — int32 FixtureIDEnd;
684   Объявляет — int32 FixtureID;
685   Если (FixtureIDRangeStringArray.Num() == 2 && LexTryParseString(FixtureIDStart, *FixtureIDRangeStringArray[0]) && LexTryParseString(FixtureIDEnd, *FixtureIDRangeStringArray[1]) && FixtureIDStart < FixtureIDEnd)
690     Цикл — for (FixtureID = FixtureIDStart; FixtureID <= FixtureIDEnd; FixtureID++)
692       Вызывает Result.Add(FixtureID)
695   Иначе
695     Если (LexTryParseString(FixtureID, *FixtureIDsSubstring))
697       Вызывает Result.Add(FixtureID)
701 Возвращает Result
```

<a id="sym-866608"></a>

## FDMXFixturePatchSharedData::FDMXFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 12 · function

```
FDMXFixturePatchSharedData::FDMXFixturePatchSharedData(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

AST · строки 12–16

```
13 Инициализирует — : DMXEditorPtr(InDMXEditorPtr)
15 Записывает в Selection значение NewObject<UDMXFixturePatchSharedDataSelection>(GetTransientPackage(), NAME_None, RF_Transactional)
```

<a id="sym-866609"></a>

## FDMXFixturePatchSharedData::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 18 · function

```
void FDMXFixturePatchSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Selection. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Collector.AddReferencedObject(Selection)
```

<a id="sym-866610"></a>

## FDMXFixturePatchSharedData::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 23 · function

```
void FDMXFixturePatchSharedData::PostUndo(bool bSuccess)
```

AST · строки 23–31

```
25 Вызывает check(Selection)
26 Вызывает Selection->SelectedFixturePatches.RemoveAll([](TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) { return !FixturePatch.IsValid(); })
30 Вызывает OnFixturePatchSelectionChanged.Broadcast()
```

<a id="sym-866611"></a>

## FDMXFixturePatchSharedData::PostUndo::__anoneafd7dc40102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 27 · function

```
FDMXFixturePatchSharedData::PostUndo::__anoneafd7dc40102(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает !FixturePatch.IsValid()
```

<a id="sym-866612"></a>

## FDMXFixturePatchSharedData::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 33 · function

```
void FDMXFixturePatchSharedData::PostRedo(bool bSuccess)
```

AST · строки 33–41

```
35 Вызывает check(Selection)
36 Вызывает Selection->SelectedFixturePatches.RemoveAll([](TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) { return !FixturePatch.IsValid(); })
40 Вызывает OnFixturePatchSelectionChanged.Broadcast()
```

<a id="sym-866613"></a>

## FDMXFixturePatchSharedData::PostRedo::__anoneafd7dc40202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 37 · function

```
FDMXFixturePatchSharedData::PostRedo::__anoneafd7dc40202(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает !FixturePatch.IsValid()
```

<a id="sym-866614"></a>

## FDMXFixturePatchSharedData::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 43 · function

```
void FDMXFixturePatchSharedData::SelectUniverse(int32 UniverseID)
```

AST · строки 43–55

```
45 Вызывает check(Selection)
46 Вызывает check(UniverseID >= 0)
48 Если (UniverseID == Selection->SelectedUniverse)
50   Завершает вызов без значения
53 Записывает в Selection->SelectedUniverse значение UniverseID
54 Вызывает OnUniverseSelectionChanged.Broadcast()
```

<a id="sym-866615"></a>

## FDMXFixturePatchSharedData::GetSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 57 · function

```
int32 FDMXFixturePatchSharedData::GetSelectedUniverse()
```

AST · строки 57–61

```
59 Вызывает check(Selection)
60 Возвращает Selection->SelectedUniverse
```

<a id="sym-866616"></a>

## FDMXFixturePatchSharedData::SelectFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 63 · function

```
void FDMXFixturePatchSharedData::SelectFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> Patch)
```

AST · строки 63–76

```
65 Вызывает check(Selection)
66 Если (Selection->SelectedFixturePatches.Num() == 1 && Selection->SelectedFixturePatches[0] == Patch)
69   Завершает вызов без значения
72 Вызывает Selection->Modify()
73 Вызывает Selection->SelectedFixturePatches.Reset()
74 Вызывает Selection->SelectedFixturePatches.Add(Patch)
75 Вызывает OnFixturePatchSelectionChanged.Broadcast()
```

<a id="sym-866617"></a>

## FDMXFixturePatchSharedData::AddFixturePatchToSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 78 · function

```
void FDMXFixturePatchSharedData::AddFixturePatchToSelection(TWeakObjectPtr<UDMXEntityFixturePatch> Patch)
```

AST · строки 78–87

```
80 Вызывает check(Selection)
81 Если (!Selection->SelectedFixturePatches.Contains(Patch))
83   Вызывает Selection->Modify()
84   Вызывает Selection->SelectedFixturePatches.Add(Patch)
85   Вызывает OnFixturePatchSelectionChanged.Broadcast()
```

<a id="sym-866618"></a>

## FDMXFixturePatchSharedData::SelectFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 89 · function

```
void FDMXFixturePatchSharedData::SelectFixturePatches(const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> & Patches)
```

AST · строки 89–109

```
91 Вызывает check(Selection)
92 Если (Selection->SelectedFixturePatches == Patches)
94   Завершает вызов без значения
98 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> UniquePatchesOnlyArray;
99 Вызывает UniquePatchesOnlyArray.Reserve(Patches.Num())
100 Перебор — for (TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch : Patches)
102   Вызывает UniquePatchesOnlyArray.AddUnique(FixturePatch)
105 Вызывает Selection->Modify()
106 Вызывает Selection->SelectedFixturePatches.Reset()
107 Записывает в Selection->SelectedFixturePatches значение UniquePatchesOnlyArray
108 Вызывает OnFixturePatchSelectionChanged.Broadcast()
```

<a id="sym-866619"></a>

## FDMXFixturePatchSharedData::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixturePatchSharedData.cpp, строка 111 · function

```
const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> & FDMXFixturePatchSharedData::GetSelectedFixturePatches() const
```

Границы Ctags · строки 111–115

```
113 Вызывает check(Selection)
114 Возвращает Selection->SelectedFixturePatches
```

<a id="sym-866620"></a>

## __anon5f583cb60111::FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED::FDMXScopedModeEditChangeChainProperty_DEPRECATED

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 23 · function

```
__anon5f583cb60111::FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED::FDMXScopedModeEditChangeChainProperty_DEPRECATED(UDMXEntityFixtureType * InFixtureType)
```

AST · строки 23–38

```
25 Вызывает check(InFixtureType)
27 Записывает в FixtureType значение InFixtureType
29 Объявляет — FProperty* ModesProperty = UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes));
30 Вызывает check(ModesProperty)
32 Объявляет — FEditPropertyChain PropertyChain;
33 Вызывает PropertyChain.AddHead(ModesProperty)
34 Вызывает PropertyChain.SetActivePropertyNode(ModesProperty)
36 Вызывает FixtureType->PreEditChange(PropertyChain)
37 Вызывает FixtureType->Modify()
```

<a id="sym-866621"></a>

## __anon5f583cb60111::FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED::~FDMXScopedModeEditChangeChainProperty_DEPRECATED

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 40 · function

```
__anon5f583cb60111::FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED::~FDMXScopedModeEditChangeChainProperty_DEPRECATED()
```

AST · строки 40–67

```
42 Если (FixtureType.IsValid())
44   Объявляет — FProperty* ModesProperty = UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes));
45   Вызывает check(ModesProperty)
47   Объявляет — FEditPropertyChain PropertyChain;
48   Вызывает PropertyChain.AddHead(ModesProperty)
49   Вызывает PropertyChain.SetActivePropertyNode(ModesProperty)
51   Объявляет — TMap<FString, int32> IndexMap;
52   Объявляет — TArray<UObject*> ObjectsBeingEdited = { FixtureType.Get() };
54   Объявляет — FPropertyChangedEvent PropertyChangedEvent(ModesProperty->GetOwnerProperty(), EPropertyChangeType::ArrayAdd, MakeArrayView(ObjectsBeingEdited));
55   Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
57   Вызывает IndexMap.Add(FString(ModesProperty->GetName()), FixtureType->Modes.Num() - 1)
59   Объявляет — TArray<TMap<FString, int32>> IndexPerObject;
60   Вызывает IndexPerObject.Add(IndexMap)
62   Вызывает PropertyChangedChainEvent.SetArrayIndexPerObject(IndexPerObject)
63   Записывает в PropertyChangedChainEvent.ObjectIteratorIndex значение 0
65   Вызывает FixtureType->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-866622"></a>

## FDMXFixtureTypeSharedData::FDMXFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 75 · function

```
FDMXFixtureTypeSharedData::FDMXFixtureTypeSharedData(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

AST · строки 75–78

```
77 Записывает в Selection значение NewObject<UDMXFixtureTypeSharedDataSelection>(GetTransientPackage(), NAME_None, RF_Transactional)
```

<a id="sym-866623"></a>

## FDMXFixtureTypeSharedData::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 80 · function

```
void FDMXFixtureTypeSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Selection. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Collector.AddReferencedObject(Selection)
```

<a id="sym-866624"></a>

## FDMXFixtureTypeSharedData::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 85 · function

```
void FDMXFixtureTypeSharedData::PostUndo(bool bSuccess)
```

AST · строки 85–93

```
87 Вызывает check(Selection)
88 Вызывает Selection->SelectedFixtureTypes.RemoveAll([](TWeakObjectPtr<UDMXEntityFixtureType> FixtureType) { return !FixtureType.IsValid(); })
92 Вызывает OnFixtureTypesSelected.Broadcast()
```

<a id="sym-866625"></a>

## FDMXFixtureTypeSharedData::PostUndo::__anon5f583cb60202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 89 · function

```
FDMXFixtureTypeSharedData::PostUndo::__anon5f583cb60202(TWeakObjectPtr<UDMXEntityFixtureType> FixtureType)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает !FixtureType.IsValid()
```

<a id="sym-866626"></a>

## FDMXFixtureTypeSharedData::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 95 · function

```
void FDMXFixtureTypeSharedData::PostRedo(bool bSuccess)
```

AST · строки 95–103

```
97 Вызывает check(Selection)
98 Вызывает Selection->SelectedFixtureTypes.RemoveAll([](TWeakObjectPtr<UDMXEntityFixtureType> FixtureType) { return !FixtureType.IsValid(); })
102 Вызывает OnFixtureTypesSelected.Broadcast()
```

<a id="sym-866627"></a>

## FDMXFixtureTypeSharedData::PostRedo::__anon5f583cb60302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 99 · function

```
FDMXFixtureTypeSharedData::PostRedo::__anon5f583cb60302(TWeakObjectPtr<UDMXEntityFixtureType> FixtureType)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — []
100 Возвращает !FixtureType.IsValid()
```

<a id="sym-866628"></a>

## FDMXFixtureTypeSharedData::SelectFixtureTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 105 · function

```
void FDMXFixtureTypeSharedData::SelectFixtureTypes(const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> & InFixtureTypes)
```

AST · строки 105–128

```
107 Вызывает check(Selection)
108 Если (Selection->SelectedFixtureTypes != InFixtureTypes)
111   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> UniqueFixtureTypesOnlyArray;
112   Вызывает UniqueFixtureTypesOnlyArray.Reserve(InFixtureTypes.Num())
113   Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> FixtureType : InFixtureTypes)
115     Вызывает UniqueFixtureTypesOnlyArray.AddUnique(FixtureType)
118   Вызывает Selection->Modify()
119   Записывает в Selection->SelectedFixtureTypes значение UniqueFixtureTypesOnlyArray
122   Вызывает Selection->SelectedModeIndices.Reset()
123   Вызывает Selection->SelectedFunctionIndices.Reset()
124   Записывает в Selection->bFixtureMatrixSelected значение false
126   Вызывает OnFixtureTypesSelected.Broadcast()
```

<a id="sym-866629"></a>

## FDMXFixtureTypeSharedData::SelectModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 130 · function

```
void FDMXFixtureTypeSharedData::SelectModes(const TArray<int32> & InModeIndices)
```

AST · строки 130–144

```
132 Вызывает check(Selection)
133 Если (Selection->SelectedModeIndices != InModeIndices)
135   Вызывает Selection->Modify()
136   Записывает в Selection->SelectedModeIndices значение InModeIndices
139   Вызывает Selection->SelectedFunctionIndices.Reset()
140   Записывает в Selection->bFixtureMatrixSelected значение false
142   Вызывает OnModesSelected.Broadcast()
```

<a id="sym-866630"></a>

## FDMXFixtureTypeSharedData::SetFunctionAndMatrixSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 146 · function

```
void FDMXFixtureTypeSharedData::SetFunctionAndMatrixSelection(const TArray<int32> & InFunctionIndices,bool bMatrixSelected)
```

AST · строки 146–160

```
148 Вызывает check(Selection)
149 Если (Selection->SelectedFunctionIndices != InFunctionIndices || Selection->bFixtureMatrixSelected != bMatrixSelected)
152   Вызывает Selection->Modify()
154   Записывает в Selection->SelectedFunctionIndices значение InFunctionIndices
155   Записывает в Selection->bFixtureMatrixSelected значение bMatrixSelected
157   Вызывает OnFunctionsSelected.Broadcast()
158   Вызывает OnMatrixSelectionChanged.Broadcast()
```

<a id="sym-866631"></a>

## FDMXFixtureTypeSharedData::CanCopyModesToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 162 · function

```
bool FDMXFixtureTypeSharedData::CanCopyModesToClipboard() const
```

AST · строки 162–184

```
164 Вызывает check(Selection)
165 Если (Selection->SelectedModeIndices.Num() == 0)
167   Возвращает false
169 Иначе
169   Если (Selection->SelectedFixtureTypes.Num() == 1)
171     Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
173       Перебор — for (int32 ModeIndex : Selection->SelectedModeIndices)
175         Если (!FixtureType->Modes.IsValidIndex(Selection->SelectedModeIndices[0]))
177           Возвращает false
183 Возвращает true
```

<a id="sym-866632"></a>

## FDMXFixtureTypeSharedData::CopyModesToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 186 · function

```
void FDMXFixtureTypeSharedData::CopyModesToClipboard()
```

AST · строки 186–212

```
188 Вызывает check(Selection)
189 Если (ensureMsgf(CanCopyModesToClipboard(), TEXT("Cannot copy Modes to clipboard. Please test first with FDMXFixtureTypeSharedData::CanCopyModesToClipboard.")))
191   Вызывает ModesClipboard.Reset()
193   Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> WeakFixtureType : Selection->SelectedFixtureTypes)
195     Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
197       Перебор — for (const int32 ModeIndex : Selection->SelectedModeIndices)
199         Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
200         Если (FixtureType->Modes.IsValidIndex(ModeIndex))
202           Объявляет — const TOptional<FString> CopyStr = FDMXRuntimeUtils::SerializeStructToString<FDMXFixtureMode>(Mode);
203           Если (CopyStr.IsSet())
205             Вызывает ModesClipboard.Add(CopyStr.GetValue())
```

<a id="sym-866633"></a>

## FDMXFixtureTypeSharedData::CanPasteModesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 214 · function

```
bool FDMXFixtureTypeSharedData::CanPasteModesFromClipboard() const
```

AST · строки 214–226

```
216 Вызывает check(Selection)
217 Если (Selection->SelectedFixtureTypes.Num() == 1 && ModesClipboard.Num() > 0)
219   Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
221     Возвращает true
225 Возвращает true
```

<a id="sym-866634"></a>

## FDMXFixtureTypeSharedData::PasteModesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 228 · function

```
void FDMXFixtureTypeSharedData::PasteModesFromClipboard(TArray<int32> & OutNewlyAddedModeIndices)
```

AST · строки 228–296

```
230 Вызывает check(Selection)
231 Если (ensureMsgf(CanPasteModesFromClipboard(), TEXT("Cannot paste Modes from clipboard. Please test first with FDMXFixtureTypeSharedData::CanPasteModesFromClipboard.")))
233   Если (Selection->SelectedFixtureTypes.Num() == 1)
235     Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
237       Объявляет — const FText TransactionText = FText::Format(LOCTEXT("PasteModesTransaction", "Paste Fixture {0}|plural(one=Mode, other=Modes)"), GetSelectedModeIndices().Num());
238       Объявляет — const FScopedTransaction PasteModesTransaction(TransactionText);
240       Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes)))
242       Объявляет — int32 NumPastedElements = 0;
243       Цикл — for (int32 ClipboardIndex = 0; ClipboardIndex < ModesClipboard.Num(); ClipboardIndex++)
245         Объявляет — const FString& ClipboardString = ModesClipboard[ClipboardIndex];
247         Объявляет — const int32 PasteOntoIndex = [FixtureType, &ClipboardIndex, this]() { if (Selection->SelectedModeIndices.IsValidIndex(ClipboardIndex)) { return Selection->SelectedModeIndices[ClipboardIndex]; } else if (Selection->SelectedModeIndices.Num() > 0) { return Selection->SelectedModeIndices.Last(); } else { return FixtureType->Modes.Num() - 1; } }();
263         Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
264         Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ClipboardString);
265         Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
267         Если (RootJsonObject.IsValid())
269           Объявляет — FDMXFixtureMode ModeFromClipboard;
270           Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FDMXFixtureMode::StaticStruct(), &ModeFromClipboard, 0, 0))
272             Объявляет — int32 IndexOfNewlyAddedMode = PasteOntoIndex + 1 + NumPastedElements;
273             Если (FixtureType->Modes.IsValidIndex(IndexOfNewlyAddedMode))
275               Записывает в IndexOfNewlyAddedMode значение FixtureType->Modes.Insert(ModeFromClipboard, IndexOfNewlyAddedMode)
277             Иначе
279               Записывает в IndexOfNewlyAddedMode значение FixtureType->Modes.Add(ModeFromClipboard)
281             Вызывает OutNewlyAddedModeIndices.Add(IndexOfNewlyAddedMode)
284             Объявляет — FString UnusedString;
285             Вызывает FixtureType->SetModeName(IndexOfNewlyAddedMode, ModeFromClipboard.ModeName, UnusedString)
287             Операция — NumPastedElements++
292       Вызывает FixtureType->PostEditChange()
```

<a id="sym-866635"></a>

## FDMXFixtureTypeSharedData::PasteModesFromClipboard::__anon5f583cb60402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 248 · function

```
FDMXFixtureTypeSharedData::PasteModesFromClipboard::__anon5f583cb60402()
```

Лямбда AST · строки 248–261

```
247 Захват лямбды — [FixtureType, &ClipboardIndex, this]
249 Если (Selection->SelectedModeIndices.IsValidIndex(ClipboardIndex))
251   Возвращает Selection->SelectedModeIndices[ClipboardIndex]
253 Иначе
253   Если (Selection->SelectedModeIndices.Num() > 0)
255     Возвращает Selection->SelectedModeIndices.Last()
257   Иначе
259     Возвращает FixtureType->Modes.Num() - 1
```

<a id="sym-866636"></a>

## FDMXFixtureTypeSharedData::CanCopyFunctionsToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 298 · function

```
bool FDMXFixtureTypeSharedData::CanCopyFunctionsToClipboard() const
```

AST · строки 298–325

```
300 Вызывает check(Selection)
301 Если (Selection->SelectedFunctionIndices.Num() == 0 || Selection->bFixtureMatrixSelected)
303   Возвращает false
305 Иначе
305   Если (Selection->SelectedFixtureTypes.Num() == 1 && Selection->SelectedModeIndices.Num() == 1)
307     Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
309       Если (FixtureType->Modes.IsValidIndex(Selection->SelectedModeIndices[0]))
311         Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[Selection->SelectedModeIndices[0]];
313         Перебор — for (const int32 FunctionIndex : Selection->SelectedFunctionIndices)
315           Если (!Mode.Functions.IsValidIndex(FunctionIndex))
317             Возвращает false
324 Возвращает true
```

<a id="sym-866637"></a>

## FDMXFixtureTypeSharedData::CopyFunctionsToClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 327 · function

```
void FDMXFixtureTypeSharedData::CopyFunctionsToClipboard()
```

AST · строки 327–367

```
329 Вызывает check(Selection)
330 Если (ensureMsgf(CanCopyFunctionsToClipboard(), TEXT("Cannot copy Functions to clipboard. Please test first with FDMXFixtureTypeSharedData::CopyFunctionsToClipboard.")))
332   Вызывает FunctionsClipboard.Reset()
334   Если (Selection->SelectedFixtureTypes.Num() == 1 && Selection->SelectedModeIndices.Num() == 1)
336     Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
338       Если (FixtureType->Modes.IsValidIndex(Selection->SelectedModeIndices[0]))
340         Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[Selection->SelectedModeIndices[0]];
343         Вызывает Selection->SelectedFunctionIndices.Sort([Mode](const int32 FunctionIndexA, const int32 FunctionIndexB) { if (Mode.Functions.IsValidIndex(FunctionIndexA) && Mode.Functions.IsValidIndex(FunctionIndexB)) { return Mode.Functions[FunctionIndexA].Channel <= Mode.Functions[FunctionIndexB].Channel; } return false; })
352         Перебор — for (const int32 FunctionIndex : Selection->SelectedFunctionIndices)
354           Если (Mode.Functions.IsValidIndex(FunctionIndex))
356             Объявляет — const TOptional<FString> CopyStr = FDMXRuntimeUtils::SerializeStructToString<FDMXFixtureFunction>(Mode.Functions[FunctionIndex]);
357             Если (CopyStr.IsSet())
359               Вызывает FunctionsClipboard.Add(CopyStr.GetValue())
```

<a id="sym-866638"></a>

## FDMXFixtureTypeSharedData::CopyFunctionsToClipboard::__anon5f583cb60502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 344 · function

```
FDMXFixtureTypeSharedData::CopyFunctionsToClipboard::__anon5f583cb60502(const int32 FunctionIndexA, const int32 FunctionIndexB)
```

Лямбда AST · строки 344–350

```
343 Захват лямбды — [Mode]
345 Если (Mode.Functions.IsValidIndex(FunctionIndexA) && Mode.Functions.IsValidIndex(FunctionIndexB))
347   Возвращает Mode.Functions[FunctionIndexA].Channel <= Mode.Functions[FunctionIndexB].Channel
349 Возвращает false
```

<a id="sym-866639"></a>

## FDMXFixtureTypeSharedData::CanPasteFunctionsFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 369 · function

```
bool FDMXFixtureTypeSharedData::CanPasteFunctionsFromClipboard() const
```

AST · строки 369–384

```
371 Вызывает check(Selection)
372 Если (Selection->SelectedFixtureTypes.Num() == 1 && Selection->SelectedModeIndices.Num() == 1 && ModesClipboard.Num() > 0)
374   Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
376     Если (FixtureType->Modes.IsValidIndex(Selection->SelectedModeIndices[0]))
378       Возвращает true
383 Возвращает true
```

<a id="sym-866640"></a>

## FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 386 · function

```
void FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard(TArray<int32> & OutNewlyAddedFunctionIndices)
```

AST · строки 386–467

```
388 Вызывает check(Selection)
389 Если (ensureMsgf(CanPasteFunctionsFromClipboard(), TEXT("Cannot paste Functions from clipboard. Please test first with FDMXFixtureTypeSharedData::CanPasteFunctionsFromClipboard.")))
391   Если (Selection->SelectedFixtureTypes.Num() == 1 && Selection->SelectedModeIndices.Num() == 1)
393     Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
395       Объявляет — const int32 SelectedModeIndex = Selection->SelectedModeIndices[0];
396       Если (FixtureType->Modes.IsValidIndex(SelectedModeIndex))
398         Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[SelectedModeIndex];
401         Вызывает Selection->SelectedFunctionIndices.Sort([Mode](const int32 FunctionIndexA, const int32 FunctionIndexB) { if (Mode.Functions.IsValidIndex(FunctionIndexA) && Mode.Functions.IsValidIndex(FunctionIndexB)) { return Mode.Functions[FunctionIndexA].Channel <= Mode.Functions[FunctionIndexB].Channel; } return false; })
410         Объявляет — const FText TransactionText = FText::Format(LOCTEXT("PasteModesTransaction", "Paste Fixture {0}|plural(one=Mode, other=Modes)"), GetSelectedModeIndices().Num());
411         Объявляет — const FScopedTransaction PasteModesTransaction(TransactionText);
413         Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions)))
415         Объявляет — int32 NumPastedElements = 0;
416         Цикл — for (int32 ClipboardIndex = 0; ClipboardIndex < FunctionsClipboard.Num(); ClipboardIndex++)
418           Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
419           Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FunctionsClipboard[ClipboardIndex]);
420           Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
422           Если (RootJsonObject.IsValid())
424             Объявляет — FDMXFixtureFunction FunctionFromClipboard;
425             Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FDMXFixtureFunction::StaticStruct(), &FunctionFromClipboard, 0, 0))
428               Объявляет — const int32 PasteOntoIndex = [Mode, ClipboardIndex, this]() { if (Selection->SelectedFunctionIndices.IsValidIndex(ClipboardIndex)) { return Selection->SelectedFunctionIndices[ClipboardIndex]; } else if (Selection->SelectedFunctionIndices.Num() > 0) { return Selection->SelectedFunctionIndices.Last(); } else { // Paste at the end of the Functions array return Mode.Functions.Num() - 1; } }();
445               Объявляет — FDMXFixtureFunction NewFunction = FunctionFromClipboard;
448               Объявляет — const int32 DesiredIndex = PasteOntoIndex + 1 + NumPastedElements;
449               Объявляет — const int32 ResultingIndex = FixtureType->InsertFunction(SelectedModeIndex, DesiredIndex, NewFunction);
450               Вызывает OutNewlyAddedFunctionIndices.Add(ResultingIndex)
452               Операция — NumPastedElements++
457         Если (NumPastedElements > 0)
459           Вызывает FixtureType->UpdateChannelSpan(SelectedModeIndex)
462         Вызывает FixtureType->PostEditChange()
```

<a id="sym-866641"></a>

## FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard::__anon5f583cb60602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 402 · function

```
FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard::__anon5f583cb60602(const int32 FunctionIndexA, const int32 FunctionIndexB)
```

Лямбда AST · строки 402–408

```
401 Захват лямбды — [Mode]
403 Если (Mode.Functions.IsValidIndex(FunctionIndexA) && Mode.Functions.IsValidIndex(FunctionIndexB))
405   Возвращает Mode.Functions[FunctionIndexA].Channel <= Mode.Functions[FunctionIndexB].Channel
407 Возвращает false
```

<a id="sym-866642"></a>

## FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard::__anon5f583cb60702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 429 · function

```
FDMXFixtureTypeSharedData::PasteFunctionsFromClipboard::__anon5f583cb60702()
```

Лямбда AST · строки 429–443

```
428 Захват лямбды — [Mode, ClipboardIndex, this]
430 Если (Selection->SelectedFunctionIndices.IsValidIndex(ClipboardIndex))
432   Возвращает Selection->SelectedFunctionIndices[ClipboardIndex]
434 Иначе
434   Если (Selection->SelectedFunctionIndices.Num() > 0)
436     Возвращает Selection->SelectedFunctionIndices.Last()
438   Иначе
441     Возвращает Mode.Functions.Num() - 1
```

<a id="sym-866643"></a>

## FDMXFixtureTypeSharedData::SelectFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 469 · function

```
void FDMXFixtureTypeSharedData::SelectFunctions(const TArray<int32> & InFunctionIndices)
```

AST · строки 469–479

```
472 Вызывает check(Selection)
473 Если (Selection->SelectedFunctionIndices != InFunctionIndices)
475   Вызывает Selection->Modify()
476   Записывает в Selection->SelectedFunctionIndices значение InFunctionIndices
477   Вызывает OnFunctionsSelected.Broadcast()
```

<a id="sym-866644"></a>

## FDMXFixtureTypeSharedData::GetSelectedFixtureTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 482 · function

```
const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> & FDMXFixtureTypeSharedData::GetSelectedFixtureTypes() const
```

Границы Ctags · строки 482–486

```
484 Вызывает check(Selection)
485 Возвращает Selection->SelectedFixtureTypes
```

<a id="sym-866645"></a>

## FDMXFixtureTypeSharedData::GetSelectedModeIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 488 · function

```
const TArray<int32> & FDMXFixtureTypeSharedData::GetSelectedModeIndices() const
```

Границы Ctags · строки 488–492

```
490 Вызывает check(Selection)
491 Возвращает Selection->SelectedModeIndices
```

<a id="sym-866646"></a>

## FDMXFixtureTypeSharedData::GetSelectedFunctionIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 494 · function

```
const TArray<int32> & FDMXFixtureTypeSharedData::GetSelectedFunctionIndices() const
```

Границы Ctags · строки 494–498

```
496 Вызывает check(Selection)
497 Возвращает Selection->SelectedFunctionIndices
```

<a id="sym-866647"></a>

## FDMXFixtureTypeSharedData::IsFixtureMatrixSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 500 · function

```
bool FDMXFixtureTypeSharedData::IsFixtureMatrixSelected() const
```

AST · строки 500–504

```
502 Вызывает check(Selection)
503 Возвращает Selection->bFixtureMatrixSelected
```

<a id="sym-866648"></a>

## FDMXFixtureTypeSharedData::CanAddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 506 · function

```
bool FDMXFixtureTypeSharedData::CanAddMode() const
```

AST · строки 506–511

```
509 Вызывает check(Selection)
510 Возвращает Selection->SelectedFixtureTypes.Num() == 1
```

<a id="sym-866649"></a>

## FDMXFixtureTypeSharedData::AddMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 513 · function

```
void FDMXFixtureTypeSharedData::AddMode()
```

AST с фрагментами · строки 513–546

```
517 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bCanAddMode = CanAddMode();
519 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ensureMsgf(bCanAddMode, TEXT("Call to FDMXFixtureTypeSharedData::AddMode when no mode can be added")))
523 Вызывает check(Selection)
524 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& FixtureType : Selection->SelectedFixtureTypes)
526   Если (!FixtureType.IsValid())
528     Переходит к следующей итерации — continue;
531   Объявляет — FDMXFixtureMode NewMode;
534   Объявляет — TSet<FString> ModeNames;
535   Перебор — for (const FDMXFixtureMode& Mode : FixtureType->Modes)
537     Вызывает ModeNames.Add(Mode.ModeName)
539   Записывает в NewMode.ModeName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(ModeNames, LOCTEXT("DefaultModeName", "Mode").ToString())
541   Объявляет — const FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED ScopedChange(FixtureType.Get());
543   Вызывает FixtureType->Modes.Add(NewMode)
```

<a id="sym-866650"></a>

## FDMXFixtureTypeSharedData::DuplicateModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 548 · function

```
void FDMXFixtureTypeSharedData::DuplicateModes(const TArray<int32> & ModeÎndiciesToDuplicate)
```

AST · строки 548–585

```
551 Вызывает check(Selection)
552 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
554   Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
556     Перебор — for (int32 ModeIndex : ModeÎndiciesToDuplicate)
558       Если (FixtureType->Modes.IsValidIndex(ModeIndex))
561         Объявляет — FDMXFixtureMode NewMode = FixtureType->Modes[ModeIndex];
564         Объявляет — TSet<FString> ModeNames;
565         Перебор — for (const FDMXFixtureMode& Mode : FixtureType->Modes)
567           Вызывает ModeNames.Add(Mode.ModeName)
569         Записывает в NewMode.ModeName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(ModeNames, NewMode.ModeName)
571         Объявляет — const FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED ScopedChange(FixtureType);
573         Если (FixtureType->Modes.IsValidIndex(ModeIndex + 1))
575           Вызывает FixtureType->Modes.Insert(NewMode, ModeIndex + 1)
577         Иначе
579           Вызывает FixtureType->Modes.Add(NewMode)
```

<a id="sym-866651"></a>

## FDMXFixtureTypeSharedData::DeleteModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 587 · function

```
void FDMXFixtureTypeSharedData::DeleteModes(const TArray<int32> & ModeIndicesToDelete)
```

AST · строки 587–609

```
590 Вызывает check(Selection)
591 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
593   Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
595     Перебор — for (int32 ModeIndex : ModeIndicesToDelete)
597       Если (FixtureType->Modes.IsValidIndex(ModeIndex))
600         Объявляет — const FScopedTransaction Transaction = FScopedTransaction(LOCTEXT("DeleteModeTransaction", "Delete Fixture Type Mode"));
602         Объявляет — const FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED ScopedChange(FixtureType);
604         Вызывает FixtureType->Modes.RemoveAt(ModeIndex)
```

<a id="sym-866652"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 611 · function

```
void FDMXFixtureTypeSharedData::PasteClipboardToModes(const TArray<int32> & ModeIndices)
```

AST · строки 611–669

```
615 Цикл — for (int32 PasteOntoElementIndex = 0; PasteOntoElementIndex < ModeIndices.Num(); PasteOntoElementIndex++)
617   Объявляет — const int32 PasteOntoIndex = ModeIndices[PasteOntoElementIndex];
619   Объявляет — const FString& ClipboardString = [PasteOntoElementIndex, this]() { if (ModesClipboard.IsValidIndex(PasteOntoElementIndex)) { return ModesClipboard[PasteOntoElementIndex]; } else if (ModesClipboard.Num() > 0) { return ModesClipboard.Last(); } return FString(); }();
633   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
634   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ClipboardString);
635   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
637   Если (RootJsonObject.IsValid())
639     Объявляет — FDMXFixtureMode ModeFromClipboard;
640     Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FDMXFixtureMode::StaticStruct(), &ModeFromClipboard, 0, 0))
642       Вызывает check(Selection)
643       Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
645         Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
647           Если (FixtureType->Modes.IsValidIndex(PasteOntoIndex))
649             Объявляет — FDMXFixtureMode& PasteOntoMode = FixtureType->Modes[PasteOntoIndex];
651             Объявляет — FString OldModeName = PasteOntoMode.ModeName;
653             Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes)))
654             Объявляет — const FScopedTransaction Transaction = FScopedTransaction(LOCTEXT("PasteModeTransaction", "Paste Fixture Type Mode"));
655             Вызывает FixtureType->Modify()
657             Записывает в PasteOntoMode значение ModeFromClipboard
660             Записывает в PasteOntoMode.ModeName значение OldModeName
662             Вызывает FixtureType->PostEditChange()
```

<a id="sym-866653"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToModes::__anon5f583cb60802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 620 · function

```
FDMXFixtureTypeSharedData::PasteClipboardToModes::__anon5f583cb60802()
```

Лямбда AST · строки 620–631

```
619 Захват лямбды — [PasteOntoElementIndex, this]
621 Если (ModesClipboard.IsValidIndex(PasteOntoElementIndex))
623   Возвращает ModesClipboard[PasteOntoElementIndex]
625 Иначе
625   Если (ModesClipboard.Num() > 0)
627     Возвращает ModesClipboard.Last()
630 Возвращает FString()
```

<a id="sym-866654"></a>

## FDMXFixtureTypeSharedData::CanAddFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 671 · function

```
bool FDMXFixtureTypeSharedData::CanAddFunction() const
```

AST · строки 671–676

```
674 Вызывает check(Selection)
675 Возвращает Selection->SelectedModeIndices.Num() == 1
```

<a id="sym-866655"></a>

## FDMXFixtureTypeSharedData::AddFunctionToSelectedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 678 · function

```
void FDMXFixtureTypeSharedData::AddFunctionToSelectedMode()
```

AST с фрагментами · строки 678–720

```
682 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bCanAddFunction = CanAddFunction();
684 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ensureMsgf(bCanAddFunction, TEXT("Call to FDMXFixtureTypeSharedData::AddFunctionToSelectedMode, when no function can be added")))
688 Вызывает check(Selection)
689 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
691   Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
693     Объявляет — const FScopedTransaction AddFunctionTransaction = FScopedTransaction(LOCTEXT("AddFunctionTransaction", "Add Fixture Type Function"));
695     Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes)))
696     Вызывает FixtureType->Modify()
698     Объявляет — int32 ModeIndex = Selection->SelectedModeIndices[0];
699     Если (FixtureType->Modes.IsValidIndex(ModeIndex))
701       Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
704       Объявляет — TSet<FString> FunctionNames;
705       Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
707         Вызывает FunctionNames.Add(Function.FunctionName)
709       Объявляет — FDMXFixtureFunction NewFunction;
710       Записывает в NewFunction.FunctionName значение FDMXRuntimeUtils::GenerateUniqueNameFromExisting(FunctionNames, LOCTEXT("DMXFixtureTypeSharedData.DefaultFunctionName", "Function").ToString())
712       Вызывает Mode.Functions.Add(NewFunction)
713       Вызывает FixtureType->UpdateChannelSpan(ModeIndex)
716     Вызывает FixtureType->PostEditChange()
```

<a id="sym-866656"></a>

## FDMXFixtureTypeSharedData::DuplicateFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 722 · function

```
void FDMXFixtureTypeSharedData::DuplicateFunctions(const TArray<int32> & FunctionIndicesToDuplicate)
```

AST · строки 722–759

```
725 Вызывает check(Selection)
726 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
728   Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
730     Перебор — for (int32 ModeIndex : Selection->SelectedModeIndices)
732       Если (FixtureType->Modes.IsValidIndex(ModeIndex))
734         Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
737         Объявляет — const FScopedTransaction Transaction = FScopedTransaction(LOCTEXT("DuplicatFunctionTransaction", "Duplicate Fixture Type Function"));
739         Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes)))
740         Вызывает FixtureType->Modify()
742         Объявляет — int32 NumDuplicates = 0;
743         Перебор — for (int32 FunctionIndex : FunctionIndicesToDuplicate)
745           Объявляет — const TArray<int32> DuplicateAtIndices({ FunctionIndex + NumDuplicates });
746           Объявляет — TArray<int32> NewlyAddedFunctionIndices;
747           Вызывает FixtureType->DuplicateFunctions(ModeIndex, DuplicateAtIndices, NewlyAddedFunctionIndices)
749           Операция — NumDuplicates++
752         Вызывает FixtureType->UpdateChannelSpan(ModeIndex)
754         Вызывает FixtureType->PostEditChange()
```

<a id="sym-866657"></a>

## FDMXFixtureTypeSharedData::DeleteFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 761 · function

```
void FDMXFixtureTypeSharedData::DeleteFunctions(const TArray<int32> & FunctionIndicesToDelete)
```

AST · строки 761–806

```
764 Вызывает check(Selection)
765 Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
767   Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
769     Перебор — for (int32 ModeIndex : Selection->SelectedModeIndices)
771       Если (FixtureType->Modes.IsValidIndex(ModeIndex))
773         Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
775         Объявляет — const FScopedTransaction Transaction = FScopedTransaction(LOCTEXT("DeleteFunctionsTransaction", "Deleted Fixture Type Functions"));
778         Объявляет — FArrayProperty* ModesProperty = FindFProperty<FArrayProperty>(UDMXEntityFixtureType::StaticClass(), GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes));
779         Объявляет — FArrayProperty* FunctionsProperty = FindFProperty<FArrayProperty>(FDMXFixtureMode::StaticStruct(), GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions));
780         Объявляет — FEditPropertyChain PropertyChain;
781         Вызывает PropertyChain.AddHead(ModesProperty)
782         Вызывает PropertyChain.AddTail(FunctionsProperty)
783         Вызывает PropertyChain.SetActiveMemberPropertyNode(ModesProperty)
784         Вызывает PropertyChain.SetActivePropertyNode(FunctionsProperty)
786         Вызывает FixtureType->PreEditChange(FunctionsProperty)
787         Вызывает FixtureType->Modify()
789         Перебор — for (const int32 FunctionIndex : FunctionIndicesToDelete)
791           Если (Mode.Functions.IsValidIndex(FunctionIndex))
793             Объявляет — const TArray<int32> RemoveAtIndices({ FunctionIndex });
794             Вызывает FixtureType->RemoveFunctions(ModeIndex, RemoveAtIndices)
798         Объявляет — FPropertyChangedEvent PropertyChangedEvent(FunctionsProperty, EPropertyChangeType::ArrayRemove);
799         Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
801         Вызывает FixtureType->PostEditChangeChainProperty(PropertyChangedChainEvent)
```

<a id="sym-866658"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToFunctions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 808 · function

```
void FDMXFixtureTypeSharedData::PasteClipboardToFunctions(const TArray<int32> & FunctionIndices)
```

AST · строки 808–875

```
812 Цикл — for (int32 PasteOntoElementIndex = 0; PasteOntoElementIndex < FunctionIndices.Num(); PasteOntoElementIndex++)
814   Объявляет — const int32 PasteOntoIndex = FunctionIndices[PasteOntoElementIndex];
816   Объявляет — const FString& ClipboardString = [PasteOntoElementIndex, this]() { if (FunctionsClipboard.IsValidIndex(PasteOntoElementIndex)) { return FunctionsClipboard[PasteOntoElementIndex]; } else if (FunctionsClipboard.Num() > 0) { return FunctionsClipboard.Last(); } return FString(); }();
830   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
831   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ClipboardString);
832   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
834   Если (RootJsonObject.IsValid())
836     Объявляет — FDMXFixtureFunction FunctionFromClipboard;
837     Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FDMXFixtureFunction::StaticStruct(), &FunctionFromClipboard, 0, 0))
839       Вызывает check(Selection)
840       Перебор — for (const TWeakObjectPtr<UDMXEntityFixtureType>& WeakFixtureType : Selection->SelectedFixtureTypes)
842         Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
844           Объявляет — const FScopedTransaction ModeNameTransaction = FScopedTransaction(LOCTEXT("PasteModeTransaction", "Paste Fixture Type Mode"));
846           Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(UDMXEntityFixtureType, Modes)))
847           Вызывает FixtureType->Modify()
849           Перебор — for (int32 ModeIndex : Selection->SelectedModeIndices)
851             Если (FixtureType->Modes.IsValidIndex(ModeIndex))
853               Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
855               Если (Mode.Functions.IsValidIndex(PasteOntoIndex))
857                 Объявляет — FDMXFixtureFunction& PasteOntoFunction = Mode.Functions[PasteOntoIndex];
859                 Объявляет — FString OldFunctionName = PasteOntoFunction.FunctionName;
861                 Записывает в PasteOntoFunction значение FunctionFromClipboard
864                 Записывает в PasteOntoFunction.FunctionName значение OldFunctionName
869           Вызывает FixtureType->PostEditChange()
```

<a id="sym-866659"></a>

## FDMXFixtureTypeSharedData::PasteClipboardToFunctions::__anon5f583cb60902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 817 · function

```
FDMXFixtureTypeSharedData::PasteClipboardToFunctions::__anon5f583cb60902()
```

Лямбда AST · строки 817–828

```
816 Захват лямбды — [PasteOntoElementIndex, this]
818 Если (FunctionsClipboard.IsValidIndex(PasteOntoElementIndex))
820   Возвращает FunctionsClipboard[PasteOntoElementIndex]
822 Иначе
822   Если (FunctionsClipboard.Num() > 0)
824     Возвращает FunctionsClipboard.Last()
827 Возвращает FString()
```

<a id="sym-866660"></a>

## FDMXFixtureTypeSharedData::CanAddCellAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 877 · function

```
bool FDMXFixtureTypeSharedData::CanAddCellAttribute() const
```

AST · строки 877–884

```
880 Вызывает check(Selection)
881 Возвращает Selection->SelectedFixtureTypes.Num() == 1 && Selection->SelectedModeIndices.Num() == 1
```

<a id="sym-866661"></a>

## FDMXFixtureTypeSharedData::AddCellAttributeToSelectedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXFixtureTypeSharedData.cpp, строка 886 · function

```
void FDMXFixtureTypeSharedData::AddCellAttributeToSelectedMode()
```

AST с фрагментами · строки 886–917

```
890 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bCanAddCellAttribute = CanAddCellAttribute();
892 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ensureMsgf(bCanAddCellAttribute, TEXT("Call to FDMXFixtureTypeSharedData::AddCellAttributeToSelectedMode, when no Cell Attribute can be added.")))
896 Вызывает check(Selection)
897 Если (UDMXEntityFixtureType* FixtureType = Selection->SelectedFixtureTypes[0].Get())
899   Объявляет — const int32 SelectedModeIndex = Selection->SelectedModeIndices[0];
900   Если (FixtureType->Modes.IsValidIndex(SelectedModeIndex) && FixtureType->Modes[SelectedModeIndex].bFixtureMatrixEnabled)
902     Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[Selection->SelectedModeIndices[0]];
904     Объявляет — FDMXFixtureCellAttribute NewAttribute;
905     Объявляет — TArray<FName> AvailableAttributes = FDMXAttributeName::GetPredefinedValues();
906     Записывает в NewAttribute.Attribute значение AvailableAttributes.Num() > 0 ? FDMXAttributeName(AvailableAttributes[0]) : FDMXAttributeName()
908     Объявляет — const FDMXFixtureTypeSharedDataDetails::FDMXScopedModeEditChangeChainProperty_DEPRECATED ScopedChange(FixtureType);
910     Вызывает Mode.FixtureMatrixConfig.CellAttributes.Add(NewAttribute)
913     Вызывает FixtureType->UpdateChannelSpan(SelectedModeIndex)
```

<a id="sym-866662"></a>

## FDMXPIEManager::FDMXPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPIEManager.cpp, строка 9 · function

```
FDMXPIEManager::FDMXPIEManager()
```

AST · строки 9–13

```
11 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FDMXPIEManager::OnBeginPIE)
12 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FDMXPIEManager::OnEndPIE)
```

<a id="sym-866663"></a>

## FDMXPIEManager::~FDMXPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPIEManager.cpp, строка 15 · function

```
FDMXPIEManager::~FDMXPIEManager()
```

AST · строки 15–19

```
17 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
18 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-866664"></a>

## FDMXPIEManager::OnBeginPIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPIEManager.cpp, строка 21 · function

```
void FDMXPIEManager::OnBeginPIE(const bool bIsSimulating)
```

Передаёт управление UDMXSubsystem::ClearDMXBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UDMXSubsystem::ClearDMXBuffers()
```

<a id="sym-866665"></a>

## FDMXPIEManager::OnEndPIE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPIEManager.cpp, строка 26 · function

```
void FDMXPIEManager::OnEndPIE(const bool bIsSimulating)
```

Передаёт управление UDMXSubsystem::ClearDMXBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UDMXSubsystem::ClearDMXBuffers()
```

<a id="sym-866666"></a>

## UE::DMX::FDMXPhysicalUnitToDefaultValueRange::GetValueRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPhysicalUnitToDefaultValueRange.h, строка 13 · prototype

```
const TPair<double,double> & UE::DMX::FDMXPhysicalUnitToDefaultValueRange::GetValueRange(EDMXGDTFPhysicalUnit PhysicalUnit)
```

[Разбор связанной реализации](symbols-0867.md#sym-866667)

Комментарий исходника

```
Returns the value range for specified physical unit
```

<a id="sym-866667"></a>

## UE::DMX::FDMXPhysicalUnitToDefaultValueRange::GetValueRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DMXPhysicalUnitToValueRange.cpp, строка 7 · function

```
const TPair<double,double> & UE::DMX::FDMXPhysicalUnitToDefaultValueRange::GetValueRange(EDMXGDTFPhysicalUnit PhysicalUnit)
```

Возвращает результат PhysicalUnitToValueRangeMap.FindChecked с аргументами PhysicalUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7–10

```
9 Возвращает PhysicalUnitToValueRangeMap.FindChecked(PhysicalUnit)
```

<a id="sym-866668"></a>

## FDMXEntityDragDropOperation::FDMXEntityDragDropOperation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 25 · function

```
FDMXEntityDragDropOperation::FDMXEntityDragDropOperation(UDMXLibrary * InLibrary,const TArray<TWeakObjectPtr<UDMXEntity>> & InEntities)
```

AST · строки 25–34

```
26 Инициализирует — : DraggedFromLibrary(InLibrary) , DraggedEntities(InEntities)
29 Записывает в DraggedEntitiesName значение DraggedEntities.Num() == 1 ? FText::FromString(TEXT("'") + DraggedEntities[0]->GetDisplayName() + TEXT("'")) : FDMXEditorUtils::GetEntityTypeNameText(DraggedEntities[0]->GetClass(), true)
33 Вызывает Construct()
```

<a id="sym-866669"></a>

## FDMXEntityDragDropOperation::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 36 · function

```
void FDMXEntityDragDropOperation::Construct()
```

AST · строки 36–42

```
39 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
40 Объявляет — const bool bShowImmediately = false;
41 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), bShowImmediately)
```

<a id="sym-866670"></a>

## FDMXEntityDragDropOperation::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 44 · function

```
void FDMXEntityDragDropOperation::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами DraggedFromLibrary. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Collector.AddReferencedObject(DraggedFromLibrary)
```

<a id="sym-866671"></a>

## FDMXEntityDragDropOperation::GetDraggedEntityTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 49 · function

```
TArray<UClass * > FDMXEntityDragDropOperation::GetDraggedEntityTypes() const
```

AST · строки 49–63

```
51 Объявляет — TArray<UClass*> EntityClasses;
52 Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
54   Если (!Entity.IsValid())
56     Переходит к следующей итерации — continue;
59   Вызывает EntityClasses.Add(Entity->GetClass())
62 Возвращает EntityClasses
```

<a id="sym-866672"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessageError

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 65 · function

```
void FDMXEntityDragDropOperation::SetFeedbackMessageError(const FText & Message)
```

AST · строки 65–69

```
67 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
68 Вызывает SetFeedbackMessage(StatusSymbol, Message)
```

<a id="sym-866673"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessageOK

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 71 · function

```
void FDMXEntityDragDropOperation::SetFeedbackMessageOK(const FText & Message)
```

AST · строки 71–75

```
73 Объявляет — const FSlateBrush* StatusSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK"));
74 Вызывает SetFeedbackMessage(StatusSymbol, Message)
```

<a id="sym-866674"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 77 · function

```
void FDMXEntityDragDropOperation::SetFeedbackMessage(const FSlateBrush * Icon,const FText & Message)
```

AST · строки 77–118

```
79 Если (!Message.IsEmpty())
81   Вызывает CursorDecoratorWindow->ShowWindow()
82   Вызывает CursorDecoratorWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(Icon) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .MaxWidth(500) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt(480.0f) .Text(Message) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] )
113 Иначе
115   Вызывает CursorDecoratorWindow->HideWindow()
116   Вызывает CursorDecoratorWindow->SetContent(SNullWidget::NullWidget)
```

<a id="sym-866675"></a>

## FDMXEntityDragDropOperation::SetCustomFeedbackWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.cpp, строка 120 · function

```
void FDMXEntityDragDropOperation::SetCustomFeedbackWidget(const TSharedRef<SWidget> & Widget)
```

AST · строки 120–127

```
122 Вызывает CursorDecoratorWindow->ShowWindow()
123 Вызывает CursorDecoratorWindow->SetContent ( Widget )
```

<a id="sym-866676"></a>

## FDMXEntityDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 25 · prototype

```
FDMXEntityDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMXEntityDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-866677"></a>

## FDMXEntityDragDropOperation::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 32 · prototype

```
void FDMXEntityDragDropOperation::Construct()
```

[Разбор связанной реализации](symbols-0867.md#sym-866669)

Комментарий исходника

```
Constructs the tooltip widget that follows the mouse
```

<a id="sym-866678"></a>

## FDMXEntityDragDropOperation::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 35 · prototype

```
void FDMXEntityDragDropOperation::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0867.md#sym-866670)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-866679"></a>

## FDMXEntityDragDropOperation::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 36 · function

```
FString FDMXEntityDragDropOperation::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXEntityDragDropOperation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("FDMXEntityDragDropOperation")
```

<a id="sym-866680"></a>

## FDMXEntityDragDropOperation::GetDraggedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 44 · function

```
const TArray<TWeakObjectPtr<UDMXEntity>> & FDMXEntityDragDropOperation::GetDraggedEntities() const
```

Границы Ctags · строки 44–44

```
44 Возвращает DraggedEntities
```

<a id="sym-866681"></a>

## FDMXEntityDragDropOperation::GetDraggedEntitiesName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 47 · function

```
const FText & FDMXEntityDragDropOperation::GetDraggedEntitiesName() const
```

Границы Ctags · строки 47–47

```
47 Возвращает DraggedEntitiesName
```

<a id="sym-866682"></a>

## FDMXEntityDragDropOperation::GetDraggedEntityTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 50 · prototype

```
TArray<UClass * > FDMXEntityDragDropOperation::GetDraggedEntityTypes() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866671)

Комментарий исходника

```
Returns the types of the entities
```

<a id="sym-866683"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessageError

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 53 · prototype

```
void FDMXEntityDragDropOperation::SetFeedbackMessageError(const FText & Message)
```

[Разбор связанной реализации](symbols-0867.md#sym-866672)

Комментарий исходника

```
Sets the cursor decorrator to show an error sign and a message
```

<a id="sym-866684"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessageOK

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 56 · prototype

```
void FDMXEntityDragDropOperation::SetFeedbackMessageOK(const FText & Message)
```

[Разбор связанной реализации](symbols-0867.md#sym-866673)

Комментарий исходника

```
Sets the cursor decorrator to show an ok sign and a message
```

<a id="sym-866685"></a>

## FDMXEntityDragDropOperation::SetFeedbackMessage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 59 · prototype

```
void FDMXEntityDragDropOperation::SetFeedbackMessage(const FSlateBrush * Icon,const FText & Message)
```

[Разбор связанной реализации](symbols-0867.md#sym-866674)

Комментарий исходника

```
Sets the cursor decorator to show an icon and a message
```

<a id="sym-866686"></a>

## FDMXEntityDragDropOperation::SetCustomFeedbackWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityDragDropOp.h, строка 62 · prototype

```
void FDMXEntityDragDropOperation::SetCustomFeedbackWidget(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0867.md#sym-866675)

Комментарий исходника

```
Sets a custom cursor decorator
```

<a id="sym-866687"></a>

## FDMXEntityFixturePatchDragDropOperation::FDMXEntityFixturePatchDragDropOperation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityFixturePatchDragDropOp.cpp, строка 12 · function

```
FDMXEntityFixturePatchDragDropOperation::FDMXEntityFixturePatchDragDropOperation(const TMap<TWeakObjectPtr<UDMXEntityFixturePatch>,int64> & InFixturePatchToAbsoluteChannelOffsetMap)
```

AST · строки 12–25

```
13 Инициализирует — : FixturePatchToAbsoluteChannelOffsetMap(InFixturePatchToAbsoluteChannelOffsetMap)
15 Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("DragDropTransaction", "Drag Fixture {0}|plural(one=Patch, other=Patches)"), FixturePatchToAbsoluteChannelOffsetMap.Num()))
17 Перебор — for (const TTuple<TWeakObjectPtr<UDMXEntityFixturePatch>, int64>& FixturePatchToChannelOffsetPair : FixturePatchToAbsoluteChannelOffsetMap)
19   Если (FixturePatchToChannelOffsetPair.Key.IsValid())
21     Вызывает FixturePatchToChannelOffsetPair.Key->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetUniverseIDPropertyNameChecked()))
22     Вызывает FixturePatchToChannelOffsetPair.Key->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetStartingChannelPropertyNameChecked()))
```

<a id="sym-866688"></a>

## FDMXEntityFixturePatchDragDropOperation::~FDMXEntityFixturePatchDragDropOperation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityFixturePatchDragDropOp.cpp, строка 27 · function

```
FDMXEntityFixturePatchDragDropOperation::~FDMXEntityFixturePatchDragDropOperation()
```

AST · строки 27–37

```
29 Перебор — for (const TTuple<TWeakObjectPtr<UDMXEntityFixturePatch>, int64>& FixturePatchToChannelOffsetPair : FixturePatchToAbsoluteChannelOffsetMap)
31   Если (FixturePatchToChannelOffsetPair.Key.IsValid())
33     Вызывает FixturePatchToChannelOffsetPair.Key->PostEditChange()
36 Вызывает GEditor->EndTransaction()
```

<a id="sym-866689"></a>

## FDMXEntityFixturePatchDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityFixturePatchDragDropOp.h, строка 14 · prototype

```
FDMXEntityFixturePatchDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FDMXEntityDragDropOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-866690"></a>

## FDMXEntityFixturePatchDragDropOperation::~FDMXEntityFixturePatchDragDropOperation

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityFixturePatchDragDropOp.h, строка 25 · prototype

```
FDMXEntityFixturePatchDragDropOperation::~FDMXEntityFixturePatchDragDropOperation()
```

[Разбор связанной реализации](symbols-0867.md#sym-866688)

Комментарий исходника

```
Destructor
```

<a id="sym-866691"></a>

## FDMXEntityFixturePatchDragDropOperation::GetFixturePatchToAbsoluteChannelOffsetMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXEntityFixturePatchDragDropOp.h, строка 28 · function

```
const TMap<TWeakObjectPtr<UDMXEntityFixturePatch>,int64> & FDMXEntityFixturePatchDragDropOperation::GetFixturePatchToAbsoluteChannelOffsetMap() const
```

Границы Ctags · строки 28–28

```
28 Возвращает FixturePatchToAbsoluteChannelOffsetMap
```

<a id="sym-866692"></a>

## FDMXFixtureFunctionDragDropOp::FDMXFixtureFunctionDragDropOp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureFunctionDragDropOp.cpp, строка 14 · function

```
FDMXFixtureFunctionDragDropOp::FDMXFixtureFunctionDragDropOp(TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow> InRow)
```

AST · строки 14–36

```
16 Записывает в Row значение InRow
18 Вызывает InRow->SetIsBeingDragged(true)
20 Записывает в DecoratorWidget значение SNew(SBorder) .Padding(8.f) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("FixtureFunctionDragDrop", "DecoratorTexxt", "Reorder {0}"), InRow->GetFunctionItem()->GetFunctionName())) ] ]
35 Вызывает Construct()
```

<a id="sym-866693"></a>

## FDMXFixtureFunctionDragDropOp::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureFunctionDragDropOp.cpp, строка 38 · function

```
void FDMXFixtureFunctionDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 38–46

```
40 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
42 Если (TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow> PinnedRow = Row.Pin())
44   Вызывает PinnedRow->SetIsBeingDragged(false)
```

<a id="sym-866694"></a>

## FDMXFixtureFunctionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureFunctionDragDropOp.h, строка 16 · prototype

```
FDMXFixtureFunctionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDMXFixtureFunctionDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-866695"></a>

## FDMXFixtureFunctionDragDropOp::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureFunctionDragDropOp.h, строка 20 · prototype

```
void FDMXFixtureFunctionDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0867.md#sym-866693)

<a id="sym-866696"></a>

## FDMXFixtureFunctionDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureFunctionDragDropOp.h, строка 24 · function

```
TSharedPtr<SWidget> FDMXFixtureFunctionDragDropOp::GetDefaultDecorator() const
```

AST · строки 24–27

```
26 Возвращает DecoratorWidget
```

<a id="sym-866697"></a>

## FDMXFixtureMatrixDragDropOp::FDMXFixtureMatrixDragDropOp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureMatrixDragDropOp.cpp, строка 14 · function

```
FDMXFixtureMatrixDragDropOp::FDMXFixtureMatrixDragDropOp(TSharedPtr<SDMXFixtureTypeFunctionsEditorMatrixRow> InRow)
```

AST · строки 14–36

```
16 Записывает в Row значение InRow
18 Вызывает InRow->SetIsBeingDragged(true)
20 Записывает в DecoratorWidget значение SNew(SBorder) .Padding(8.f) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("FixtureMatrixDragDrop", "DecoratorTexxt", "Reorder Fixture Matrix")) ] ]
35 Вызывает Construct()
```

<a id="sym-866698"></a>

## FDMXFixtureMatrixDragDropOp::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureMatrixDragDropOp.cpp, строка 38 · function

```
void FDMXFixtureMatrixDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 38–46

```
40 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
42 Если (TSharedPtr<SDMXFixtureTypeFunctionsEditorMatrixRow> PinnedRow = Row.Pin())
44   Вызывает PinnedRow->SetIsBeingDragged(false)
```

<a id="sym-866699"></a>

## FDMXFixtureMatrixDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureMatrixDragDropOp.h, строка 16 · prototype

```
FDMXFixtureMatrixDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDMXFixtureMatrixDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-866700"></a>

## FDMXFixtureMatrixDragDropOp::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureMatrixDragDropOp.h, строка 20 · prototype

```
void FDMXFixtureMatrixDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0867.md#sym-866698)

<a id="sym-866701"></a>

## FDMXFixtureMatrixDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/DragDrop/DMXFixtureMatrixDragDropOp.h, строка 24 · function

```
TSharedPtr<SWidget> FDMXFixtureMatrixDragDropOp::GetDefaultDecorator() const
```

AST · строки 24–27

```
26 Возвращает DecoratorWidget
```

<a id="sym-866702"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::Convert

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 29 · function

```
TSharedPtr<FXmlFile> UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::Convert(const UDMXEntityFixtureType * UnrealFixtureType)
```

AST · строки 29–47

```
31 Если (!UnrealFixtureType)
33   Возвращает nullptr
36 Объявляет — FDMXFixtureTypeToGDTFConverter Converter;
39 Объявляет — const TSharedRef<FDMXGDTFFixtureType> GDTFFixtureType = Converter.CreateFixtureType(*UnrealFixtureType);
42 Объявляет — UDMXGDTF* GDTF = NewObject<UDMXGDTF>();
43 Вызывает GDTF->InitializeFromFixtureType(GDTFFixtureType)
44 Объявляет — const TSharedPtr<FXmlFile> DescriptionXml = GDTF->ExportAsXml();
46 Возвращает DescriptionXml
```

<a id="sym-866703"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 49 · function

```
TSharedRef<FDMXGDTFFixtureType> UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateFixtureType(const UDMXEntityFixtureType & UnrealFixtureType)
```

AST · строки 49–67

```
51 Объявляет — const TSharedRef<FDMXGDTFFixtureType> GDTFFixtureType = MakeShared<FDMXGDTFFixtureType>();
53 Записывает в GDTFFixtureType->Name значение *UnrealFixtureType.Name
54 Записывает в GDTFFixtureType->ShortName значение *UnrealFixtureType.Name
55 Записывает в GDTFFixtureType->LongName значение UnrealFixtureType.GetParentLibrary()->GetName() + TEXT(" ") + UnrealFixtureType.Name
56 Записывает в GDTFFixtureType->Manufacturer значение TEXT("Epic Games")
57 Записывает в GDTFFixtureType->Description значение FString::Printf(TEXT("Unreal Engine generated Fixture Type"))
58 Записывает в GDTFFixtureType->FixtureTypeID значение FGuid::NewGuid()
59 Записывает в GDTFFixtureType->bCanHaveChildren значение false
61 Вызывает CreateAttributeDefinitions(UnrealFixtureType, GDTFFixtureType)
62 Вызывает CreateModels(UnrealFixtureType, GDTFFixtureType)
63 Вызывает CreateGeometryCollect(UnrealFixtureType, GDTFFixtureType)
64 Вызывает CreateDMXModes(UnrealFixtureType, GDTFFixtureType)
66 Возвращает GDTFFixtureType
```

<a id="sym-866704"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 69 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

AST · строки 69–148

```
72 Объявляет — TMap<FName, const FDMXFixtureFunction*> AttributeNameToFunctionPtrMap;
73 Перебор — for (const FDMXFixtureMode& Mode : UnrealFixtureType.Modes)
75   Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
77     Вызывает AttributeNameToFunctionPtrMap.Add(Function.Attribute.Name, &Function)
80   Если (Mode.bFixtureMatrixEnabled)
82     Перебор — for (const FDMXFixtureCellAttribute& MatrixAttribute : Mode.FixtureMatrixConfig.CellAttributes)
84       Вызывает AttributeNameToFunctionPtrMap.Add(MatrixAttribute.Attribute.Name, nullptr)
89 Записывает в GDTFFixtureType->AttributeDefinitions значение MakeShared<FDMXGDTFAttributeDefinitions>(GDTFFixtureType)
90 Перебор — for (const TTuple<FName, const FDMXFixtureFunction*>& AttributeNameToFunctionPtrPair : AttributeNameToFunctionPtrMap)
92   Объявляет — const FName GDTFAttributeName = FDMXUnrealToGDTFAttributeConversion::ConvertUnrealToGDTFAttribute(AttributeNameToFunctionPtrPair.Key);
94   Объявляет — const FName PrettyName = FDMXUnrealToGDTFAttributeConversion::GetPrettyFromGDTFAttribute(GDTFAttributeName);
95   Объявляет — const FName FeatureGroupName = FDMXUnrealToGDTFAttributeConversion::GetFeatureGroupForGDTFAttribute(GDTFAttributeName);
96   Объявляет — const FName FeatureName = FDMXUnrealToGDTFAttributeConversion::GetFeatureForGDTFAttribute(GDTFAttributeName);
99   Объявляет — const TSharedRef<FDMXGDTFFeatureGroup> GDTFFeatureGroup = [&GDTFFixtureType, &FeatureGroupName]() { const TSharedPtr<FDMXGDTFFeatureGroup>* GDTFFeatureGroupPtr = Algo::FindBy(GDTFFixtureType->AttributeDefinitions->FeatureGroups, FeatureGroupName, &FDMXGDTFFeatureGroup::Name); if (GDTFFeatureGroupPtr) { return (*GDTFFeatureGroupPtr).ToSharedRef(); } else { const TSharedRef<FDMXGDTFFeatureGroup> NewFeatureGroup = MakeShared<FDMXGDTFFeatureGroup>(GDTFFixtureType->AttributeDefinitions.ToSharedRef()); GDTFFixtureType->AttributeDefinitions->FeatureGroups.Add(NewFeatureGroup); return NewFeatureGroup; } }();
116   Записывает в GDTFFeatureGroup->Name значение FeatureGroupName
119   Объявляет — const TSharedRef<FDMXGDTFFeature> GDTFFeature = [GDTFFeatureGroup, &FeatureName]() { const TSharedPtr<FDMXGDTFFeature>* GDTFFeaturePtr = Algo::FindBy(GDTFFeatureGroup->FeatureArray, FeatureName, &FDMXGDTFFeature::Name); if (GDTFFeaturePtr) { return (*GDTFFeaturePtr).ToSharedRef(); } else { const TSharedRef<FDMXGDTFFeature> NewFeature = MakeShared<FDMXGDTFFeature>(GDTFFeatureGroup); GDTFFeatureGroup->FeatureArray.Add(NewFeature); return NewFeature; } }();
135   Записывает в GDTFFeature->Name значение FeatureName
138   Объявляет — const TSharedRef<FDMXGDTFAttribute> GDTFAttribute = MakeShared<FDMXGDTFAttribute>(GDTFFixtureType->AttributeDefinitions.ToSharedRef());
139   Вызывает GDTFFixtureType->AttributeDefinitions->Attributes.Add(GDTFAttribute)
141   Объявляет — const FDMXFixtureFunction* FunctionPtr = AttributeNameToFunctionPtrPair.Value;
143   Записывает в GDTFAttribute->Name значение GDTFAttributeName
144   Записывает в GDTFAttribute->Pretty значение PrettyName.ToString()
145   Записывает в GDTFAttribute->PhysicalUnit значение FunctionPtr ? FunctionPtr->GetPhysicalUnit() : EDMXGDTFPhysicalUnit::None
146   Записывает в GDTFAttribute->Feature значение FeatureGroupName.ToString() + TEXT(".") + FeatureName.ToString()
```

<a id="sym-866705"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions::__anoneb15e6800102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 100 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions::__anoneb15e6800102()
```

Лямбда AST · строки 100–114

```
99 Захват лямбды — [&GDTFFixtureType, &FeatureGroupName]
101 Объявляет — const TSharedPtr<FDMXGDTFFeatureGroup>* GDTFFeatureGroupPtr = Algo::FindBy(GDTFFixtureType->AttributeDefinitions->FeatureGroups, FeatureGroupName, &FDMXGDTFFeatureGroup::Name);
103 Если (GDTFFeatureGroupPtr)
105   Возвращает (*GDTFFeatureGroupPtr).ToSharedRef()
107 Иначе
109   Объявляет — const TSharedRef<FDMXGDTFFeatureGroup> NewFeatureGroup = MakeShared<FDMXGDTFFeatureGroup>(GDTFFixtureType->AttributeDefinitions.ToSharedRef());
110   Вызывает GDTFFixtureType->AttributeDefinitions->FeatureGroups.Add(NewFeatureGroup)
112   Возвращает NewFeatureGroup
```

<a id="sym-866706"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions::__anoneb15e6800202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 120 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions::__anoneb15e6800202()
```

Лямбда AST · строки 120–133

```
119 Захват лямбды — [GDTFFeatureGroup, &FeatureName]
121 Объявляет — const TSharedPtr<FDMXGDTFFeature>* GDTFFeaturePtr = Algo::FindBy(GDTFFeatureGroup->FeatureArray, FeatureName, &FDMXGDTFFeature::Name);
122 Если (GDTFFeaturePtr)
124   Возвращает (*GDTFFeaturePtr).ToSharedRef()
126 Иначе
128   Объявляет — const TSharedRef<FDMXGDTFFeature> NewFeature = MakeShared<FDMXGDTFFeature>(GDTFFeatureGroup);
129   Вызывает GDTFFeatureGroup->FeatureArray.Add(NewFeature)
131   Возвращает NewFeature
```

<a id="sym-866707"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateModels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 150 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateModels(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

AST · строки 150–165

```
153 Объявляет — const bool bIsMatrix = Algo::FindBy(UnrealFixtureType.Modes, true, &FDMXFixtureMode::bFixtureMatrixEnabled) != nullptr;
154 Если (bIsMatrix)
156   Объявляет — const TSharedRef<FDMXGDTFModel> InstanceModel = MakeShared<FDMXGDTFModel>(GDTFFixtureType);
157   Вызывает GDTFFixtureType->Models.Add(InstanceModel)
159   Записывает в InstanceModel->Name значение FDMXFixtureTypeToGDTFGeometryFactory::CellsModelName
160   Записывает в InstanceModel->PrimitiveType значение EDMXGDTFModelPrimitiveType::Cube
161   Записывает в InstanceModel->Height значение 0.01f
162   Записывает в InstanceModel->Length значение 1.f
163   Записывает в InstanceModel->Width значение 0.3f
```

<a id="sym-866708"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateGeometryCollect

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 167 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateGeometryCollect(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

AST · строки 167–175

```
169 Записывает в GDTFFixtureType->GeometryCollect значение MakeShared<FDMXGDTFGeometryCollect>(GDTFFixtureType)
171 Объявляет — FDMXFixtureTypeToGDTFGeometryFactory GeometryFactory(UnrealFixtureType, GDTFFixtureType->GeometryCollect.ToSharedRef());
173 Записывает в ModesWithBaseGeometry значение GeometryFactory.GetModesWithBaseGeometry()
174 Записывает в FunctionsWithControlledGeometry значение GeometryFactory.GetFunctionsWithControlledGeometry()
```

<a id="sym-866709"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 177 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXModes(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

AST · строки 177–197

```
179 Перебор — for (const FDMXFixtureMode& UnrealMode : UnrealFixtureType.Modes)
181   Объявляет — const FDMXFixtureModeWithBaseGeometry* ModeWithBaseGeometryPtr = Algo::FindBy(ModesWithBaseGeometry, &UnrealMode, &FDMXFixtureModeWithBaseGeometry::ModePtr);
182   Если (!ensureMsgf(ModeWithBaseGeometryPtr, TEXT("%hs: Unexpected cannot controlled base geometry for DMX Mode '%s'. Failed to convert mode to GDTF."), __FUNCTION__, *UnrealMode.ModeName))
184     Переходит к следующей итерации — continue;
188   Объявляет — const TSharedRef<FDMXGDTFDMXMode> DMXMode = MakeShared<FDMXGDTFDMXMode>(GDTFFixtureType);
189   Вызывает GDTFFixtureType->DMXModes.Add(DMXMode)
191   Записывает в DMXMode->Name значение *UnrealMode.ModeName
192   Записывает в DMXMode->Description значение TEXT("Unreal Engine generated DMX Mode")
193   Записывает в DMXMode->Geometry значение ModeWithBaseGeometryPtr->BaseGeometry->Name
195   Вызывает CreateDMXChannels(UnrealMode, DMXMode)
```

<a id="sym-866710"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 199 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels(const FDMXFixtureMode & UnrealMode,const TSharedRef<FDMXGDTFDMXMode> & GDTFDMXMode)
```

AST · строки 199–296

```
202 Перебор — for (const FDMXFixtureFunction& UnrealFunction : UnrealMode.Functions)
204   Объявляет — const FDMXFixtureFunctionWithControlledGeometry* FunctionWithControlledGeometryPtr = Algo::FindBy(FunctionsWithControlledGeometry, &UnrealFunction, &FDMXFixtureFunctionWithControlledGeometry::FunctionPtr);
205   Если (!ensureMsgf(FunctionWithControlledGeometryPtr, TEXT("%hs: Unexpected cannot find controlled geometry for DMX Function '%s'. Failed to convert mode to GDTF."), __FUNCTION__, *UnrealFunction.FunctionName))
207     Переходит к следующей итерации — continue;
210   Объявляет — const TSharedRef<FDMXGDTFDMXChannel> DMXChannel = MakeShared<FDMXGDTFDMXChannel>(GDTFDMXMode);
211   Вызывает GDTFDMXMode->DMXChannels.Add(DMXChannel)
213   Объявляет — const FString ControlledGeometryName = FunctionWithControlledGeometryPtr->ControlledGeometry->Name.ToString();
214   Объявляет — const FString GDTFAttribute = FDMXUnrealToGDTFAttributeConversion::ConvertUnrealToGDTFAttribute(UnrealFunction.Attribute.Name).ToString();
215   Объявляет — const FString ChannelFunctionName = UnrealFunction.FunctionName;
218   Записывает в DMXChannel->InitialFunction значение FString::Printf(TEXT("%s_%s.%s.%s"), *ControlledGeometryName, *GDTFAttribute, *GDTFAttribute, *ChannelFunctionName)
219   Записывает в DMXChannel->Geometry значение *ControlledGeometryName
220   Записывает в DMXChannel->Offset значение [UnrealFunction]() { const int32 Offset = UnrealFunction.Channel; const uint8 Size = UnrealFunction.GetNumChannels(); TArray<uint32> Offsets; for (int32 ByteOffset = Offset; ByteOffset < Offset + Size; ByteOffset++) { Offsets.Add(ByteOffset); } const bool bUseLSBMode = UnrealFunction.bUseLSBMode; Algo::Sort(Offsets, [bUseLSBMode](uint32 OffsetA, uint32 OffsetB) { return bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB; }); return Offsets; }()
239   Вызывает CreateLogicalChannel(UnrealFunction, DMXChannel, GDTFAttribute)
243 Если (UnrealMode.bFixtureMatrixEnabled)
245   Объявляет — const int32 MatrixStartingChannel = UnrealMode.FixtureMatrixConfig.FirstCellChannel;
247   Объявляет — int32 Offset = UnrealMode.FixtureMatrixConfig.FirstCellChannel;
248   Перебор — for (const FDMXFixtureCellAttribute& UnrealCellAttribute : UnrealMode.FixtureMatrixConfig.CellAttributes)
250     Объявляет — const TSharedRef<FDMXGDTFDMXChannel> DMXChannel = MakeShared<FDMXGDTFDMXChannel>(GDTFDMXMode);
251     Вызывает GDTFDMXMode->DMXChannels.Add(DMXChannel)
253     Объявляет — const FString MatrixBeamGeometryName = *FDMXFixtureTypeToGDTFGeometryFactory::MatrixBeamGeometryName.ToString();
254     Объявляет — const FString GDTFAttribute = FDMXUnrealToGDTFAttributeConversion::ConvertUnrealToGDTFAttribute(UnrealCellAttribute.Attribute.Name).ToString();
257     Записывает в DMXChannel->InitialFunction значение FString::Printf(TEXT("%s_%s.%s.%s"), *MatrixBeamGeometryName, *GDTFAttribute, *GDTFAttribute, *UnrealCellAttribute.Attribute.Name.ToString())
258     Записывает в DMXChannel->Geometry значение *MatrixBeamGeometryName
259     Записывает в DMXChannel->Offset значение [&Offset, UnrealCellAttribute]() { const uint8 Size = UnrealCellAttribute.GetNumChannels(); TArray<uint32> Offsets; for (int32 ByteOffset = Offset; ByteOffset < Offset + Size; ByteOffset++) { Offsets.Add(ByteOffset); } const bool bUseLSBMode = UnrealCellAttribute.bUseLSBMode; Algo::Sort(Offsets, [bUseLSBMode](uint32 OffsetA, uint32 OffsetB) { return bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB; }); Offset += Size; return Offsets; }()
280     Записывает в DMXChannel->DMXBreak значение -1
282     Вызывает CreateLogicalChannel(UnrealCellAttribute, DMXChannel, GDTFAttribute)
287 Вызывает Algo::SortBy(GDTFDMXMode->DMXChannels, [](const TSharedPtr<FDMXGDTFDMXChannel>& DMXChannel) { const uint32* MinElementPtr = Algo::MinElementBy(DMXChannel->Offset, [](int32 Element) { return Element; }); return MinElementPtr ? *MinElementPtr : 0; })
```

<a id="sym-866711"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 221 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800302()
```

Лямбда AST · строки 221–237

```
220 Захват лямбды — [UnrealFunction]
222 Объявляет — const int32 Offset = UnrealFunction.Channel;
223 Объявляет — const uint8 Size = UnrealFunction.GetNumChannels();
225 Объявляет — TArray<uint32> Offsets;
226 Цикл — for (int32 ByteOffset = Offset; ByteOffset < Offset + Size; ByteOffset++)
228   Вызывает Offsets.Add(ByteOffset)
230 Объявляет — const bool bUseLSBMode = UnrealFunction.bUseLSBMode;
231 Вызывает Algo::Sort(Offsets, [bUseLSBMode](uint32 OffsetA, uint32 OffsetB) { return bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB; })
236 Возвращает Offsets
```

<a id="sym-866712"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800302::__anoneb15e6800402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 232 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800302::__anoneb15e6800402(uint32 OffsetA, uint32 OffsetB)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [bUseLSBMode]
233 Возвращает bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB
```

<a id="sym-866713"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 260 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800502()
```

Лямбда AST · строки 260–277

```
259 Захват лямбды — [&Offset, UnrealCellAttribute]
261 Объявляет — const uint8 Size = UnrealCellAttribute.GetNumChannels();
263 Объявляет — TArray<uint32> Offsets;
264 Цикл — for (int32 ByteOffset = Offset; ByteOffset < Offset + Size; ByteOffset++)
266   Вызывает Offsets.Add(ByteOffset)
268 Объявляет — const bool bUseLSBMode = UnrealCellAttribute.bUseLSBMode;
269 Вызывает Algo::Sort(Offsets, [bUseLSBMode](uint32 OffsetA, uint32 OffsetB) { return bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB; })
274 Обновляет Offset операцией += с Size
276 Возвращает Offsets
```

<a id="sym-866714"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800502::__anoneb15e6800602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 270 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800502::__anoneb15e6800602(uint32 OffsetA, uint32 OffsetB)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [bUseLSBMode]
271 Возвращает bUseLSBMode ? OffsetA >= OffsetB : OffsetA <= OffsetB
```

<a id="sym-866715"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 288 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800702(const TSharedPtr<FDMXGDTFDMXChannel>& DMXChannel)
```

Лямбда AST · строки 288–295

```
287 Захват лямбды — []
289 Объявляет — const uint32* MinElementPtr = Algo::MinElementBy(DMXChannel->Offset, [](int32 Element) { return Element; });
294 Возвращает MinElementPtr ? *MinElementPtr : 0
```

<a id="sym-866716"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800702::__anoneb15e6800802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 290 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels::__anoneb15e6800702::__anoneb15e6800802(int32 Element)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — []
291 Возвращает Element
```

<a id="sym-866717"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 298 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel(const FDMXFixtureFunction & UnrealFunction,const TSharedRef<FDMXGDTFDMXChannel> & GDTFDMXChannel,const FString & GDTFAttribute)
```

AST · строки 298–306

```
300 Объявляет — const TSharedRef<FDMXGDTFLogicalChannel> LogicalChannel = MakeShared<FDMXGDTFLogicalChannel>(GDTFDMXChannel);
301 Вызывает GDTFDMXChannel->LogicalChannelArray.Add(LogicalChannel)
303 Записывает в LogicalChannel->Attribute значение *GDTFAttribute
305 Вызывает CrateChannelFunction(UnrealFunction, LogicalChannel, GDTFAttribute)
```

<a id="sym-866718"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 308 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel(const FDMXFixtureCellAttribute & UnrealCellAttribute,const TSharedRef<FDMXGDTFDMXChannel> & GDTFDMXChannel,const FString & GDTFAttribute)
```

AST · строки 308–316

```
310 Объявляет — const TSharedRef<FDMXGDTFLogicalChannel> LogicalChannel = MakeShared<FDMXGDTFLogicalChannel>(GDTFDMXChannel);
311 Вызывает GDTFDMXChannel->LogicalChannelArray.Add(LogicalChannel)
313 Записывает в LogicalChannel->Attribute значение *GDTFAttribute
315 Вызывает CrateChannelFunction(UnrealCellAttribute, LogicalChannel, GDTFAttribute)
```

<a id="sym-866719"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 318 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction(const FDMXFixtureFunction & UnrealFunction,const TSharedRef<FDMXGDTFLogicalChannel> & GDTFLogicalChannel,const FString & GDTFAttribute)
```

AST · строки 318–332

```
320 Объявляет — const TSharedRef<FDMXGDTFChannelFunction> ChannelFunction = MakeShared<FDMXGDTFChannelFunction>(GDTFLogicalChannel);
321 Вызывает GDTFLogicalChannel->ChannelFunctionArray.Add(ChannelFunction)
323 Записывает в ChannelFunction->Name значение *UnrealFunction.FunctionName
324 Записывает в ChannelFunction->Attribute значение GDTFAttribute
326 Объявляет — const FDMXGDTFDMXValue Default = FDMXGDTFDMXValue(UnrealFunction.DefaultValue, UnrealFunction.GetNumChannels());
327 Записывает в ChannelFunction->Default значение Default
328 Записывает в ChannelFunction->DMXFrom значение 0
330 Записывает в ChannelFunction->PhysicalFrom значение UnrealFunction.GetPhysicalFrom()
331 Записывает в ChannelFunction->PhysicalTo значение UnrealFunction.GetPhysicalTo()
```

<a id="sym-866720"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.cpp, строка 334 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction(const FDMXFixtureCellAttribute & UnrealCellAttribute,const TSharedRef<FDMXGDTFLogicalChannel> & GDTFLogicalChannel,const FString & GDTFAttribute)
```

AST · строки 334–343

```
336 Объявляет — const TSharedRef<FDMXGDTFChannelFunction> ChannelFunction = MakeShared<FDMXGDTFChannelFunction>(GDTFLogicalChannel);
337 Вызывает GDTFLogicalChannel->ChannelFunctionArray.Add(ChannelFunction)
339 Записывает в ChannelFunction->Name значение *(UnrealCellAttribute.Attribute.Name.ToString())
340 Записывает в ChannelFunction->Attribute значение GDTFAttribute
341 Записывает в ChannelFunction->Default значение 0
342 Записывает в ChannelFunction->DMXFrom значение 0
```

<a id="sym-866721"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::Convert

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 31 · prototype

```
TSharedPtr<FXmlFile> UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::Convert(const UDMXEntityFixtureType * UnrealFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866702)

Комментарий исходника

```
Converts the Fixture Type to a GDTF description
```

<a id="sym-866722"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 35 · prototype

```
TSharedRef<FDMXGDTFFixtureType> UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateFixtureType(const UDMXEntityFixtureType & UnrealFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866703)

Комментарий исходника

```
Creates the GDTF Fixture Type
```

<a id="sym-866723"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 38 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateAttributeDefinitions(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866704)

Комментарий исходника

```
Creates Attribute Aefinitions
```

<a id="sym-866724"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateModels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 41 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateModels(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866707)

Комментарий исходника

```
Creates Models
```

<a id="sym-866725"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateGeometryCollect

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 44 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateGeometryCollect(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866708)

Комментарий исходника

```
Creates the Geometry Collect
```

<a id="sym-866726"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 47 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXModes(const UDMXEntityFixtureType & UnrealFixtureType,const TSharedRef<FDMXGDTFFixtureType> & GDTFFixtureType)
```

[Разбор связанной реализации](symbols-0867.md#sym-866709)

Комментарий исходника

```
Creates DMX Modes
```

<a id="sym-866727"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 50 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateDMXChannels(const FDMXFixtureMode & UnrealMode,const TSharedRef<FDMXGDTFDMXMode> & GDTFDMXMode)
```

[Разбор связанной реализации](symbols-0867.md#sym-866710)

Комментарий исходника

```
Creates DMX Channels for specified mode
```

<a id="sym-866728"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 53 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel(const FDMXFixtureFunction & UnrealFunction,const TSharedRef<FDMXGDTFDMXChannel> & GDTFDMXChannel,const FString & GDTFAttribute)
```

[Разбор связанной реализации](symbols-0867.md#sym-866717)

Комментарий исходника

```
Creates a Logical Channel for the DMX Channel, using an Unreal Function for as input
```

<a id="sym-866729"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 56 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CreateLogicalChannel(const FDMXFixtureCellAttribute & UnrealCellAttribute,const TSharedRef<FDMXGDTFDMXChannel> & GDTFDMXChannel,const FString & GDTFAttribute)
```

[Разбор связанной реализации](symbols-0867.md#sym-866718)

Комментарий исходника

```
Creates a Logical Channel for the DMX Channel, using an Unreal Cell Attribute as the input
```

<a id="sym-866730"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 59 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction(const FDMXFixtureFunction & UnrealFunction,const TSharedRef<FDMXGDTFLogicalChannel> & GDTFLogicalChannel,const FString & GDTFAttribute)
```

[Разбор связанной реализации](symbols-0867.md#sym-866719)

Комментарий исходника

```
Creates a Channel Function for the Logical Channel, using an Unreal Function for as input
```

<a id="sym-866731"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFConverter.h, строка 62 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFConverter::CrateChannelFunction(const FDMXFixtureCellAttribute & UnrealCellAttribute,const TSharedRef<FDMXGDTFLogicalChannel> & GDTFLogicalChannel,const FString & GDTFAttribute)
```

[Разбор связанной реализации](symbols-0867.md#sym-866720)

Комментарий исходника

```
Creates a Channel Function for the Logical Channel, using an Unreal Cell Attribute as the input
```

<a id="sym-866732"></a>

## UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 29 · function

```
UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry(const FDMXFixtureMode & Mode)
```

AST · строки 29–41

```
31 Записывает в bIsMatrix значение Mode.bFixtureMatrixEnabled
33 Записывает в TotalNumChannels значение bIsMatrix ? Mode.FixtureMatrixConfig.GetNumChannels() : 0
34 Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
36   Обновляет TotalNumChannels операцией += с Function.GetNumChannels()
39 Записывает в bWithPan значение Algo::AnyOf(Mode.Functions, [](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == FDMXFixtureTypeToGDTFGeometryFactory::PanAttributeName; })
40 Записывает в bWithTilt значение Algo::AnyOf(Mode.Functions, [](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == FDMXFixtureTypeToGDTFGeometryFactory::TiltAttributeName; })
```

<a id="sym-866733"></a>

## UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry::__anon15a3b66c0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 39 · function

```
UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry::__anon15a3b66c0102(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает Function.Attribute.Name == FDMXFixtureTypeToGDTFGeometryFactory::PanAttributeName
```

<a id="sym-866734"></a>

## UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry::__anon15a3b66c0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 40 · function

```
UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry::__anon15a3b66c0202(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает Function.Attribute.Name == FDMXFixtureTypeToGDTFGeometryFactory::TiltAttributeName
```

<a id="sym-866735"></a>

## UE::DMX::GDTF::FDMXFixtureModeWithBaseGeometry::FDMXFixtureModeWithBaseGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 44 · function

```
UE::DMX::GDTF::FDMXFixtureModeWithBaseGeometry::FDMXFixtureModeWithBaseGeometry(const FDMXFixtureMode * InModePtr,TSharedRef<const FDMXGDTFGeometry> InBaseGeometry)
```

AST · строки 44–47

```
45 Инициализирует — : ModePtr(InModePtr) , BaseGeometry(InBaseGeometry)
47 Пустое тело функции.
```

<a id="sym-866736"></a>

## UE::DMX::GDTF::FDMXFixtureFunctionWithControlledGeometry::FDMXFixtureFunctionWithControlledGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 49 · function

```
UE::DMX::GDTF::FDMXFixtureFunctionWithControlledGeometry::FDMXFixtureFunctionWithControlledGeometry(const FDMXFixtureMode * InModePtr,const FDMXFixtureFunction * InFunctionPtr,TSharedRef<const FDMXGDTFGeometry> InControlledGeometry)
```

AST · строки 49–53

```
50 Инициализирует — : ModePtr(InModePtr) , FunctionPtr(InFunctionPtr) , ControlledGeometry(InControlledGeometry)
53 Пустое тело функции.
```

<a id="sym-866737"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::FDMXFixtureTypeToGDTFGeometryFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 55 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::FDMXFixtureTypeToGDTFGeometryFactory(const UDMXEntityFixtureType & InFixtureType,const TSharedRef<FDMXGDTFGeometryCollect> & InBaseGeometryCollect)
```

AST · строки 55–60

```
56 Инициализирует — : FixtureType(InFixtureType) , BaseGeometryCollect(InBaseGeometryCollect)
59 Вызывает BuildGeometries()
```

<a id="sym-866738"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetModesWithBaseGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 62 · function

```
TArray<FDMXFixtureModeWithBaseGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetModesWithBaseGeometry() const
```

AST · строки 62–79

```
64 Объявляет — TArray<FDMXFixtureModeWithBaseGeometry> Result;
66 Перебор — for (const FDMXFixtureMode& Mode : FixtureType.Modes)
68   Объявляет — const FDMXUniqueModeGeometry UniqueModeGeometry(Mode);
69   Объявляет — const TSharedRef<FDMXGDTFGeometry>* BaseGeometryPtr = UniqueModeGeometryToGeometryMap.Find(UniqueModeGeometry);
70   Если (!ensureMsgf(BaseGeometryPtr, TEXT("Unexpected cannot find Geometry for Mode %s."), *Mode.ModeName))
72     Возвращает Result
75   Вызывает Result.Add(FDMXFixtureModeWithBaseGeometry(&Mode, *BaseGeometryPtr))
78 Возвращает Result
```

<a id="sym-866739"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 81 · function

```
TArray<FDMXFixtureFunctionWithControlledGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry() const
```

AST · строки 81–143

```
83 Объявляет — TArray<FDMXFixtureFunctionWithControlledGeometry> Result;
85 Перебор — for (const FDMXFixtureMode& Mode : FixtureType.Modes)
87   Объявляет — const FDMXUniqueModeGeometry UniqueModeGeometry(Mode);
88   Объявляет — const TSharedRef<FDMXGDTFGeometry>* BaseGeometryPtr = UniqueModeGeometryToGeometryMap.Find(UniqueModeGeometry);
89   Если (!ensureMsgf(BaseGeometryPtr, TEXT("Unexpected cannot find Geometry for Mode %s."), *Mode.ModeName))
91     Возвращает Result
94   Объявляет — const TSharedRef<FDMXGDTFGeometry> BaseGeometry = *BaseGeometryPtr;
96   Объявляет — const bool bWithPrimaryAxis = UniqueModeGeometry.bWithPan || UniqueModeGeometry.bWithTilt;
97   Объявляет — const TSharedPtr<FDMXGDTFGeometry> PrimaryAxisGeometry = bWithPrimaryAxis ? BaseGeometry->AxisArray[0] : nullptr;
99   Объявляет — const bool bWithSecondaryAxisGeometry = UniqueModeGeometry.bWithPan && UniqueModeGeometry.bWithTilt && PrimaryAxisGeometry.IsValid() && !PrimaryAxisGeometry->AxisArray.IsEmpty();
100   Объявляет — const TSharedPtr<FDMXGDTFGeometry> SecondaryAxisGeometry = bWithSecondaryAxisGeometry ? PrimaryAxisGeometry->AxisArray[0] : nullptr;
102   Объявляет — const TSharedPtr<FDMXGDTFGeometry> BeamGeometry = bWithSecondaryAxisGeometry && !SecondaryAxisGeometry->BeamArray.IsEmpty() ? SecondaryAxisGeometry->BeamArray[0] : bWithPrimaryAxis && !PrimaryAxisGeometry->BeamArray.IsEmpty() ? PrimaryAxisGeometry->BeamArray[0] : !BaseGeometry->BeamArray.IsEmpty() ? BaseGeometry->BeamArray[0] : nullptr;
108   Вызывает Algo::Transform(Mode.Functions, Result, [&Mode, &UniqueModeGeometry, &BaseGeometry, &PrimaryAxisGeometry, &SecondaryAxisGeometry, &BeamGeometry](const FDMXFixtureFunction& Function) { // Return axis geometries for pan and tilt const bool bPanFunction = Function.Attribute == PanAttributeName; const bool bTiltFunction = Function.Attribute == TiltAttributeName; if (bPanFunction || bTiltFunction) { const bool bOnlyOneAxis = UniqueModeGeometry.bWithPan != UniqueModeGeometry.bWithTilt; if (PrimaryAxisGeometry.IsValid() && (bOnlyOneAxis || bPanFunction)) { return FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, PrimaryAxisGeometry.ToSharedRef()); } else if (SecondaryAxisGeometry.IsValid()) { return FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, SecondaryAxisGeometry.ToSharedRef()); } ensureMsgf(0, TEXT("Unexpected could not find axis geometry for Pan or Tilt")); return FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BaseGeometry); } // Other attributes control the beam if available if (BeamGeometry.IsValid()) { return FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BeamGeometry.ToSharedRef()); } else { return FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BaseGeometry); } })
142 Возвращает Result
```

<a id="sym-866740"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry::__anon15a3b66c0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 110 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry::__anon15a3b66c0302(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 110–139

```
109 Захват лямбды — [&Mode, &UniqueModeGeometry, &BaseGeometry, &PrimaryAxisGeometry, &SecondaryAxisGeometry, &BeamGeometry]
112 Объявляет — const bool bPanFunction = Function.Attribute == PanAttributeName;
113 Объявляет — const bool bTiltFunction = Function.Attribute == TiltAttributeName;
114 Если (bPanFunction || bTiltFunction)
116   Объявляет — const bool bOnlyOneAxis = UniqueModeGeometry.bWithPan != UniqueModeGeometry.bWithTilt;
117   Если (PrimaryAxisGeometry.IsValid() && (bOnlyOneAxis || bPanFunction))
119     Возвращает FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, PrimaryAxisGeometry.ToSharedRef())
121   Иначе
121     Если (SecondaryAxisGeometry.IsValid())
123       Возвращает FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, SecondaryAxisGeometry.ToSharedRef())
126   Вызывает ensureMsgf(0, TEXT("Unexpected could not find axis geometry for Pan or Tilt"))
127   Возвращает FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BaseGeometry)
131 Если (BeamGeometry.IsValid())
133   Возвращает FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BeamGeometry.ToSharedRef())
135 Иначе
137   Возвращает FDMXFixtureFunctionWithControlledGeometry(&Mode, &Function, BaseGeometry)
```

<a id="sym-866741"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 145 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometries()
```

AST · строки 145–151

```
147 Перебор — for (const FDMXFixtureMode& Mode : FixtureType.Modes)
149   Вызывает BuildGeometry(Mode)
```

<a id="sym-866742"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 153 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometry(const FDMXFixtureMode & Mode)
```

AST · строки 153–192

```
155 Объявляет — const FDMXUniqueModeGeometry UniqueModeGeometry(Mode);
156 Объявляет — const TSharedRef<FDMXGDTFGeometry>* BasePtr = UniqueModeGeometryToGeometryMap.Find(UniqueModeGeometry);
158 Если (!BasePtr)
160   Объявляет — const TSharedRef<FDMXGDTFGeometry> Base = MakeShared<FDMXGDTFGeometry>(BaseGeometryCollect);
161   Записывает в BasePtr значение &Base
162   Записывает в Base->Name значение BaseGeometryName
163   Вызывает BaseGeometryCollect->GeometryArray.Add(Base)
165   Объявляет — TSharedPtr<FDMXGDTFGeometry> Head;
166   Если (UniqueModeGeometry.bWithPan && UniqueModeGeometry.bWithTilt)
168     Объявляет — const TSharedRef<FDMXGDTFGeometry> Yoke = AddYoke(Base);
169     Записывает в Head значение AddHead(Yoke)
171   Иначе
171     Если (UniqueModeGeometry.bWithPan || UniqueModeGeometry.bWithTilt)
173       Записывает в Head значение AddHead(Base)
175     Иначе
177       Записывает в Head значение Base
179   Вызывает check(Head.IsValid())
181   Если (UniqueModeGeometry.bIsMatrix)
183     Вызывает BuildMatrixGeometryReferences(Mode, Head.ToSharedRef())
185   Иначе
187     Вызывает AddBeam(Head.ToSharedRef())
190   Вызывает UniqueModeGeometryToGeometryMap.Add(UniqueModeGeometry, Base)
```

<a id="sym-866743"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetOrCreateMatrixBeamGeometryInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 194 · function

```
TSharedRef<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetOrCreateMatrixBeamGeometryInstance() const
```

AST · строки 194–205

```
196 Если (BaseGeometryCollect->BeamArray.IsEmpty())
198   Объявляет — const TSharedRef<FDMXGDTFBeamGeometry> BeamGeometry = MakeShared<FDMXGDTFBeamGeometry>(BaseGeometryCollect);
199   Вызывает BaseGeometryCollect->BeamArray.Add(BeamGeometry)
201   Записывает в BeamGeometry->Name значение MatrixBeamGeometryName
204 Возвращает BaseGeometryCollect->BeamArray.Last().ToSharedRef()
```

<a id="sym-866744"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddYoke

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 207 · function

```
TSharedRef<FDMXGDTFAxisGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddYoke(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

AST · строки 207–215

```
209 Объявляет — const TSharedRef<FDMXGDTFAxisGeometry> Yoke = MakeShared<FDMXGDTFAxisGeometry>(OuterGeometry);
210 Вызывает OuterGeometry->AxisArray.Add(Yoke)
212 Записывает в Yoke->Name значение PanGeometryName
214 Возвращает Yoke
```

<a id="sym-866745"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddHead

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 217 · function

```
TSharedRef<FDMXGDTFAxisGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddHead(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

AST · строки 217–225

```
219 Объявляет — const TSharedRef<FDMXGDTFAxisGeometry> Head = MakeShared<FDMXGDTFAxisGeometry>(OuterGeometry);
220 Вызывает OuterGeometry->AxisArray.Add(Head)
222 Записывает в Head->Name значение HeadGeometryName
224 Возвращает Head
```

<a id="sym-866746"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddBeam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 227 · function

```
TSharedRef<FDMXGDTFBeamGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddBeam(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

AST · строки 227–235

```
229 Объявляет — const TSharedRef<FDMXGDTFBeamGeometry> Beam = MakeShared<FDMXGDTFBeamGeometry>(OuterGeometry);
230 Вызывает OuterGeometry->BeamArray.Add(Beam)
232 Записывает в Beam->Name значение BeamGeometryName
234 Возвращает Beam
```

<a id="sym-866747"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 237 · function

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences(const FDMXFixtureMode & Mode,const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

AST · строки 237–282

```
239 Если (Mode.bFixtureMatrixEnabled && Mode.FixtureMatrixConfig.GetNumChannels() > 0)
242   Объявляет — const int32 CellSize = [Mode]() { int32 OutCellSize = 0; for (const FDMXFixtureCellAttribute& CellAttribute : Mode.FixtureMatrixConfig.CellAttributes) { OutCellSize += CellAttribute.GetNumChannels(); } return OutCellSize; }();
254   Объявляет — const int32 NumCells = Mode.FixtureMatrixConfig.XCells * Mode.FixtureMatrixConfig.YCells;
255   Объявляет — int32 Offset = 1;
256   Цикл — for (int32 CellID = 0; CellID < NumCells; CellID++)
258     Объявляет — const int32 DMXOffset = CellID * CellSize + 1;
260     Объявляет — const int32 Row = CellID / Mode.FixtureMatrixConfig.YCells + 1;
261     Объявляет — const int32 Column = CellID % Mode.FixtureMatrixConfig.YCells + 1;
262     Объявляет — const FName GeometryReferenceName = *FString::Printf(TEXT("Cell_%i_%i"), Row, Column);
264     Объявляет — const TSharedRef<FDMXGDTFGeometryReference> GeometryReference = MakeShared<FDMXGDTFGeometryReference>(OuterGeometry);
265     Вызывает OuterGeometry->GeometryReferenceArray.Add(GeometryReference)
267     Записывает в GeometryReference->Name значение GeometryReferenceName
268     Записывает в GeometryReference->Geometry значение GetOrCreateMatrixBeamGeometryInstance()->Name
269     Записывает в GeometryReference->Model значение CellsModelName
271     Объявляет — const TSharedRef<FDMXGDTFGeometryBreak> Break = MakeShared<FDMXGDTFGeometryBreak>(GeometryReference);
272     Записывает в Break->DMXBreak значение 1
273     Записывает в Break->DMXOffset значение Offset
274     Вызывает GeometryReference->BreakArray.Add(Break)
276     Записывает в Break->DMXBreak значение 1
277     Записывает в Break->DMXOffset значение DMXOffset
279     Обновляет Offset операцией += с CellSize
```

<a id="sym-866748"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences::__anon15a3b66c0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.cpp, строка 243 · function

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences::__anon15a3b66c0402()
```

Лямбда AST · строки 243–251

```
242 Захват лямбды — [Mode]
244 Объявляет — int32 OutCellSize = 0;
245 Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : Mode.FixtureMatrixConfig.CellAttributes)
247   Обновляет OutCellSize операцией += с CellAttribute.GetNumChannels()
250 Возвращает OutCellSize
```

<a id="sym-866749"></a>

## UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 23 · prototype

```
UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::FDMXUniqueModeGeometry(const FDMXFixtureMode & Mode)
```

[Разбор связанной реализации](symbols-0867.md#sym-866732)

<a id="sym-866750"></a>

## UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::operator ==

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 31 · function

```
bool UE::DMX::GDTF::Internal::FDMXUniqueModeGeometry::operator ==(const FDMXUniqueModeGeometry & Other) const
```

AST · строки 31–38

```
33 Возвращает TotalNumChannels == Other.TotalNumChannels && bIsMatrix == Other.bIsMatrix && bWithPan == Other.bWithPan && bWithTilt == Other.bWithTilt
```

<a id="sym-866751"></a>

## UE::DMX::GDTF::Internal::GetTypeHash

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 40 · function

```
uint32 UE::DMX::GDTF::Internal::GetTypeHash(const FDMXUniqueModeGeometry & UniqueMatrixDefinition)
```

AST · строки 40–46

```
42 Возвращает UniqueMatrixDefinition.TotalNumChannels | static_cast<uint32>(UniqueMatrixDefinition.bWithPan) << 31 | static_cast<uint32>(UniqueMatrixDefinition.bWithTilt << 30) | static_cast<uint32>(UniqueMatrixDefinition.bWithTilt << 29)
```

<a id="sym-866752"></a>

## UE::DMX::GDTF::FDMXFixtureModeWithBaseGeometry::FDMXFixtureModeWithBaseGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 53 · prototype

```
UE::DMX::GDTF::FDMXFixtureModeWithBaseGeometry::FDMXFixtureModeWithBaseGeometry(const FDMXFixtureMode * InModePtr,TSharedRef<const FDMXGDTFGeometry> InBaseGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866735)

<a id="sym-866753"></a>

## UE::DMX::GDTF::FDMXFixtureFunctionWithControlledGeometry::FDMXFixtureFunctionWithControlledGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 62 · prototype

```
UE::DMX::GDTF::FDMXFixtureFunctionWithControlledGeometry::FDMXFixtureFunctionWithControlledGeometry(const FDMXFixtureMode * InModePtr,const FDMXFixtureFunction * InFunctionPtr,TSharedRef<const FDMXGDTFGeometry> InControlledGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866736)

<a id="sym-866754"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::FDMXFixtureTypeToGDTFGeometryFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 76 · prototype

```
UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::FDMXFixtureTypeToGDTFGeometryFactory(const UDMXEntityFixtureType & InFixtureType,const TSharedRef<FDMXGDTFGeometryCollect> & InBaseGeometryCollect)
```

[Разбор связанной реализации](symbols-0867.md#sym-866737)

<a id="sym-866755"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetModesWithBaseGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 79 · prototype

```
TArray<FDMXFixtureModeWithBaseGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetModesWithBaseGeometry() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866738)

Комментарий исходника

```
Returns an array of functions with their linked geometry
```

<a id="sym-866756"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 82 · prototype

```
TArray<FDMXFixtureFunctionWithControlledGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetFunctionsWithControlledGeometry() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866739)

Комментарий исходника

```
Returns an array of functions with their linked geometry
```

<a id="sym-866757"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 97 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometries()
```

[Разбор связанной реализации](symbols-0867.md#sym-866741)

Комментарий исходника

```
Builds all geometries
```

<a id="sym-866758"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 100 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildGeometry(const FDMXFixtureMode & Mode)
```

[Разбор связанной реализации](symbols-0867.md#sym-866742)

Комментарий исходника

```
Builds the geometry for a mode
```

<a id="sym-866759"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetOrCreateMatrixBeamGeometryInstance

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 103 · prototype

```
TSharedRef<FDMXGDTFGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::GetOrCreateMatrixBeamGeometryInstance() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866743)

Комментарий исходника

```
Gets the matrix beam instance, creates it if it doesn't exist yet
```

<a id="sym-866760"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddYoke

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 106 · prototype

```
TSharedRef<FDMXGDTFAxisGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddYoke(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866744)

Комментарий исходника

```
Adds a yoke geometry child to the outer geometry
```

<a id="sym-866761"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddHead

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 109 · prototype

```
TSharedRef<FDMXGDTFAxisGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddHead(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866745)

Комментарий исходника

```
Adds a head geometry child to the outer geometry
```

<a id="sym-866762"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddBeam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 112 · prototype

```
TSharedRef<FDMXGDTFBeamGeometry> UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::AddBeam(const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866746)

Комментарий исходника

```
Adds a beam geometry child to the outer geometry
```

<a id="sym-866763"></a>

## UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXFixtureTypeToGDTFGeometryFactory.h, строка 115 · prototype

```
void UE::DMX::GDTF::FDMXFixtureTypeToGDTFGeometryFactory::BuildMatrixGeometryReferences(const FDMXFixtureMode & Mode,const TSharedRef<FDMXGDTFGeometry> & OuterGeometry)
```

[Разбор связанной реализации](symbols-0867.md#sym-866747)

Комментарий исходника

```
Builds geometry references for a matrix
```

<a id="sym-866764"></a>

## UE::DMX::FDMXMVRExporter::Export

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 40 · function

```
void UE::DMX::FDMXMVRExporter::Export(UDMXLibrary * DMXLibrary,const FString & DesiredName)
```

AST · строки 40–62

```
42 Объявляет — FDMXMVRExporter Instance;
43 Объявляет — FText ErrorReason;
44 Объявляет — FString FilePathAndName;
45 Вызывает Instance.ExportInternal(DMXLibrary, DesiredName, ErrorReason, FilePathAndName)
47 Если (ErrorReason.IsEmpty())
49   Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ExportDMXLibraryAsMVRSuccessNotification", "Successfully exported MVR to {0}."), FText::FromString(FilePathAndName)));
50   Записывает в NotificationInfo.ExpireDuration значение 5.f
52   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
54 Иначе
56   Объявляет — FNotificationInfo NotificationInfo(ErrorReason);
57   Записывает в NotificationInfo.ExpireDuration значение 10.f
58   Записывает в NotificationInfo.Image значение FAppStyle::GetBrush("Icons.Warning")
60   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-866765"></a>

## UE::DMX::FDMXMVRExporter::ExportInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 64 · function

```
void UE::DMX::FDMXMVRExporter::ExportInternal(UDMXLibrary * InDMXLibrary,const FString & InDesiredName,FText & OutErrorReason,FString & OutFilePathAndName)
```

AST · строки 64–153

```
66 Если (!ensureAlwaysMsgf(InDMXLibrary, TEXT("Trying to export DMX Library '%s' as MVR file, but the DMX Library is invalid."), *InDMXLibrary->GetName()))
68   Записывает в OutErrorReason значение LOCTEXT("MVRExportDMXLibraryInvalidReason", "DMX Library {0} is invalid. Cannot export MVR file.")
69   Завершает вызов без значения
72 Вызывает UpdateExportOptions(*InDMXLibrary)
73 Если (GetDefault<UDMXMVRExportOptions>()->bCanceled)
75   Записывает в OutErrorReason значение LOCTEXT("MVRExportCanceledInvalidReason", "Canceled MVR export.")
76   Завершает вызов без значения
79 Записывает в OutFilePathAndName значение [InDMXLibrary, &InDesiredName]() { UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>(); const FString LastMVRExportPath = DMXEditorSettings->LastMVRExportPath; const FString DefaultPath = FPaths::DirectoryExists(LastMVRExportPath) ? LastMVRExportPath : FPaths::ProjectSavedDir(); const FString DefaultFileName = InDesiredName.IsEmpty() ? InDMXLibrary->GetName() + TEXT(".mvr") : FPaths::GetBaseFilename(InDesiredName) + TEXT(".mvr"); IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get(); if (!DesktopPlatform) { return FString(); } TArray<FString> SaveFilenames; const bool bSaveFile = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportMVR", "Export MVR").ToString(), DefaultPath, DefaultFileName, TEXT("My Virtual Rig (*.mvr)|*.mvr"), EFileDialogFlags::None, SaveFilenames); if (!bSaveFile || SaveFilenames.IsEmpty()) { return FString(); } DMXEditorSettings->LastMVRExportPath = FPaths::GetPath(SaveFilenames[0]); DMXEditorSettings->SaveConfig(); return SaveFilenames[0]; }()
116 Объявляет — UDMXMVRGeneralSceneDescription* TempGeneralSceneDescription = DuplicateObject<UDMXMVRGeneralSceneDescription>(InDMXLibrary->GetLazyGeneralSceneDescription(), GetTransientPackage());
117 Если (!ensureAlwaysMsgf(TempGeneralSceneDescription, TEXT("Trying to export DMX Library '%s' as MVR file, but its General Scene Description is invalid."), *InDMXLibrary->GetName()))
119   Записывает в OutErrorReason значение FText::Format(LOCTEXT("MVRExportGeneralSceneDescriptionInvalidReason", "DMX Library is invalid. Cannot export {0}."), FText::FromString(OutFilePathAndName))
120   Завершает вызов без значения
124 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
125 Объявляет — const UDMXMVRExportOptions* ExportOptions = GetDefault<UDMXMVRExportOptions>();
127 Объявляет — FDMXMVRGeneralSceneDescriptionWorldParams WorldParams;
128 Записывает в WorldParams.World значение UnrealEditorSubsystem->GetEditorWorld()
129 Записывает в WorldParams.bCreateMultiPatchFixtures значение ExportOptions->bCreateMultiPatchFixtures
130 Записывает в WorldParams.bExportPatchesNotPresentInWorld значение ExportOptions->bExportPatchesNotPresentInWorld
131 Записывает в WorldParams.bUseTransformsFromLevel значение ExportOptions->bUseTransformsFromLevel
133 Вызывает TempGeneralSceneDescription->WriteDMXLibrary(*InDMXLibrary, WorldParams)
135 Объявляет — const TSharedRef<FDMXZipper> Zip = MakeShared<FDMXZipper>();
136 Если (!ZipGeneralSceneDescription(Zip, TempGeneralSceneDescription, OutErrorReason))
138   Завершает вызов без значения
141 Если (!ZipGDTFs(Zip, InDMXLibrary))
143   Записывает в OutErrorReason значение FText::Format(LOCTEXT("MVRExportZipGDTFsFailedReason", "Some Fixture Types could not be converted to GDTF. Exported MVR to {0}."), FText::FromString(OutFilePathAndName))
147 Вызывает ZipThirdPartyData(Zip, TempGeneralSceneDescription)
148 Если (!Zip->SaveToFile(OutFilePathAndName))
150   Записывает в OutErrorReason значение FText::Format(LOCTEXT("MVRExportWriteZipFailedReason", "File is not writable or locked by another process. Cannot export {0}."), FText::FromString(OutFilePathAndName))
151   Завершает вызов без значения
```

<a id="sym-866766"></a>

## UE::DMX::FDMXMVRExporter::ExportInternal::__anon63b167850102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 80 · function

```
UE::DMX::FDMXMVRExporter::ExportInternal::__anon63b167850102()
```

Лямбда AST · строки 80–113

```
79 Захват лямбды — [InDMXLibrary, &InDesiredName]
81 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
82 Объявляет — const FString LastMVRExportPath = DMXEditorSettings->LastMVRExportPath;
83 Объявляет — const FString DefaultPath = FPaths::DirectoryExists(LastMVRExportPath) ? LastMVRExportPath : FPaths::ProjectSavedDir();
84 Объявляет — const FString DefaultFileName = InDesiredName.IsEmpty() ? InDMXLibrary->GetName() + TEXT(".mvr") : FPaths::GetBaseFilename(InDesiredName) + TEXT(".mvr");
88 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
89 Если (!DesktopPlatform)
91   Возвращает FString()
94 Объявляет — TArray<FString> SaveFilenames;
95 Объявляет — const bool bSaveFile = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportMVR", "Export MVR").ToString(), DefaultPath, DefaultFileName, TEXT("My Virtual Rig (*.mvr)|*.mvr"), EFileDialogFlags::None, SaveFilenames);
104 Если (!bSaveFile || SaveFilenames.IsEmpty())
106   Возвращает FString()
109 Записывает в DMXEditorSettings->LastMVRExportPath значение FPaths::GetPath(SaveFilenames[0])
110 Вызывает DMXEditorSettings->SaveConfig()
112 Возвращает SaveFilenames[0]
```

<a id="sym-866767"></a>

## UE::DMX::FDMXMVRExporter::UpdateExportOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 155 · function

```
void UE::DMX::FDMXMVRExporter::UpdateExportOptions(const UDMXLibrary & DMXLibrary) const
```

AST · строки 155–197

```
157 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
158 Объявляет — const bool bHasEditorWorld = UnrealEditorSubsystem && UnrealEditorSubsystem->GetEditorWorld();
161 Если (!bHasEditorWorld)
163   Завершает вызов без значения
166 Объявляет — TSharedPtr<SWindow> ParentWindow;
167 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
169   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
170   Записывает в ParentWindow значение MainFrame.GetParentWindow()
173 Объявляет — const FVector2D WindowSize = FVector2D(512.f, 338.f);
175 Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
176 Объявляет — const FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
177 Объявляет — const FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
179 Объявляет — const FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - WindowSize) / 2.0f);
181 Объявляет — const FText Caption = LOCTEXT("ExportWindowCaption", "MVR Export Options");
183 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(Caption) .SizingRule(ESizingRule::FixedSize) .AutoCenter(EAutoCenter::None) .ClientSize(WindowSize) .ScreenPosition(WindowPosition);
190 Вызывает Window->SetContent ( SNew(SDMXMVRExportOptions, Window) )
195 Объявляет — constexpr bool bSlowTaskWindow = false;
196 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, bSlowTaskWindow)
```

<a id="sym-866768"></a>

## UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 199 · function

```
TMap<const UDMXComponent *,const AActor * > UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap() const
```

AST · строки 199–241

```
201 Объявляет — TMap<const UDMXComponent*, const AActor*> DMXComponentToActorMap;
203 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
204 Объявляет — const UWorld* EditorWorld = UnrealEditorSubsystem ? UnrealEditorSubsystem->GetEditorWorld() : nullptr;
205 Если (!EditorWorld)
207   Возвращает DMXComponentToActorMap
211 Цикл — for (TActorIterator<AActor> It(EditorWorld, AActor::StaticClass()); It; ++It)
213   Объявляет — const AActor* Actor = *It;
214   Если (!Actor)
216     Переходит к следующей итерации — continue;
219   Объявляет — const TSet<UActorComponent*> Components = Actor->GetComponents();
221   Объявляет — TArray<const UDMXComponent*> DMXComponents;
222   Вызывает Algo::TransformIf(Components, DMXComponents, [](const UActorComponent* Component) { return Component && Component->IsA(UDMXComponent::StaticClass()) && CastChecked<UDMXComponent>(Component)->GetFixturePatch(); }, [](const UActorComponent* Component) { return CastChecked<UDMXComponent>(Component); })
234   Перебор — for (const UDMXComponent* DMXComponent : DMXComponents)
236     Вызывает DMXComponentToActorMap.Add(TTuple<const UDMXComponent*, const AActor*>(DMXComponent, Actor))
240 Возвращает DMXComponentToActorMap
```

<a id="sym-866769"></a>

## UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap::__anon63b167850202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 224 · function

```
UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap::__anon63b167850202(const UActorComponent* Component)
```

Лямбда AST · строки 224–228

```
223 Захват лямбды — []
225 Возвращает Component && Component->IsA(UDMXComponent::StaticClass()) && CastChecked<UDMXComponent>(Component)->GetFixturePatch()
```

<a id="sym-866770"></a>

## UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap::__anon63b167850302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 230 · function

```
UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap::__anon63b167850302(const UActorComponent* Component)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Возвращает CastChecked<UDMXComponent>(Component)
```

<a id="sym-866771"></a>

## UE::DMX::FDMXMVRExporter::ZipGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 243 · function

```
bool UE::DMX::FDMXMVRExporter::ZipGeneralSceneDescription(const TSharedRef<FDMXZipper> & Zip,const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,FText & OutErrorReason)
```

AST · строки 243–286

```
245 Если (!GeneralSceneDescription->CanCreateXmlFile(OutErrorReason))
247   Возвращает false
250 Объявляет — TSharedPtr<FXmlFile> XmlFile = GeneralSceneDescription->CreateXmlFile();
251 Если (!ensureMsgf(XmlFile.IsValid(), TEXT("General Scene Descriptions returns CanCreateXmlFile() as true, but CreateXmlFile() fails.")))
253   Возвращает false
257 Объявляет — const TSharedPtr<FXmlFile> SourceXmlFile = CreateSourceGeneralSceneDescriptionXmlFile(GeneralSceneDescription);
258 Если (SourceXmlFile.IsValid())
261   Записывает в XmlFile значение FDMXXmlMergeUtility::Merge(GeneralSceneDescription, SourceXmlFile.ToSharedRef())
265 Объявляет — const FString TempPath = FPaths::ConvertRelativePathToFull(FPaths::EngineSavedDir() / TEXT("DMX_Temp"));
266 Объявляет — constexpr TCHAR GeneralSceneDescriptionFileName[] = TEXT("GeneralSceneDescription.xml");
267 Объявляет — const FString TempGeneralSceneDescriptionFilePathAndName = TempPath / GeneralSceneDescriptionFileName;
268 Если (!XmlFile->Save(TempGeneralSceneDescriptionFilePathAndName))
270   Вызывает UE_LOGF(LogDMXEditor, Error, "Failed to save General Scene Description. See previous errors for details.")
271   Возвращает false
274 Объявляет — TArray64<uint8> GeneralSceneDescriptionData;
275 Вызывает FFileHelper::LoadFileToArray(GeneralSceneDescriptionData, *TempGeneralSceneDescriptionFilePathAndName)
276 Вызывает Zip->AddFile(GeneralSceneDescriptionFileName, GeneralSceneDescriptionData)
279 Объявляет — IFileManager& FileManager = IFileManager::Get();
280 Объявляет — constexpr bool bRequireExists = true;
281 Объявляет — constexpr bool bEvenIfReadOnly = false;
282 Объявляет — constexpr bool bQuiet = true;
283 Вызывает FileManager.Delete(*TempGeneralSceneDescriptionFilePathAndName, bRequireExists, bEvenIfReadOnly, bQuiet)
285 Возвращает true
```

<a id="sym-866772"></a>

## UE::DMX::FDMXMVRExporter::ZipGDTFs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 288 · function

```
bool UE::DMX::FDMXMVRExporter::ZipGDTFs(const TSharedRef<FDMXZipper> & Zip,UDMXLibrary * DMXLibrary)
```

AST · строки 288–398

```
290 Вызывает check(DMXLibrary)
293 Объявляет — TArray<UDMXEntityFixtureType*> FixtureTypesToExport;
294 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
295 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
297   Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType();
298   Если (!FixtureType || FixtureType->Modes.IsEmpty())
300     Переходит к следующей итерации — continue;
303   Вызывает FixtureTypesToExport.AddUnique(FixtureType)
307 Объявляет — const FString TempGDTFDir = FPaths::Combine(FPaths::GameAgnosticSavedDir() / TEXT("GDTFExport"));
309 Объявляет — bool bAllZippedSuccessfully = true;
310 Перебор — for (UDMXEntityFixtureType* FixtureType : FixtureTypesToExport)
312   Если (FixtureType->GDTFSource.IsNull() || FixtureType->bExportGeneratedGDTF)
314     Объявляет — constexpr bool bWithExtension = true;
315     Объявляет — const FString CleanGDTFFilename = FixtureType->GetCleanGDTFFileNameSynchronous(bWithExtension);
317     Объявляет — using namespace UE::DMX::GDTF;
318     Объявляет — const TSharedPtr<FXmlFile> XmlFile = FDMXFixtureTypeToGDTFConverter::Convert(FixtureType);
319     Если (!XmlFile.IsValid())
321       Вызывает UE_LOGF(LogDMXEditor, Warning, "Failed to create GDTF from Fixture Type '%ls'. See previous errors.", *FixtureType->Name)
322       Записывает в bAllZippedSuccessfully значение false
323       Переходит к следующей итерации — continue;
326     Если (!FPaths::DirectoryExists(TempGDTFDir))
328       Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectory(*TempGDTFDir)
331     Если (!ensureMsgf(FPaths::DirectoryExists(TempGDTFDir), TEXT("Cannot create temporary directory for GDTFs.")))
333       Переходит к следующей итерации — continue;
336     Объявляет — const FString TempXmlFilename = TempGDTFDir / FixtureType->Name + TEXT(".description.xml");
337     Вызывает XmlFile->Save(TempXmlFilename)
339     Объявляет — TArray64<uint8> DescriptionXmlData;
340     Если (FFileHelper::LoadFileToArray(DescriptionXmlData, *TempXmlFilename))
342       Объявляет — FDMXZipper NewGDTFZip;
343       Вызывает NewGDTFZip.AddFile(TEXT("description.xml"), DescriptionXmlData)
344       Объявляет — const FString TempGDTFilePathAndName = TempGDTFDir / CleanGDTFFilename;
346       Объявляет — TArray64<uint8> GDTFData;
347       Если (NewGDTFZip.GetData(GDTFData))
349         Вызывает Zip->AddFile(CleanGDTFFilename, GDTFData)
351       Иначе
353         Вызывает UE_LOGF(LogDMXEditor, Warning, "Failed to load temporary GDTF for Fixture Type '%ls'.", *FixtureType->Name)
354         Записывает в bAllZippedSuccessfully значение false
355         Переходит к следующей итерации — continue;
358     Иначе
360       Вызывает UE_LOGF(LogDMXEditor, Warning, "Failed to load temporary description.xml for Fixture Type '%ls'.", *FixtureType->Name)
361       Записывает в bAllZippedSuccessfully значение false
362       Переходит к следующей итерации — continue;
365   Иначе
367     Объявляет — UDMXImportGDTF* DMXImportGDTF = FixtureType->GDTFSource.LoadSynchronous();
368     Если (!DMXImportGDTF)
370       Вызывает UE_LOGF(LogDMXEditor, Warning, "Cannot export Fixture Type '%ls' to MVR, but the Fixture Type has a DMX Import Type which is not GDTF.", *FixtureType->Name)
371       Переходит к следующей итерации — continue;
374     Объявляет — UDMXGDTFAssetImportData* GDTFAssetImportData = DMXImportGDTF->GetGDTFAssetImportData();
375     Если (!ensureAlwaysMsgf(GDTFAssetImportData, TEXT("Missing default GDTF Asset Import Data subobject in GDTF.")))
377       Переходит к следующей итерации — continue;
380     Объявляет — const TArray64<uint8>& RawSourceData = RefreshSourceDataAndFixtureType(*FixtureType, *GDTFAssetImportData);
381     Если (!RawSourceData.IsEmpty())
383       Объявляет — const FString GDTFFilename = FPaths::GetCleanFilename(GDTFAssetImportData->GetFilePathAndName());
384       Вызывает Zip->AddFile(GDTFFilename, GDTFAssetImportData->GetRawSourceData())
386     Иначе
388       Записывает в bAllZippedSuccessfully значение false
389       Объявляет — const UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(GDTFAssetImportData->GetOuter());
390       Вызывает UE_LOGF(LogDMXEditor, Error, "Cannot export '%ls' to MVR File. The asset is missing source data.", GDTF ? *GDTF->GetName() : TEXT("Invalid GDTF Asset"))
395 Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectory(*TempGDTFDir)
397 Возвращает bAllZippedSuccessfully
```

<a id="sym-866773"></a>

## UE::DMX::FDMXMVRExporter::ZipThirdPartyData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 400 · function

```
void UE::DMX::FDMXMVRExporter::ZipThirdPartyData(const TSharedRef<FDMXZipper> & Zip,const UDMXMVRGeneralSceneDescription * GeneralSceneDescription)
```

AST · строки 400–431

```
402 Объявляет — const UDMXMVRAssetImportData* AssetImportData = GeneralSceneDescription->GetMVRAssetImportData();
403 Если (!AssetImportData)
405   Завершает вызов без значения
408 Если (AssetImportData && AssetImportData->GetRawSourceData().Num() > 0)
410   Объявляет — const TSharedRef<FDMXZipper> SourceZip = MakeShared<FDMXZipper>();
411   Если (SourceZip->LoadFromData(AssetImportData->GetRawSourceData()))
413     Перебор — for (const FString& SourceFileName : SourceZip->GetFiles())
416       Объявляет — constexpr TCHAR GeneralSceneDescriptionFileName[] = TEXT("GeneralSceneDescription.xml");
417       Объявляет — constexpr TCHAR GDTFExtension[] = TEXT("gdtf");
418       Если (SourceFileName.EndsWith(GeneralSceneDescriptionFileName) || FPaths::GetExtension(SourceFileName) == GDTFExtension)
420         Переходит к следующей итерации — continue;
423       Объявляет — TArray64<uint8> SourceFileData;
424       Если (SourceZip->GetFileContent(SourceFileName, SourceFileData))
426         Вызывает Zip->AddFile(SourceFileName, SourceFileData)
```

<a id="sym-866774"></a>

## UE::DMX::FDMXMVRExporter::CreateSourceGeneralSceneDescriptionXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 433 · function

```
const TSharedPtr<FXmlFile> UE::DMX::FDMXMVRExporter::CreateSourceGeneralSceneDescriptionXmlFile(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription) const
```

AST · строки 433–467

```
435 Объявляет — const UDMXMVRAssetImportData* AssetImportData = GeneralSceneDescription->GetMVRAssetImportData();
436 Если (!AssetImportData)
438   Возвращает nullptr
441 Если (AssetImportData->GetRawSourceData().IsEmpty())
443   Возвращает nullptr
446 Объявляет — const TSharedRef<FDMXZipper> DMXZipper = MakeShared<FDMXZipper>();
447 Если (!DMXZipper->LoadFromData(AssetImportData->GetRawSourceData()))
449   Возвращает nullptr
452 Объявляет — constexpr TCHAR GeneralSceneDescriptionFilename[] = TEXT("GeneralSceneDescription.xml");
453 Объявляет — FDMXZipper::FDMXScopedUnzipToTempFile UnzipTempFileScope(DMXZipper, GeneralSceneDescriptionFilename);
455 Если (UnzipTempFileScope.TempFilePathAndName.IsEmpty())
457   Возвращает nullptr
460 Объявляет — const TSharedRef<FXmlFile> XmlFile = MakeShared<FXmlFile>();
461 Если (!XmlFile->LoadFile(UnzipTempFileScope.TempFilePathAndName))
463   Возвращает nullptr
466 Возвращает XmlFile
```

<a id="sym-866775"></a>

## UE::DMX::FDMXMVRExporter::RefreshSourceDataAndFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.cpp, строка 469 · function

```
const TArray64<uint8> & UE::DMX::FDMXMVRExporter::RefreshSourceDataAndFixtureType(UDMXEntityFixtureType & FixtureType,UDMXGDTFAssetImportData & InOutGDTFAssetImportData) const
```

Границы Ctags · строки 469–547

```
471 Объявляет — const UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(InOutGDTFAssetImportData.GetOuter());
472 Если (!InOutGDTFAssetImportData.GetRawSourceData().IsEmpty() || !GDTF)
474   Возвращает InOutGDTFAssetImportData.GetRawSourceData()
477 Объявляет — static bool bAskForReloadAgain = true;
478 Объявляет — static EAppReturnType::Type MessageDialogResult = EAppReturnType::Yes;
480 Если (bAskForReloadAgain)
482   Объявляет — static const FText MessageTitle = LOCTEXT("NoGDTFSourceAvailableTitle", "Trying to use old GDTF asset.");
483   Объявляет — static const FText Message = FText::Format(LOCTEXT("NoGDTFSourceAvailableMessage", "Insufficient data to export '{0}' to MVR file. The GDTF asset was created prior to UE5.1. Do you want to reload the source GDTF?"), FText::FromString(GDTF->GetName()));
484   Записывает в MessageDialogResult значение FMessageDialog::Open(EAppMsgType::YesNoYesAllNoAll, Message, MessageTitle)
486   Если (MessageDialogResult == EAppReturnType::YesAll || MessageDialogResult == EAppReturnType::NoAll)
488     Записывает в bAskForReloadAgain значение false
492 Если (MessageDialogResult == EAppReturnType::YesAll || MessageDialogResult == EAppReturnType::Yes)
494   Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
496   Если (DesktopPlatform)
498     Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
499     Если (!ensureAlwaysMsgf(EditorSettings, TEXT("Unexpected cannot access DMX Editor Settings CDO.")))
501       Возвращает InOutGDTFAssetImportData.GetRawSourceData()
504     Объявляет — TArray<FString> Filenames;
505     Если (!InOutGDTFAssetImportData.GetSourceData().SourceFiles.IsEmpty() && FPaths::FileExists(InOutGDTFAssetImportData.GetFilePathAndName()))
508       Вызывает Filenames.Add(InOutGDTFAssetImportData.GetFilePathAndName())
510     Иначе
512       Вызывает DesktopPlatform->OpenFileDialog( nullptr, FText::Format(LOCTEXT("OpenGDTFTitle", "Choose a GDTF file for '%s'."), FText::FromString(GDTF->GetName())).ToString(), EditorSettings->LastGDTFImportPath, TEXT(""), TEXT("General Scene Description (*.gdtf)|*.gdtf"), EFileDialogFlags::None, Filenames )
523     Если (Filenames.Num() > 0)
525       Записывает в EditorSettings->LastGDTFImportPath значение FPaths::GetPath(Filenames[0])
527       Вызывает InOutGDTFAssetImportData.PreEditChange(nullptr)
528       Вызывает InOutGDTFAssetImportData.SetSourceFile(Filenames[0])
529       Вызывает InOutGDTFAssetImportData.PostEditChange()
531       Объявляет — using namespace UE::DMX::GDTF;
532       Объявляет — constexpr bool bUpdateFixtureTypeName = true;
533       Вызывает FDMXGDTFToFixtureTypeConverter::ConvertGDTF(FixtureType, *GDTF, bUpdateFixtureTypeName)
535       Если (InOutGDTFAssetImportData.GetRawSourceData().Num() == 0)
537         Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ReloadGDTFFailure", "Failed to update GDTF '{0}' from '{1}."), FText::FromString(GDTF->GetName()), FText::FromString(Filenames[0])));
538         Записывает в NotificationInfo.ExpireDuration значение 10.f
540         Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
546 Возвращает InOutGDTFAssetImportData.GetRawSourceData()
```

<a id="sym-866776"></a>

## UE::DMX::FDMXMVRExporter::Export

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 26 · prototype

```
void UE::DMX::FDMXMVRExporter::Export(UDMXLibrary * DMXLibrary,const FString & DesiredName=TEXT (""))
```

[Разбор связанной реализации](symbols-0867.md#sym-866764)

Комментарий исходника

```
Exports the DMX Library as MVR File
```

<a id="sym-866777"></a>

## UE::DMX::FDMXMVRExporter::ExportInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 30 · prototype

```
void UE::DMX::FDMXMVRExporter::ExportInternal(UDMXLibrary * InDMXLibrary,const FString & InDesiredName,FText & OutErrorReason,FString & OutFilePathAndName)
```

[Разбор связанной реализации](symbols-0867.md#sym-866765)

Комментарий исходника

```
Exports the DMX Library as MVR File. If OutErrorReason is not empty there were issues with the export.
```

<a id="sym-866778"></a>

## UE::DMX::FDMXMVRExporter::UpdateExportOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 33 · prototype

```
void UE::DMX::FDMXMVRExporter::UpdateExportOptions(const UDMXLibrary & DMXLibrary) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866767)

Комментарий исходника

```
Updates the MVR export options. Returns false if the import was canceled
```

<a id="sym-866779"></a>

## UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 36 · prototype

```
TMap<const UDMXComponent *,const AActor * > UE::DMX::FDMXMVRExporter::GetDMXComponentToActorMap() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866768)

Комментарий исходника

```
Builds the DMX component to actor map
```

<a id="sym-866780"></a>

## UE::DMX::FDMXMVRExporter::ZipGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 39 · prototype

```
bool UE::DMX::FDMXMVRExporter::ZipGeneralSceneDescription(const TSharedRef<FDMXZipper> & Zip,const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,FText & OutErrorReason)
```

[Разбор связанной реализации](symbols-0867.md#sym-866771)

Комментарий исходника

```
Zips the GeneralSceneDescription.xml
```

<a id="sym-866781"></a>

## UE::DMX::FDMXMVRExporter::ZipGDTFs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 42 · prototype

```
bool UE::DMX::FDMXMVRExporter::ZipGDTFs(const TSharedRef<FDMXZipper> & Zip,UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866772)

Комментарий исходника

```
Zips the GDTFs from the Library
```

<a id="sym-866782"></a>

## UE::DMX::FDMXMVRExporter::ZipThirdPartyData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 45 · prototype

```
void UE::DMX::FDMXMVRExporter::ZipThirdPartyData(const TSharedRef<FDMXZipper> & Zip,const UDMXMVRGeneralSceneDescription * GeneralSceneDescription)
```

[Разбор связанной реализации](symbols-0867.md#sym-866773)

Комментарий исходника

```
Zips 3rd Party Data from the MVR Asset Import Data
```

<a id="sym-866783"></a>

## UE::DMX::FDMXMVRExporter::CreateSourceGeneralSceneDescriptionXmlFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 48 · prototype

```
const TSharedPtr<FXmlFile> UE::DMX::FDMXMVRExporter::CreateSourceGeneralSceneDescriptionXmlFile(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866774)

Комментарий исходника

```
Creates an General Scene Description Xml File from the MVR Source, as it was imported
```

<a id="sym-866784"></a>

## UE::DMX::FDMXMVRExporter::RefreshSourceDataAndFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRExporter.h, строка 54 · prototype

```
const TArray64<uint8> & UE::DMX::FDMXMVRExporter::RefreshSourceDataAndFixtureType(UDMXEntityFixtureType & FixtureType,UDMXGDTFAssetImportData & InOutGDTFAssetImportData) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866775)

Комментарий исходника

```
Gets raw source data or creates (possibly empty) source data where the source data is not present.
Prior 5.1 there was no source data stored. Offers a dialog to load missing data
```

<a id="sym-866785"></a>

## FDMXXmlMergeUtility::Merge

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 17 · function

```
TSharedPtr<FXmlFile> FDMXXmlMergeUtility::Merge(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,const TSharedRef<FXmlFile> & OtherXml)
```

AST · строки 17–23

```
19 Вызывает checkf(GeneralSceneDescription, TEXT("Invalid General Scene Description provided when trying to merge MVR data"))
21 Объявляет — FDMXXmlMergeUtility Instance;
22 Возвращает Instance.MergeInternal(GeneralSceneDescription, OtherXml)
```

<a id="sym-866786"></a>

## FDMXXmlMergeUtility::MergeInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 26 · function

```
TSharedPtr<FXmlFile> FDMXXmlMergeUtility::MergeInternal(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,const TSharedRef<FXmlFile> & OtherXml)
```

AST · строки 26–104

```
28 Объявляет — TSharedPtr<FXmlFile> GeneralSceneDescriptionXml = GeneralSceneDescription->CreateXmlFile();
29 Если (!GeneralSceneDescriptionXml.IsValid() || !OtherXml->GetRootNode())
31   Возвращает nullptr
34 Объявляет — FXmlNode* RootNode = GeneralSceneDescriptionXml->GetRootNode();
35 Если (!RootNode)
37   Возвращает GeneralSceneDescriptionXml
41 Объявляет — const TArray<FXmlNode*> AdditionalDataNodes = AcquireAdditionalData(OtherXml);
42 Если (AdditionalDataNodes.Num() > 0)
44   Объявляет — constexpr TCHAR UserDataTag[] = TEXT("UserData");
45   Объявляет — FXmlNode* UserDataNode = RootNode->FindChildNode(UserDataTag);
46   Если (!UserDataNode)
48     Вызывает RootNode->AppendChildNode(UserDataTag)
50     Записывает в UserDataNode значение RootNode->GetChildrenNodes().Last()
52   Вызывает check(UserDataNode)
54   Перебор — for (FXmlNode* AdditionalDataNode : AdditionalDataNodes)
56     Вызывает AddXmlNodeWithChildren(UserDataNode, AdditionalDataNode)
61 Объявляет — FXmlNode* SceneNode = GetSceneNode(GeneralSceneDescriptionXml.ToSharedRef());
62 Если (!SceneNode)
64   Объявляет — constexpr TCHAR SceneTag[] = TEXT("Scene");
65   Вызывает RootNode->AppendChildNode(SceneTag)
67   Записывает в SceneNode значение RootNode->GetChildrenNodes().Last()
69 Вызывает check(SceneNode)
71 Объявляет — const FXmlNode* OtherSceneNode = GetSceneNode(OtherXml);
72 Если (!OtherSceneNode)
74   Возвращает GeneralSceneDescriptionXml
78 Если (SceneNode && OtherSceneNode)
80   Вызывает MergeScenes(GeneralSceneDescription, SceneNode, OtherSceneNode)
84 Объявляет — const FXmlNode* AdditionalAUXDataNode = AcquireAdditionalAUXData(OtherXml);
85 Если (AdditionalAUXDataNode)
87   Объявляет — constexpr TCHAR AUXDataTag[] = TEXT("AUXData");
88   Объявляет — FXmlNode* AUXDataNode = SceneNode->FindChildNode(AUXDataTag);
89   Если (!AUXDataNode)
91     Вызывает RootNode->AppendChildNode(AUXDataTag)
93     Записывает в AUXDataNode значение RootNode->GetChildrenNodes().Last()
95   Вызывает check(AUXDataNode)
97   Перебор — for (const FXmlNode* AdditionalAUXDataChild : AUXDataNode->GetChildrenNodes())
99     Вызывает AddXmlNodeWithChildren(AUXDataNode, AdditionalAUXDataChild)
103 Возвращает GeneralSceneDescriptionXml
```

<a id="sym-866787"></a>

## FDMXXmlMergeUtility::AcquireAdditionalData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 106 · function

```
TArray<FXmlNode * > FDMXXmlMergeUtility::AcquireAdditionalData(const TSharedRef<FXmlFile> & Xml)
```

AST · строки 106–140

```
108 Объявляет — TArray<FXmlNode*> Result;
109 Объявляет — const FXmlNode* RootNode = Xml->GetRootNode();
110 Если (!RootNode)
112   Возвращает Result
115 Объявляет — constexpr TCHAR UserDataTag[] = TEXT("UserData");
116 Объявляет — const FXmlNode* UserDataNode = RootNode->FindChildNode(UserDataTag);
117 Если (!UserDataNode)
119   Возвращает Result
123 Записывает в Result значение UserDataNode->GetChildrenNodes()
126 Вызывает Result.RemoveAll([](const FXmlNode* Node) { constexpr TCHAR ProviderAttributeName[] = TEXT("provider"); const FString Provider = Node->GetAttribute(ProviderAttributeName); if (Provider == UDMXMVRUnrealEngineDataNode::ProviderNameUnrealEngine) { return true; } return false; })
139 Возвращает Result
```

<a id="sym-866788"></a>

## FDMXXmlMergeUtility::AcquireAdditionalData::__anon28beaa810102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 127 · function

```
FDMXXmlMergeUtility::AcquireAdditionalData::__anon28beaa810102(const FXmlNode* Node)
```

Лямбда AST · строки 127–137

```
126 Захват лямбды — []
128 Объявляет — constexpr TCHAR ProviderAttributeName[] = TEXT("provider");
129 Объявляет — const FString Provider = Node->GetAttribute(ProviderAttributeName);
131 Если (Provider == UDMXMVRUnrealEngineDataNode::ProviderNameUnrealEngine)
133   Возвращает true
136 Возвращает false
```

<a id="sym-866789"></a>

## FDMXXmlMergeUtility::AcquireAdditionalAUXData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 142 · function

```
const FXmlNode * FDMXXmlMergeUtility::AcquireAdditionalAUXData(const TSharedRef<FXmlFile> & Xml)
```

AST · строки 142–152

```
144 Объявляет — const FXmlNode* SceneNode = GetSceneNode(Xml);
145 Если (!SceneNode)
147   Возвращает nullptr
150 Объявляет — constexpr TCHAR AUXDataTag[] = TEXT("AUXData");
151 Возвращает SceneNode->FindChildNode(AUXDataTag)
```

<a id="sym-866790"></a>

## FDMXXmlMergeUtility::MergeScenes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 154 · function

```
void FDMXXmlMergeUtility::MergeScenes(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,FXmlNode * InOutPrimarySceneNode,const FXmlNode * InSecondarySceneNode)
```

AST · строки 154–177

```
156 Вызывает checkf(InOutPrimarySceneNode->GetTag() == TEXT("scene") && InSecondarySceneNode->GetTag() == TEXT("scene"), TEXT("Trying to merge scene nodes, but nodes are '%s' and '%s' nodes."), *InOutPrimarySceneNode->GetTag(), *InSecondarySceneNode->GetTag())
159 Объявляет — constexpr TCHAR FixtureTagToIgnore[] = TEXT("Fixture");
162 Объявляет — constexpr TCHAR LayersTag[] = TEXT("Layers");
163 Объявляет — const FXmlNode* PrimaryLayersNode = InOutPrimarySceneNode->FindChildNode(LayersTag);
164 Объявляет — const FXmlNode* SecondaryLayersNode = InSecondarySceneNode->FindChildNode(LayersTag);
165 Если (!PrimaryLayersNode && SecondaryLayersNode)
167   Вызывает AddXmlNodeWithChildren(InOutPrimarySceneNode, SecondaryLayersNode, FixtureTagToIgnore)
168   Завершает вызов без значения
172 Вызывает checkf(PrimaryLayersNode, TEXT("Primary scene node has no layers node, but cases where there is no layers node should already have been handled."))
173 Перебор — for (const FXmlNode* SecondaryChildNode : InSecondarySceneNode->GetChildrenNodes())
175   Вызывает AddXmlNodeWithChildren(InOutPrimarySceneNode, SecondaryChildNode, FixtureTagToIgnore)
```

<a id="sym-866791"></a>

## FDMXXmlMergeUtility::GetFixtureUUIDs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 179 · function

```
TArray<FGuid> FDMXXmlMergeUtility::GetFixtureUUIDs(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription)
```

AST · строки 179–192

```
181 Вызывает check(GeneralSceneDescription)
183 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
184 Вызывает GeneralSceneDescription->GetFixtureNodes(FixtureNodes)
186 Объявляет — TArray<FGuid> Result;
187 Перебор — for (UDMXMVRFixtureNode* FixtureNode : FixtureNodes)
189   Вызывает Result.Add(FixtureNode->UUID)
191 Возвращает Result
```

<a id="sym-866792"></a>

## FDMXXmlMergeUtility::GetSceneNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 194 · function

```
FXmlNode * FDMXXmlMergeUtility::GetSceneNode(const TSharedRef<FXmlFile> & Xml)
```

AST · строки 194–204

```
196 Объявляет — FXmlNode* RootNode = Xml->GetRootNode();
197 Если (!RootNode)
199   Возвращает nullptr
202 Объявляет — constexpr TCHAR ScenenTag[] = TEXT("Scene");
203 Возвращает RootNode->FindChildNode(ScenenTag)
```

<a id="sym-866793"></a>

## FDMXXmlMergeUtility::AddXmlNodeWithChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 206 · function

```
void FDMXXmlMergeUtility::AddXmlNodeWithChildren(FXmlNode * ParentTarget,const FXmlNode * ChildToAdd,const FString & IgnoredTag)
```

AST · строки 206–234

```
209 Если (ChildToAdd->GetTag() == IgnoredTag)
211   Завершает вызов без значения
214 Объявляет — FXmlNode* ExistingNode = FindMatchingMVRNode(ParentTarget, ChildToAdd);
215 Если (ExistingNode)
217   Перебор — for (const FXmlNode* ChildNode : TArray<const FXmlNode*>(ChildToAdd->GetChildrenNodes()))
219     Вызывает AddXmlNodeWithChildren(ExistingNode, ChildNode, IgnoredTag)
222 Иначе
224   Вызывает ParentTarget->AppendChildNode(ChildToAdd->GetTag(), ChildToAdd->GetContent(), ChildToAdd->GetAttributes())
225   Объявляет — FXmlNode* NewNode = ParentTarget->GetChildrenNodes().Last();
226   Вызывает checkf(NewNode, TEXT("Expected a new node being added to Parent, but the last node is null"))
229   Перебор — for (const FXmlNode* ChildNode : TArray<const FXmlNode*>(ChildToAdd->GetChildrenNodes()))
231     Вызывает AddXmlNodeWithChildren(NewNode, ChildNode, IgnoredTag)
```

<a id="sym-866794"></a>

## FDMXXmlMergeUtility::FindMatchingMVRNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 236 · function

```
FXmlNode * FDMXXmlMergeUtility::FindMatchingMVRNode(const FXmlNode * ParentNode,const FXmlNode * OtherChild)
```

AST · строки 236–319

```
238 Объявляет — const TArray<FXmlNode*> ChildNodes = ParentNode->GetChildrenNodes();
239 Объявляет — FXmlNode* const* MatchingNodePtr = nullptr;
242 Объявляет — constexpr TCHAR UUIDAttributeName[] = TEXT("UUID");
243 Объявляет — const FString OtherChildUUIDString = OtherChild->GetAttribute(UUIDAttributeName);
244 Объявляет — FGuid OtherChildUUID;
245 Если (FGuid::Parse(OtherChildUUIDString, OtherChildUUID))
247   Записывает в MatchingNodePtr значение Algo::FindByPredicate(ChildNodes, [UUIDAttributeName, &OtherChildUUID](const FXmlNode* Child) { const FString ChildUUIDString = Child->GetAttribute(UUIDAttributeName); FGuid ChildUUID; if (FGuid::Parse(ChildUUIDString, ChildUUID)) { if (ChildUUID == OtherChildUUID) { return true; } } return false; })
265 Если (!MatchingNodePtr)
267   Объявляет — constexpr TCHAR ProviderTag[] = TEXT("provider");
268   Объявляет — const FString OtherProvider = OtherChild->GetAttribute(ProviderTag);
270   Если (!OtherProvider.IsEmpty())
272     Записывает в MatchingNodePtr значение Algo::FindByPredicate(ChildNodes, [ProviderTag, &OtherProvider](const FXmlNode* Child) { const FString Provider = Child->GetAttribute(ProviderTag); if (Provider == OtherProvider) { return true; } return false; })
286 Если (!MatchingNodePtr)
288   Записывает в MatchingNodePtr значение Algo::FindByPredicate(ChildNodes, [OtherChild](const FXmlNode* Child) { constexpr TCHAR ProviderTag[] = TEXT("provider"); constexpr TCHAR LayersTag[] = TEXT("Layers"); constexpr TCHAR LayerTag[] = TEXT("Layer"); constexpr TCHAR ChildListTag[] = TEXT("ChildList"); constexpr TCHAR GroupObjectTag[] = TEXT("GroupObject"); const FString& ChildTag = Child->GetTag(); if (ChildTag == ProviderTag || ChildTag == LayersTag || ChildTag == LayerTag || ChildTag == ChildListTag || ChildTag == GroupObjectTag) { if (Child->GetTag() == OtherChild->GetTag()) { return true; } } return false; })
313 Если (MatchingNodePtr)
315   Возвращает *MatchingNodePtr
318 Возвращает nullptr
```

<a id="sym-866795"></a>

## FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 248 · function

```
FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810202(const FXmlNode* Child)
```

Лямбда AST · строки 248–261

```
247 Захват лямбды — [UUIDAttributeName, &OtherChildUUID]
249 Объявляет — const FString ChildUUIDString = Child->GetAttribute(UUIDAttributeName);
251 Объявляет — FGuid ChildUUID;
252 Если (FGuid::Parse(ChildUUIDString, ChildUUID))
254   Если (ChildUUID == OtherChildUUID)
256     Возвращает true
260 Возвращает false
```

<a id="sym-866796"></a>

## FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 273 · function

```
FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810302(const FXmlNode* Child)
```

Лямбда AST · строки 273–281

```
272 Захват лямбды — [ProviderTag, &OtherProvider]
274 Объявляет — const FString Provider = Child->GetAttribute(ProviderTag);
275 Если (Provider == OtherProvider)
277   Возвращает true
280 Возвращает false
```

<a id="sym-866797"></a>

## FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.cpp, строка 289 · function

```
FDMXXmlMergeUtility::FindMatchingMVRNode::__anon28beaa810402(const FXmlNode* Child)
```

Лямбда AST · строки 289–310

```
288 Захват лямбды — [OtherChild]
290 Объявляет — constexpr TCHAR ProviderTag[] = TEXT("provider");
291 Объявляет — constexpr TCHAR LayersTag[] = TEXT("Layers");
292 Объявляет — constexpr TCHAR LayerTag[] = TEXT("Layer");
293 Объявляет — constexpr TCHAR ChildListTag[] = TEXT("ChildList");
294 Объявляет — constexpr TCHAR GroupObjectTag[] = TEXT("GroupObject");
296 Объявляет — const FString& ChildTag = Child->GetTag();
297 Если (ChildTag == ProviderTag || ChildTag == LayersTag || ChildTag == LayerTag || ChildTag == ChildListTag || ChildTag == GroupObjectTag)
303   Если (Child->GetTag() == OtherChild->GetTag())
305     Возвращает true
309 Возвращает false
```

<a id="sym-866798"></a>

## FDMXXmlMergeUtility::Merge

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 19 · prototype

```
TSharedPtr<FXmlFile> FDMXXmlMergeUtility::Merge(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,const TSharedRef<FXmlFile> & OtherXml)
```

[Разбор связанной реализации](symbols-0867.md#sym-866785)

Комментарий исходника

```
Merges the secondary General Scene Description Xml into the GeneralSceneDescription from engine. Returns an Xml File of the merged files or nullptr if data couldn't be merged.
```

<a id="sym-866799"></a>

## FDMXXmlMergeUtility::MergeInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 23 · prototype

```
TSharedPtr<FXmlFile> FDMXXmlMergeUtility::MergeInternal(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,const TSharedRef<FXmlFile> & OtherXml)
```

[Разбор связанной реализации](symbols-0867.md#sym-866786)

Комментарий исходника

```
Merges two General Scene Description Xmls
```

<a id="sym-866800"></a>

## FDMXXmlMergeUtility::AcquireAdditionalData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 26 · prototype

```
TArray<FXmlNode * > FDMXXmlMergeUtility::AcquireAdditionalData(const TSharedRef<FXmlFile> & Xml)
```

[Разбор связанной реализации](symbols-0867.md#sym-866787)

Комментарий исходника

```
Acquires additional Data nodes, considering the UnrealEngineDataNode already being present
```

<a id="sym-866801"></a>

## FDMXXmlMergeUtility::AcquireAdditionalAUXData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 29 · prototype

```
const FXmlNode * FDMXXmlMergeUtility::AcquireAdditionalAUXData(const TSharedRef<FXmlFile> & Xml)
```

[Разбор связанной реализации](symbols-0867.md#sym-866789)

Комментарий исходника

```
Acquires additional AUXData nodes (child of Scene)
```

<a id="sym-866802"></a>

## FDMXXmlMergeUtility::MergeScenes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 32 · prototype

```
void FDMXXmlMergeUtility::MergeScenes(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription,FXmlNode * InOutPrimarySceneNode,const FXmlNode * InSecondarySceneNode)
```

[Разбор связанной реализации](symbols-0867.md#sym-866790)

Комментарий исходника

```
Merges the secondary scene into the primary
```

<a id="sym-866803"></a>

## FDMXXmlMergeUtility::GetFixtureUUIDs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 35 · prototype

```
TArray<FGuid> FDMXXmlMergeUtility::GetFixtureUUIDs(const UDMXMVRGeneralSceneDescription * GeneralSceneDescription)
```

[Разбор связанной реализации](symbols-0867.md#sym-866791)

Комментарий исходника

```
Acquires additional AUXData nodes (child of Scene)
```

<a id="sym-866804"></a>

## FDMXXmlMergeUtility::GetSceneNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 38 · prototype

```
FXmlNode * FDMXXmlMergeUtility::GetSceneNode(const TSharedRef<FXmlFile> & Xml)
```

[Разбор связанной реализации](symbols-0867.md#sym-866792)

Комментарий исходника

```
Returns the scene node of the GeneralSceneDescription Xml File
```

<a id="sym-866805"></a>

## FDMXXmlMergeUtility::AddXmlNodeWithChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 41 · prototype

```
void FDMXXmlMergeUtility::AddXmlNodeWithChildren(FXmlNode * ParentTarget,const FXmlNode * ChildToAdd,const FString & IgnoredTag=FString ())
```

[Разбор связанной реализации](symbols-0867.md#sym-866793)

Комментарий исходника

```
Adds source node to target with all its children. Optionaly ignores Nodes that specify a Tag
```

<a id="sym-866806"></a>

## FDMXXmlMergeUtility::FindMatchingMVRNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXMVRXmlMergeUtility.h, строка 44 · prototype

```
FXmlNode * FDMXXmlMergeUtility::FindMatchingMVRNode(const FXmlNode * ParentNode,const FXmlNode * Child)
```

[Разбор связанной реализации](symbols-0867.md#sym-866794)

Комментарий исходника

```
Tries ot find a Node in Parent (of Xml File A) that matches Child (of Xml File B)
```

<a id="sym-866807"></a>

## UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::ConvertUnrealToGDTFAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXUnrealToGDTFAttributeConversion.h, строка 15 · function

```
FName UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::ConvertUnrealToGDTFAttribute(const FName & InUnrealAttribute)
```

AST · строки 15–42

```
18 Объявляет — FString CleanAttribute;
19 Объявляет — FString TrailingNumberString;
21 Объявляет — const FRegexPattern RegexPattern(TEXT("(f\\d+oo)(\\d+)$"));
22 Объявляет — FRegexMatcher RegexMatcher(RegexPattern, InUnrealAttribute.ToString());
23 Если (RegexMatcher.FindNext())
25   Записывает в CleanAttribute значение *RegexMatcher.GetCaptureGroup(0)
26   Записывает в TrailingNumberString значение RegexMatcher.GetCaptureGroup(1)
28 Иначе
30   Записывает в CleanAttribute значение InUnrealAttribute.ToString()
33 Объявляет — const FName* AttributeNamePtr = UnrealToGDTFAttributeMap.Find(*CleanAttribute);
34 Если (AttributeNamePtr)
36   Возвращает *((*AttributeNamePtr).ToString() + TrailingNumberString)
38 Иначе
40   Возвращает InUnrealAttribute
```

<a id="sym-866808"></a>

## UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetPrettyFromGDTFAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXUnrealToGDTFAttributeConversion.h, строка 44 · function

```
FName UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetPrettyFromGDTFAttribute(const FName & InGDTFAttribute)
```

AST · строки 44–55

```
46 Объявляет — const FName* PrettyPtr = GDTFAttributeToPrettyMap.Find(InGDTFAttribute);
47 Если (PrettyPtr)
49   Возвращает (*PrettyPtr)
51 Иначе
53   Возвращает InGDTFAttribute
```

<a id="sym-866809"></a>

## UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetFeatureGroupForGDTFAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXUnrealToGDTFAttributeConversion.h, строка 58 · function

```
FName UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetFeatureGroupForGDTFAttribute(const FName & InGDTFAttribute)
```

AST · строки 58–69

```
60 Объявляет — const TTuple<FName, FName>* FeaturePairPtr = GDTFAttributeToFeatureMap.Find(InGDTFAttribute);
61 Если (FeaturePairPtr)
63   Возвращает (*FeaturePairPtr).Key
65 Иначе
67   Возвращает "Control"
```

<a id="sym-866810"></a>

## UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetFeatureForGDTFAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Exporters/DMXUnrealToGDTFAttributeConversion.h, строка 72 · function

```
FName UE::DMX::GDTF::FDMXUnrealToGDTFAttributeConversion::GetFeatureForGDTFAttribute(const FName & InGDTFAttribute)
```

AST · строки 72–83

```
74 Объявляет — const TPair<FName, FName>* FeaturePairPtr = GDTFAttributeToFeatureMap.Find(InGDTFAttribute);
75 Если (FeaturePairPtr)
77   Возвращает (*FeaturePairPtr).Value
79 Иначе
81   Возвращает "Control"
```

<a id="sym-866811"></a>

## UDMXEditorFactoryNew::UDMXEditorFactoryNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXEditorFactoryNew.cpp, строка 28 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXEditorFactoryNew::UDMXEditorFactoryNew()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-866812"></a>

## UDMXEditorFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXEditorFactoryNew.cpp, строка 32 · function

```
UObject * UDMXEditorFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 32–46

```
34 Объявляет — UDMXLibrary* DMXLibrary = nullptr;
35 Если (ensure(SupportedClass == Class))
37   Вызывает ensure(0 != (RF_Public & Flags))
38   Записывает в DMXLibrary значение MakeNewEditor(InParent, Name, Flags)
40 Иначе
42   Вызывает UE_LOG_DMXEDITOR(Warning, TEXT("SupportedClass should be the same as New Object class"))
45 Возвращает DMXLibrary
```

<a id="sym-866813"></a>

## UDMXEditorFactoryNew::MakeNewEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXEditorFactoryNew.cpp, строка 48 · function

```
UDMXLibrary * UDMXEditorFactoryNew::MakeNewEditor(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 48–51

```
50 Возвращает NewObject<UDMXLibrary>(InParent, Name, Flags)
```

<a id="sym-866814"></a>

## UDMXGDTFImportUI::UDMXGDTFImportUI

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 25 · function

```
UDMXGDTFImportUI::UDMXGDTFImportUI()
```

AST · строки 25–30

```
26 Инициализирует — : bUseSubDirectory(false) , bImportXML(true) , bImportTextures(false) , bImportModels(false)
30 Пустое тело функции.
```

<a id="sym-866815"></a>

## UDMXGDTFImportUI::ResetToDefault

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 32 · function

```
void UDMXGDTFImportUI::ResetToDefault()
```

AST · строки 32–38

```
34 Записывает в bUseSubDirectory значение false
35 Записывает в bImportXML значение true
36 Записывает в bImportTextures значение false
37 Записывает в bImportModels значение false
```

<a id="sym-866816"></a>

## UDMXGDTFFactory::UDMXGDTFFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 40 · function

```
UDMXGDTFFactory::UDMXGDTFFactory()
```

AST · строки 40–49

```
42 Записывает в SupportedClass значение nullptr
43 Вызывает Formats.Add(TEXT("gdtf;General Device Type Format"))
45 Записывает в bCreateNew значение false
46 Записывает в bText значение false
47 Записывает в bEditorImport значение true
48 Записывает в bOperationCanceled значение false
```

<a id="sym-866817"></a>

## UDMXGDTFFactory::DoesSupportClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 51 · function

```
bool UDMXGDTFFactory::DoesSupportClass(UClass * Class)
```

AST · строки 51–54

```
53 Возвращает Class == UDMXImportGDTF::StaticClass()
```

<a id="sym-866818"></a>

## UDMXGDTFFactory::ResolveSupportedClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 56 · function

```
UClass * UDMXGDTFFactory::ResolveSupportedClass()
```

Возвращает результат UDMXImportGDTF::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UDMXImportGDTF::StaticClass()
```

<a id="sym-866819"></a>

## UDMXGDTFFactory::FactoryCreateFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 61 · function

```
UObject * UDMXGDTFFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & InFilename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST с фрагментами · строки 61–149

```
63 Объявляет — FString FileExtension = FPaths::GetExtension(InFilename);
64 Объявляет — const TCHAR* Type = *FileExtension;
66 Если (!IFileManager::Get().FileExists(*InFilename))
68   Вызывает UE_LOG_DMXEDITOR(Error, TEXT("Failed to load file '%s'"), *InFilename)
69   Возвращает nullptr
72 Вызывает ParseParms(Parms)
74 Вызывает CA_ASSUME(InParent)
76 Если (bOperationCanceled)
78   Записывает в bOutOperationCanceled значение true
79   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
80   Возвращает nullptr
83 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
85 Объявляет — UObject* ExistingObject = nullptr;
86 Если (InParent)
88   Записывает в ExistingObject значение StaticFindObject(UObject::StaticClass(), InParent, *(InName.ToString()))
89   Если (ExistingObject)
91     Записывает в bShowOptions значение false
95 Если (FParse::Param(FCommandLine::Get(), TEXT("NoDMXImportOption")))
97   Записывает в bShowOptions значение false
101 Объявляет — using namespace UE::DMX;
102 Объявляет — FDMXGDTFImportArgs ImportArgs;
104 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(InName.ToString());
105 Записывает в ImportArgs.Name значение *BaseFilename
106 Записывает в ImportArgs.Parent значение InParent
107 Записывает в ImportArgs.Filename значение InFilename
108 Записывает в ImportArgs.Flags значение Flags
111 Объявляет — bool bIsAutomated = IsAutomatedImport();
112 Объявляет — bool bShowImportDialog = bShowOptions && !bIsAutomated;
114 Записывает в ImportUI значение nullptr
115 Если (bShowImportDialog)
117   Записывает в ImportUI значение GetMutableDefault<UDMXGDTFImportUI>()
118   Записывает в bOperationCanceled значение GetOptionsFromDialog(InParent)
119   Записывает в bOutOperationCanceled значение bOperationCanceled
122 Если (bImportAll)
125   Записывает в bShowOptions значение false
128 Если (ImportUI && !ImportUI->bImportXML && !ImportUI->bImportModels && !ImportUI->bImportTextures)
130   Объявляет — const FNotificationInfo Info(LOCTEXT("NothingToimportInfo", "Skipping import of GDTF, nothing to import."));
131   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
132   Возвращает nullptr
136 Объявляет — FText OutErrorReason;
137 Объявляет — UDMXImportGDTF* GDTF = FDMXGDTFImporter::Import(*this, ImportArgs, OutErrorReason);
138 Если (!GDTF)
140   Объявляет — const FNotificationInfo Info(OutErrorReason);
141   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
143   Возвращает nullptr
146 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, GDTF)
148 Возвращает GDTF
```

<a id="sym-866820"></a>

## UDMXGDTFFactory::FactoryCanImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 151 · function

```
bool UDMXGDTFFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 151–156

```
153 Объявляет — const FString TargetExtension = FPaths::GetExtension(Filename);
155 Возвращает TargetExtension == TEXT("gdtf")
```

<a id="sym-866821"></a>

## UDMXGDTFFactory::CanReimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 158 · function

```
bool UDMXGDTFFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 158–168

```
160 Объявляет — UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(Obj);
161 Если (GDTF && GDTF->GetGDTFAssetImportData())
163   Объявляет — const FString SourceFilename = GDTF->GetGDTFAssetImportData()->GetFilePathAndName();
164   Вызывает OutFilenames.Add(SourceFilename)
165   Возвращает true
167 Возвращает false
```

<a id="sym-866822"></a>

## UDMXGDTFFactory::SetReimportPaths

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 170 · function

```
void UDMXGDTFFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 170–177

```
172 Объявляет — UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(Obj);
173 Если (GDTF && GDTF->GetGDTFAssetImportData() && ensure(NewReimportPaths.Num() == 1))
175   Вызывает GDTF->GetGDTFAssetImportData()->SetSourceFile(NewReimportPaths[0])
```

<a id="sym-866823"></a>

## UDMXGDTFFactory::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 179 · function

```
EReimportResult::Type UDMXGDTFFactory::Reimport(UObject * InObject)
```

AST · строки 179–201

```
181 Объявляет — UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(InObject);
183 Если (!GDTF || !GDTF->GetGDTFAssetImportData())
185   Возвращает EReimportResult::Failed
188 Объявляет — const FString SourceFilename = GDTF->GetGDTFAssetImportData()->GetFilePathAndName();
189 Если (!FPaths::FileExists(SourceFilename))
191   Возвращает EReimportResult::Failed
194 Объявляет — bool bOutCanceled = false;
195 Если (ImportObject(InObject->GetClass(), InObject->GetOuter(), *InObject->GetName(), RF_Public | RF_Standalone, SourceFilename, nullptr, bOutCanceled))
197   Возвращает EReimportResult::Succeeded
200 Возвращает bOutCanceled ? EReimportResult::Cancelled : EReimportResult::Failed
```

<a id="sym-866824"></a>

## UDMXGDTFFactory::GetOptionsFromDialog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.cpp, строка 203 · function

```
bool UDMXGDTFFactory::GetOptionsFromDialog(UObject * Parent)
```

AST · строки 203–252

```
205 Если (!ensureMsgf(Parent, TEXT("Trying to display import options for transient object. This is not expected.")))
207   Возвращает false
210 Объявляет — TSharedPtr<SWindow> ParentWindow;
211 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
213   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
214   Записывает в ParentWindow значение MainFrame.GetParentWindow()
218 Объявляет — const float ImportWindowWidth = 410.0f;
219 Объявляет — const float ImportWindowHeight = 750.0f;
220 Объявляет — const FVector2D ImportWindowSize = FVector2D(ImportWindowWidth, ImportWindowHeight);
222 Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
223 Объявляет — const FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
224 Объявляет — const FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
226 Объявляет — const FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - ImportWindowSize) / 2.0f);
228 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("GDTFImportOpionsTitle", "GDTF Import Options")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::None) .ClientSize(ImportWindowSize) .ScreenPosition(WindowPosition);
235 Объявляет — using namespace UE::DMX;
236 Объявляет — TSharedPtr<SDMXGDTFOptionWindow> OptionWindow;
237 Вызывает Window->SetContent ( SAssignNew(OptionWindow, SDMXGDTFOptionWindow) .ImportUI(ImportUI) .WidgetWindow(Window) .FullPath(FText::FromString(Parent->GetPathName())) .MaxWindowHeight(ImportWindowHeight) .MaxWindowWidth(ImportWindowWidth) )
247 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
249 Записывает в bImportAll значение OptionWindow->ShouldImportAll()
251 Возвращает OptionWindow->ShouldImport()
```

<a id="sym-866825"></a>

## UDMXGDTFFactory::UDMXGDTFFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 22 · prototype

```
UDMXGDTFFactory::UDMXGDTFFactory()
```

[Разбор связанной реализации](symbols-0867.md#sym-866816)

<a id="sym-866826"></a>

## UDMXGDTFFactory::DoesSupportClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 25 · prototype

```
bool UDMXGDTFFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0867.md#sym-866817)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-866827"></a>

## UDMXGDTFFactory::ResolveSupportedClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 26 · prototype

```
UClass * UDMXGDTFFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0867.md#sym-866818)

<a id="sym-866828"></a>

## UDMXGDTFFactory::FactoryCreateFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 27 · prototype

```
UObject * UDMXGDTFFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0867.md#sym-866819)

<a id="sym-866829"></a>

## UDMXGDTFFactory::FactoryCanImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 28 · prototype

```
bool UDMXGDTFFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0867.md#sym-866820)

<a id="sym-866830"></a>

## UDMXGDTFFactory::CanReimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 32 · prototype

```
bool UDMXGDTFFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0867.md#sym-866821)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-866831"></a>

## UDMXGDTFFactory::SetReimportPaths

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 33 · prototype

```
void UDMXGDTFFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0867.md#sym-866822)

<a id="sym-866832"></a>

## UDMXGDTFFactory::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 34 · prototype

```
EReimportResult::Type UDMXGDTFFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0867.md#sym-866823)

<a id="sym-866833"></a>

## UDMXGDTFFactory::GetOptionsFromDialog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFFactory.h, строка 39 · prototype

```
bool UDMXGDTFFactory::GetOptionsFromDialog(UObject * Parent)
```

[Разбор связанной реализации](symbols-0867.md#sym-866824)

Комментарий исходника

```
Shows an options dialog that initializes members. If false is returned, the import should be canceled
```

<a id="sym-866834"></a>

## UDMXGDTFImportUI::UDMXGDTFImportUI

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImportUI.h, строка 17 · prototype

```
UDMXGDTFImportUI::UDMXGDTFImportUI()
```

[Разбор связанной реализации](symbols-0867.md#sym-866814)

<a id="sym-866835"></a>

## UDMXGDTFImportUI::ResetToDefault

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImportUI.h, строка 19 · prototype

```
void UDMXGDTFImportUI::ResetToDefault()
```

[Разбор связанной реализации](symbols-0867.md#sym-866815)

<a id="sym-866836"></a>

## UE::DMX::FDMXGDTFImporter::Import

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.cpp, строка 16 · function

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::Import(const UDMXGDTFFactory & InImportFactory,const FDMXGDTFImportArgs & ImportArgs,FText & OutErrorReason)
```

AST · строки 16–20

```
18 Объявляет — FDMXGDTFImporter Instance(ImportArgs);
19 Возвращает Instance.ImportInternal(InImportFactory, OutErrorReason)
```

<a id="sym-866837"></a>

## UE::DMX::FDMXGDTFImporter::FDMXGDTFImporter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.cpp, строка 22 · function

```
UE::DMX::FDMXGDTFImporter::FDMXGDTFImporter(const FDMXGDTFImportArgs & InImportArgs)
```

AST · строки 22–24

```
23 Инициализирует — : ImportArgs(InImportArgs)
24 Пустое тело функции.
```

<a id="sym-866838"></a>

## UE::DMX::FDMXGDTFImporter::ImportInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.cpp, строка 26 · function

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::ImportInternal(const UDMXGDTFFactory & InImportFactory,FText & OutErrorReason)
```

AST · строки 26–42

```
28 Если (!ensureAlwaysMsgf(FPaths::FileExists(ImportArgs.Filename), TEXT("Cannot import GDTF File '%s'. File does not exist."), *ImportArgs.Filename))
30   Возвращает nullptr
34 Записывает в Zip значение MakeShared<FDMXZipper>()
35 Если (!Zip->LoadFromFile(ImportArgs.Filename))
37   Записывает в OutErrorReason значение LOCTEXT("InvalidGDTFError", "Cannot read GDTF.File is not a valid GDTF file.")
38   Возвращает nullptr
41 Возвращает CreateGDTF(InImportFactory, OutErrorReason)
```

<a id="sym-866839"></a>

## UE::DMX::FDMXGDTFImporter::CreateGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.cpp, строка 44 · function

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::CreateGDTF(const UDMXGDTFFactory & InImportFactory,FText & OutErrorReason) const
```

AST · строки 44–76

```
46 Если (!ensureMsgf(Zip.IsValid(), TEXT("Invalid zipper. Cannot create GDTF asset.")))
48   Возвращает nullptr
52 Объявляет — constexpr TCHAR DescriptionXmlFilename[] = TEXT("description.xml");
53 Объявляет — TArray64<uint8> DescriptionXmlData;
54 Если (!Zip->GetFileContent(DescriptionXmlFilename, DescriptionXmlData))
56   Записывает в OutErrorReason значение LOCTEXT("MissingDescriptionXmlGDTFError", "Cannot read GDTF. Cannot find Description.xml.")
57   Возвращает nullptr
61 Объявляет — const FName UniqueName = IsUniqueObjectName(ImportArgs.Name, ImportArgs.Parent.Get()) ? ImportArgs.Name : MakeUniqueObjectName(ImportArgs.Parent.Get(), UDMXImportGDTF::StaticClass(), ImportArgs.Name);
65 Объявляет — UDMXImportGDTF* NewGDTF = NewObject<UDMXImportGDTF>(ImportArgs.Parent.Get(), UniqueName, ImportArgs.Flags | RF_Public);
68 Объявляет — UDMXGDTFAssetImportData* GDTFAssetImportData = NewGDTF->GetGDTFAssetImportData();
69 Если (!ensureAlwaysMsgf(GDTFAssetImportData, TEXT("Unexpected missing Asset Import Data for newly created GDTF %s"), *NewGDTF->GetName()))
71   Возвращает nullptr
73 Вызывает GDTFAssetImportData->SetSourceFile(ImportArgs.Filename)
75 Возвращает NewGDTF
```

<a id="sym-866840"></a>

## UE::DMX::FDMXGDTFImportArgs::FDMXGDTFImportArgs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.h, строка 19 · function

```
UE::DMX::FDMXGDTFImportArgs::FDMXGDTFImportArgs()
```

AST · строки 19–23

```
20 Инициализирует — : Parent(nullptr) , Name(NAME_None) , Flags(RF_NoFlags)
23 Пустое тело функции.
```

<a id="sym-866841"></a>

## UE::DMX::FDMXGDTFImporter::Import

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.h, строка 37 · prototype

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::Import(const UDMXGDTFFactory & InImportFactory,const FDMXGDTFImportArgs & InImportArgs,FText & OutErrorReason)
```

[Разбор связанной реализации](symbols-0867.md#sym-866836)

Комментарий исходника

```
Tries to import a GDTF, using params from the import factory. Returns the resulting GDTF object or nullptr if no GDTF asset could be created.
```

<a id="sym-866842"></a>

## UE::DMX::FDMXGDTFImporter::FDMXGDTFImporter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.h, строка 41 · prototype

```
UE::DMX::FDMXGDTFImporter::FDMXGDTFImporter(const FDMXGDTFImportArgs & InImportArgs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866837)

Комментарий исходника

```
Private constructor
```

<a id="sym-866843"></a>

## UE::DMX::FDMXGDTFImporter::ImportInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.h, строка 44 · prototype

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::ImportInternal(const UDMXGDTFFactory & InImportFactory,FText & OutErrorReason)
```

[Разбор связанной реализации](symbols-0867.md#sym-866838)

Комментарий исходника

```
Non-static implementation
```

<a id="sym-866844"></a>

## UE::DMX::FDMXGDTFImporter::CreateGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFImporter.h, строка 47 · prototype

```
UDMXImportGDTF * UE::DMX::FDMXGDTFImporter::CreateGDTF(const UDMXGDTFFactory & InImportFactory,FText & OutErrorReason) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866839)

Комментарий исходника

```
Creates the GDTF asset
```

<a id="sym-866845"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetChannelProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 57 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetChannelProperties(const TSharedRef<FDMXGDTFDMXMode> & InDMXMode,const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannelNode,FChannelProperties & OutChannelProperties)
```

AST · строки 57–65

```
62 Объявляет — FDMXGDTFChannelInterpreter Instance(InDMXMode, InDMXChannelNode);
64 Возвращает Instance.GetChannelPropertiesInternal(OutChannelProperties)
```

<a id="sym-866846"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::FDMXGDTFChannelInterpreter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 68 · function

```
UE::DMX::GDTF::FDMXGDTFChannelInterpreter::FDMXGDTFChannelInterpreter(const TSharedRef<FDMXGDTFDMXMode> & InDMXModeNode,const TSharedRef<FDMXGDTFDMXChannel> & InDMXChannelNode)
```

AST · строки 68–74

```
69 Инициализирует — : DMXModeNode(InDMXModeNode) , DMXChannelNode(InDMXChannelNode)
72 Записывает в LogicalChannel значение InDMXChannelNode->LogicalChannelArray.IsValidIndex(0) ? InDMXChannelNode->LogicalChannelArray[0] : nullptr
73 Записывает в ChannelFunction значение InDMXChannelNode->ResolveInitialFunction()
```

<a id="sym-866847"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetChannelPropertiesInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 77 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetChannelPropertiesInternal(FChannelProperties & OutChannelProperties) const
```

AST · строки 77–116

```
79 Если (!GetAttributeName(OutChannelProperties.AttributeName))
81   Возвращает false
84 Записывает в OutChannelProperties.DefaultValue значение GetDefaultValue()
85 Вызывает GetDataType(OutChannelProperties.SignalFormat, OutChannelProperties.bLSBMode)
87 Записывает в OutChannelProperties.PhysicalUnit значение GetPhysicalUnit()
88 Записывает в OutChannelProperties.PhysicalFrom значение GetPhysicalFrom()
89 Записывает в OutChannelProperties.PhysicalTo значение GetPhysicalTo()
91 Объявляет — const int32 NumGeometries = CountGeometries();
92 Если (NumGeometries > 1)
95   Объявляет — const TArray<TSharedPtr<FDMXGDTFGeometryReference>> GeometryReferences = DMXChannelNode->ResolveGeometryReferences();
96   Если (!GeometryReferences.IsEmpty())
98     Записывает в OutChannelProperties.NumCells значение GeometryReferences.Num()
100     Если (!GetMatrixOffset(GeometryReferences, OutChannelProperties.FirstChannel))
102       Возвращает false
106 Иначе
109   Если (!GetMinOffsetOfDMXChannel(OutChannelProperties.FirstChannel))
111     Возвращает false
115 Возвращает true
```

<a id="sym-866848"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 119 · function

```
int32 UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries() const
```

AST · строки 119–169

```
122 Объявляет — const TSharedPtr<FDMXGDTFGeometry> Geometry = DMXChannelNode->ResolveGeometry();
123 Если (Geometry.IsValid())
125   Возвращает 1
129 Объявляет — const TArray<TSharedPtr<FDMXGDTFGeometryReference>> GeometryReferences = DMXChannelNode->ResolveGeometryReferences();
130 Если (!GeometryReferences.IsEmpty())
132   Возвращает GeometryReferences.Num()
136 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> FixtureType = DMXChannelNode->GetFixtureType().Pin();
137 Если (!ensureMsgf(FixtureType.IsValid(), TEXT("Unexpected invalid fixture type for DMX Channel node.")))
139   Возвращает 0
141 Объявляет — const TSharedPtr<FDMXGDTFModel>* ModelPtr = Algo::FindByPredicate(FixtureType->Models, [this](const TSharedPtr<FDMXGDTFModel>& Model) { return Model->Name == DMXChannelNode->Geometry; });
145 Если (ModelPtr)
147   Возвращает 1
151 Если (!FixtureType->GeometryCollect.IsValid())
153   Возвращает 0
156 Объявляет — const TSharedPtr<FDMXGDTFGeometry> ModeGeometry = FixtureType->GeometryCollect->FindGeometryByName(*DMXModeNode->Geometry.ToString());
157 Если (ModeGeometry.IsValid())
159   Возвращает 1
163 Объявляет — const TSharedPtr<FDMXGDTFModel>* ModeModelPtr = Algo::FindByPredicate(FixtureType->Models, [this](const TSharedPtr<FDMXGDTFModel>& Model) { return Model->Name == DMXModeNode->Geometry; });
168 Возвращает ModeModelPtr ? 1 : 0
```

<a id="sym-866849"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries::__anonc14d4ab40102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 142 · function

```
UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries::__anonc14d4ab40102(const TSharedPtr<FDMXGDTFModel>& Model)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Возвращает Model->Name == DMXChannelNode->Geometry
```

<a id="sym-866850"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries::__anonc14d4ab40202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 164 · function

```
UE::DMX::GDTF::FDMXGDTFChannelInterpreter::CountGeometries::__anonc14d4ab40202(const TSharedPtr<FDMXGDTFModel>& Model)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this]
165 Возвращает Model->Name == DMXModeNode->Geometry
```

<a id="sym-866851"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 175 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetAttributeName(FString & OutName) const
```

AST · строки 175–184

```
177 Если (!LogicalChannel.IsValid())
179   Возвращает false
182 Записывает в OutName значение LogicalChannel->Attribute.ToString()
183 Возвращает true
```

<a id="sym-866852"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetDefaultValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 190 · function

```
int64 UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetDefaultValue() const
```

AST · строки 190–199

```
192 Если (ChannelFunction.IsValid() && ChannelFunction->Default.IsSet())
195   Возвращает static_cast<int64>(ChannelFunction->Default.GetChecked(DMXChannelNode))
198 Возвращает 0
```

<a id="sym-866853"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 201 · function

```
EDMXGDTFPhysicalUnit UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalUnit() const
```

AST · строки 201–205

```
203 Объявляет — TSharedPtr<FDMXGDTFAttribute> Attribute = ChannelFunction.IsValid() ? ChannelFunction->ResolveAttribute() : nullptr;
204 Возвращает Attribute.IsValid() ? Attribute->PhysicalUnit : EDMXGDTFPhysicalUnit::None
```

<a id="sym-866854"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalFrom

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 207 · function

```
double UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalFrom() const
```

AST · строки 207–210

```
209 Возвращает ChannelFunction.IsValid() ? ChannelFunction->PhysicalFrom : 0.0
```

<a id="sym-866855"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalTo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 212 · function

```
double UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetPhysicalTo() const
```

AST · строки 212–215

```
214 Возвращает ChannelFunction.IsValid() ? ChannelFunction->PhysicalTo : 1.0
```

<a id="sym-866856"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMinOffsetOfDMXChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 217 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMinOffsetOfDMXChannel(uint32 & OutChannelOffset) const
```

AST · строки 217–226

```
219 Если (DMXChannelNode->Offset.IsEmpty())
221   Возвращает false
223 Записывает в OutChannelOffset значение *Algo::MinElement(DMXChannelNode->Offset)
225 Возвращает true
```

<a id="sym-866857"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMaxOffsetOfDMXChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 228 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMaxOffsetOfDMXChannel(uint32 & OutChannelOffset) const
```

AST · строки 228–237

```
230 Если (DMXChannelNode->Offset.IsEmpty())
232   Возвращает false
234 Записывает в OutChannelOffset значение *Algo::MaxElement(DMXChannelNode->Offset)
236 Возвращает true
```

<a id="sym-866858"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMinDMXBreak

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 239 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMinDMXBreak(const TArray<TSharedPtr<FDMXGDTFGeometryBreak>> & InDMXBreakArray,uint8 & OutMinBreak) const
```

AST · строки 239–249

```
241 Если (InDMXBreakArray.IsEmpty())
243   Возвращает false
245 Объявляет — const TSharedPtr<FDMXGDTFGeometryBreak>* MinBreakPtr = Algo::MinElementBy(InDMXBreakArray, &FDMXGDTFGeometryBreak::DMXBreak);
247 Записывает в OutMinBreak значение (*MinBreakPtr)->DMXBreak
248 Возвращает true
```

<a id="sym-866859"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMaxDMXBreak

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 251 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMaxDMXBreak(const TArray<TSharedPtr<FDMXGDTFGeometryBreak>> & InDMXBreakArray,uint8 & OutMaxBreak) const
```

AST · строки 251–261

```
253 Если (InDMXBreakArray.IsEmpty())
255   Возвращает false
257 Объявляет — const TSharedPtr<FDMXGDTFGeometryBreak>* MaxBreakPtr = Algo::MaxElementBy(InDMXBreakArray, &FDMXGDTFGeometryBreak::DMXBreak);
259 Записывает в OutMaxBreak значение (*MaxBreakPtr)->DMXBreak
260 Возвращает true
```

<a id="sym-866860"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMatrixOffset

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 264 · function

```
bool UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetMatrixOffset(const TArray<TSharedPtr<FDMXGDTFGeometryReference>> & GeometryReferences,uint32 & OutOffset) const
```

AST · строки 264–291

```
266 Объявляет — const FName GeometryName = DMXChannelNode->Geometry;
268 Объявляет — uint32 ChannelOffset;
269 Если (!GetMinOffsetOfDMXChannel(ChannelOffset))
271   Возвращает false
273 Объявляет — TArray<uint32> OffsetArray;
274 Перебор — for (const TSharedPtr<FDMXGDTFGeometryReference>& GeometryReference : GeometryReferences)
276   Объявляет — uint8 DMXBreak;
277   Если (GeometryReference.IsValid() && GetMinDMXBreak(GeometryReference->BreakArray, DMXBreak))
280     Вызывает OffsetArray.Add(DMXBreak)
284 Если (OffsetArray.IsEmpty())
286   Возвращает false
289 Записывает в OutOffset значение *Algo::MinElement(OffsetArray) + ChannelOffset - 1
290 Возвращает true
```

<a id="sym-866861"></a>

## UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetDataType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 294 · function

```
void UE::DMX::GDTF::FDMXGDTFChannelInterpreter::GetDataType(EDMXFixtureSignalFormat & OutSignalFormat,bool & OutLSBOrder) const
```

AST · строки 294–316

```
296 Записывает в OutLSBOrder значение false
299 Объявляет — uint32 OffsetMin;
300 Объявляет — uint32 OffsetMax;
301 Если (!GetMinOffsetOfDMXChannel(OffsetMin) || !GetMaxOffsetOfDMXChannel(OffsetMax))
304   Завершает вызов без значения
307 Объявляет — const uint32 NumUsedAddresses = FMath::Clamp(OffsetMax - OffsetMin + 1, 1, DMX_MAX_FUNCTION_SIZE);
309 Записывает в OutSignalFormat значение static_cast<EDMXFixtureSignalFormat>(NumUsedAddresses - 1)
312 Если (DMXChannelNode->Offset.Num() > 1)
314   Записывает в OutLSBOrder значение DMXChannelNode->Offset[0] > DMXChannelNode->Offset[1]
```

<a id="sym-866862"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 325 · function

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTF(UDMXEntityFixtureType & InOutFixtureType,const UDMXImportGDTF & InGDTF,const bool bUpdateFixtureTypeName)
```

AST · строки 325–329

```
327 Объявляет — FDMXGDTFToFixtureTypeConverter Instance;
328 Возвращает Instance.ConvertGDTFInternal(InOutFixtureType, InGDTF, bUpdateFixtureTypeName)
```

<a id="sym-866863"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTFInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 331 · function

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTFInternal(UDMXEntityFixtureType & InOutFixtureType,const UDMXImportGDTF & InGDTF,const bool bUpdateFixtureTypeName) const
```

AST · строки 331–380

```
333 Объявляет — UDMXGDTFAssetImportData* GDTFAssetImportData = InGDTF.GetGDTFAssetImportData();
334 Если (!ensureMsgf(GDTFAssetImportData, TEXT("Found GDTF Asset that has no GDTF asset import data subobject.")))
336   Возвращает false
339 Объявляет — const TSharedRef<FDMXZipper> GDTFZip = MakeShared<FDMXZipper>();
340 Объявляет — TArray64<uint8> RawGDTFZip;
341 Если (!GDTFZip->LoadFromData(GDTFAssetImportData->GetRawSourceData()) || !GDTFZip->GetData(RawGDTFZip))
344   Возвращает false
347 Объявляет — UDMXGDTF* DMXGDTF = NewObject<UDMXGDTF>();
348 Вызывает DMXGDTF->InitializeFromData(RawGDTFZip)
350 Объявляет — const TSharedPtr<FDMXGDTFFixtureType> GDTFFixtureType = DMXGDTF->GetDescription().IsValid() ? DMXGDTF->GetDescription()->GetFixtureType() : nullptr;
351 Если (!GDTFFixtureType.IsValid())
353   Возвращает false
356 Если (bUpdateFixtureTypeName && GDTFFixtureType->Name.GetStringLength() > 0)
358   Записывает в InOutFixtureType.Name значение GDTFFixtureType->Name.ToString()
361 Вызывает InOutFixtureType.Modes.Reset()
362 Перебор — for (const TSharedPtr<FDMXGDTFDMXMode>& GDTFDMXMode : GDTFFixtureType->DMXModes)
364   Объявляет — FDMXFixtureMode Mode;
365   Если (GenerateMode(GDTFFixtureType, GDTFDMXMode, Mode))
367     Вызывает InOutFixtureType.Modes.Add(Mode)
371 Цикл — for (int32 ModeIndex = 0; ModeIndex < InOutFixtureType.Modes.Num(); ModeIndex++)
373   Вызывает InOutFixtureType.UpdateChannelSpan(ModeIndex)
375 Вызывает InOutFixtureType.GetOnFixtureTypeChanged().Broadcast(&InOutFixtureType)
377 Вызывает CleanupAttributes(InOutFixtureType)
379 Возвращает true
```

<a id="sym-866864"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GenerateMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 382 · function

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GenerateMode(const TSharedPtr<FDMXGDTFFixtureType> & InFixtureTypeNode,const TSharedPtr<FDMXGDTFDMXMode> & InDMXModeNode,FDMXFixtureMode & OutMode) const
```

AST · строки 382–453

```
384 Если (!ensureMsgf(InFixtureTypeNode.IsValid(), TEXT("Cannot create mode for GDTF Fixture Type. Fixture Type is invalid.")) || !ensureMsgf(InDMXModeNode.IsValid(), TEXT("Cannot create mode for GDTF Fixture Type. DMX Mode is invalid.")))
387   Возвращает false
390 Объявляет — FDMXFixtureMode Mode;
391 Записывает в Mode.ModeName значение InDMXModeNode->Name.ToString()
393 Объявляет — TMap<FName, int32> AttributeNameToCountMap;
394 Перебор — for (const TSharedPtr<FDMXGDTFDMXChannel>& DMXChannelNode : InDMXModeNode->DMXChannels)
396   Объявляет — FDMXGDTFChannelInterpreter::FChannelProperties ChannelProperties;
397   Если (!FDMXGDTFChannelInterpreter::GetChannelProperties(InDMXModeNode.ToSharedRef(), DMXChannelNode.ToSharedRef(), ChannelProperties))
399     Переходит к следующей итерации — continue;
402   Объявляет — const bool bIsMatrix = ChannelProperties.NumCells > 1;
403   Если (bIsMatrix)
405     Если (!Mode.bFixtureMatrixEnabled)
407       Записывает в Mode.FixtureMatrixConfig.FirstCellChannel значение ChannelProperties.FirstChannel
408       Записывает в Mode.bFixtureMatrixEnabled значение true
411       Вызывает Mode.FixtureMatrixConfig.CellAttributes.Reset()
414     Объявляет — FDMXFixtureCellAttribute MatrixAttribute;
415     Записывает в MatrixAttribute.Attribute значение FDMXAttributeName(*ChannelProperties.AttributeName)
416     Записывает в MatrixAttribute.bUseLSBMode значение ChannelProperties.bLSBMode
417     Записывает в MatrixAttribute.DataType значение ChannelProperties.SignalFormat
418     Записывает в MatrixAttribute.DefaultValue значение ChannelProperties.DefaultValue
420     Вызывает Mode.FixtureMatrixConfig.CellAttributes.Add(MatrixAttribute)
421     Записывает в Mode.FixtureMatrixConfig.YCells значение ChannelProperties.NumCells
423   Иначе
425     Объявляет — const int32* AttributeCountPtr = AttributeNameToCountMap.Find(*ChannelProperties.AttributeName);
426     Объявляет — const FString Attribute = AttributeCountPtr ? ChannelProperties.AttributeName + TEXT("_") + FString::FromInt(*AttributeCountPtr) : ChannelProperties.AttributeName;
430     Объявляет — FDMXFixtureFunction Function;
431     Записывает в Function.FunctionName значение ChannelProperties.AttributeName
432     Записывает в Function.Attribute значение FDMXAttributeName(*Attribute)
433     Записывает в Function.Channel значение ChannelProperties.FirstChannel
434     Записывает в Function.bUseLSBMode значение ChannelProperties.bLSBMode
435     Записывает в Function.DataType значение ChannelProperties.SignalFormat
438     Вызывает Function.SetPhysicalUnit(ChannelProperties.PhysicalUnit)
439     Вызывает Function.SetPhysicalValueRange(ChannelProperties.PhysicalFrom, ChannelProperties.PhysicalTo)
440     Записывает в Function.DefaultValue значение ChannelProperties.DefaultValue
441     Вызывает Function.UpdatePhysicalDefaultValue()
443     Вызывает Mode.Functions.Add(Function)
445     Операция — AttributeNameToCountMap.FindOrAdd(*ChannelProperties.AttributeName, 0)++
449 Вызывает CleanupMode(Mode)
451 Записывает в OutMode значение Mode
452 Возвращает true
```

<a id="sym-866865"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 455 · function

```
void UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode(FDMXFixtureMode & InOutMode) const
```

AST · строки 455–513

```
457 Объявляет — TOptional<TRange<int32>> MatrixRange;
458 Если (InOutMode.bFixtureMatrixEnabled)
461   Записывает в MatrixRange значение TRange<int32>(InOutMode.FixtureMatrixConfig.FirstCellChannel, InOutMode.FixtureMatrixConfig.GetLastChannel() + 1)
462   Объявляет — const FDMXFixtureFunction* OverlappingFunction = Algo::FindByPredicate(InOutMode.Functions, [MatrixRange](const FDMXFixtureFunction& Function) { const TRange<int32> FunctionRange(Function.Channel, Function.GetLastChannel() + 1); return FunctionRange.Overlaps(MatrixRange.GetValue()); });
468   Если (OverlappingFunction)
470     Вызывает UE_LOGF(LogDMXEditor, Warning, "Mode '%ls' contains many matrices, but this version of Unreal Engine only supports one matrix. Skipping import of mode.", *InOutMode.ModeName)
471     Вызывает InOutMode.Functions.Reset()
472     Записывает в InOutMode.bFixtureMatrixEnabled значение false
473     Вызывает InOutMode.FixtureMatrixConfig.CellAttributes.Reset()
474     Записывает в InOutMode.ModeName значение FString::Printf(TEXT("n/a '%s' [not supported in this Engine Version]"), *InOutMode.ModeName)
479 Если (!InOutMode.Functions.IsEmpty())
481   Вызывает Algo::SortBy(InOutMode.Functions, [](const FDMXFixtureFunction& Function) { return Function.Channel; })
487   Объявляет — const int32 LastFunctionChannel = InOutMode.Functions.Last().Channel;
488   Цикл — for (int32 Channel = 1; Channel < LastFunctionChannel; Channel++)
490     Объявляет — const FDMXFixtureFunction* FunctionOnChannelPtr = Algo::FindByPredicate(InOutMode.Functions, [Channel](const FDMXFixtureFunction& Function) { const TRange<int32> FunctionRange(Function.Channel, Function.GetLastChannel() + 1); return FunctionRange.Contains(Channel); });
496     Объявляет — const bool bChannelHasFunction = FunctionOnChannelPtr != nullptr;
497     Объявляет — const bool bChannelHasMatrix = MatrixRange.IsSet() && MatrixRange.GetValue().Contains(Channel);
499     Если (!bChannelHasFunction && !bChannelHasMatrix)
501       Объявляет — FDMXFixtureFunction EmptyFunction;
502       Записывает в EmptyFunction.Channel значение Channel
503       Записывает в EmptyFunction.FunctionName значение TEXT("<empty>")
504       Вызывает InOutMode.Functions.Add(EmptyFunction)
509 Вызывает Algo::SortBy(InOutMode.Functions, [](const FDMXFixtureFunction& Function) { return Function.Channel; })
```

<a id="sym-866866"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 463 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40302(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 463–466

```
462 Захват лямбды — [MatrixRange]
464 Объявляет — const TRange<int32> FunctionRange(Function.Channel, Function.GetLastChannel() + 1);
465 Возвращает FunctionRange.Overlaps(MatrixRange.GetValue())
```

<a id="sym-866867"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 482 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40402(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — []
483 Возвращает Function.Channel
```

<a id="sym-866868"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 491 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40502(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 491–494

```
490 Захват лямбды — [Channel]
492 Объявляет — const TRange<int32> FunctionRange(Function.Channel, Function.GetLastChannel() + 1);
493 Возвращает FunctionRange.Contains(Channel)
```

<a id="sym-866869"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 510 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode::__anonc14d4ab40602(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — []
511 Возвращает Function.Channel
```

<a id="sym-866870"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 515 · function

```
void UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes(UDMXEntityFixtureType & InOutFixtureType) const
```

AST · строки 515–582

```
518 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
519 Объявляет — TMap<FName, TArray<FString> > SettingsAttributeNameToKeywordsMap;
520 Перебор — for (const FDMXAttribute& Attribute : ProtocolSettings->Attributes)
522   Объявляет — TArray<FString> Keywords = Attribute.GetKeywords();
524   Вызывает SettingsAttributeNameToKeywordsMap.Emplace(Attribute.Name, Keywords)
527 Перебор — for (FDMXFixtureMode& Mode : InOutFixtureType.Modes)
529   Объявляет — TArray<FName> AssignedAttributeNames;
530   Перебор — for (FDMXFixtureFunction& Function : Mode.Functions)
532     Объявляет — const TTuple<FName, TArray<FString>>* SettingsAttributeNameToKeywordPairPtr = Algo::FindByPredicate(SettingsAttributeNameToKeywordsMap, [Function](const TTuple<FName, TArray<FString>> AttributeNameToKeywordPair) { if (Function.Attribute.Name == AttributeNameToKeywordPair.Key || AttributeNameToKeywordPair.Value.Contains(Function.Attribute.Name.ToString())) { return true; } return false; });
543     Если (SettingsAttributeNameToKeywordPairPtr && !AssignedAttributeNames.Contains(SettingsAttributeNameToKeywordPairPtr->Key))
545       Записывает в Function.Attribute.Name значение SettingsAttributeNameToKeywordPairPtr->Key
546       Вызывает AssignedAttributeNames.Add(SettingsAttributeNameToKeywordPairPtr->Key)
548     Иначе
550       Вызывает AssignedAttributeNames.Add(Function.Attribute.Name)
554   Если (Mode.bFixtureMatrixEnabled)
556     Объявляет — TArray<FName> AssignedCellAttributeNames;
557     Перебор — for (FDMXFixtureCellAttribute& CellAttribute : Mode.FixtureMatrixConfig.CellAttributes)
559       Объявляет — const TTuple<FName, TArray<FString>>* SettingsAttributeNameToKeywordPairPtr = Algo::FindByPredicate(SettingsAttributeNameToKeywordsMap, [CellAttribute](const TTuple<FName, TArray<FString>> AttributeNameToKeywordPair) { if (CellAttribute.Attribute.Name == AttributeNameToKeywordPair.Key || AttributeNameToKeywordPair.Value.Contains(CellAttribute.Attribute.Name.ToString())) { return true; } return false; });
570       Если (SettingsAttributeNameToKeywordPairPtr && !AssignedAttributeNames.Contains(SettingsAttributeNameToKeywordPairPtr->Key))
572         Записывает в CellAttribute.Attribute.Name значение SettingsAttributeNameToKeywordPairPtr->Key
573         Вызывает AssignedAttributeNames.Add(SettingsAttributeNameToKeywordPairPtr->Key)
575       Иначе
577         Вызывает AssignedAttributeNames.Add(CellAttribute.Attribute.Name)
```

<a id="sym-866871"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes::__anonc14d4ab40702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 533 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes::__anonc14d4ab40702(const TTuple<FName, TArray<FString>> AttributeNameToKeywordPair)
```

Лямбда AST · строки 533–541

```
532 Захват лямбды — [Function]
534 Если (Function.Attribute.Name == AttributeNameToKeywordPair.Key || AttributeNameToKeywordPair.Value.Contains(Function.Attribute.Name.ToString()))
537   Возвращает true
540 Возвращает false
```

<a id="sym-866872"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes::__anonc14d4ab40802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 560 · function

```
UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes::__anonc14d4ab40802(const TTuple<FName, TArray<FString>> AttributeNameToKeywordPair)
```

Лямбда AST · строки 560–568

```
559 Захват лямбды — [CellAttribute]
561 Если (CellAttribute.Attribute.Name == AttributeNameToKeywordPair.Key || AttributeNameToKeywordPair.Value.Contains(CellAttribute.Attribute.Name.ToString()))
564   Возвращает true
567 Возвращает false
```

<a id="sym-866873"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GetChildrenRecursive

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.cpp, строка 584 · function

```
TArray<const FXmlNode * > UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GetChildrenRecursive(const FXmlNode & ParentNode) const
```

AST · строки 584–595

```
586 Объявляет — TArray<const FXmlNode*> Result;
588 Перебор — for (const FXmlNode* Child : ParentNode.GetChildrenNodes())
590   Вызывает Result.Add(Child)
591   Вызывает Result.Append(GetChildrenRecursive(*Child))
594 Возвращает Result
```

<a id="sym-866874"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTF

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 31 · prototype

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTF(UDMXEntityFixtureType & FixtureType,const UDMXImportGDTF & InGDTF,const bool bUpdateFixtureTypeName)
```

[Разбор связанной реализации](symbols-0867.md#sym-866862)

Комментарий исходника

```
Imports the modes directly from the asset import data
```

<a id="sym-866875"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTFInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 35 · prototype

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::ConvertGDTFInternal(UDMXEntityFixtureType & InOutFixtureType,const UDMXImportGDTF & InGDTF,const bool bUpdateFixtureTypeName) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866863)

Комментарий исходника

```
Imports the modes directly from the asset import data. Non-static implementation
```

<a id="sym-866876"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GenerateMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 38 · prototype

```
bool UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GenerateMode(const TSharedPtr<FDMXGDTFFixtureType> & InFixtureTypeNode,const TSharedPtr<FDMXGDTFDMXMode> & InDMXModeNode,FDMXFixtureMode & OutMode) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866864)

Комментарий исходника

```
Generates a Mode from specified Nodes. Returns true on success.
```

<a id="sym-866877"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 41 · prototype

```
void UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupMode(FDMXFixtureMode & InOutMode) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866865)

Комментарий исходника

```
Makes sure the mode can be used by the engine
```

<a id="sym-866878"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 44 · prototype

```
void UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::CleanupAttributes(UDMXEntityFixtureType & InOutFixtureType) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866870)

Комментарий исходника

```
Makes sure that attributes are replaced with attributes specified in protocol settings where possible
```

<a id="sym-866879"></a>

## UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GetChildrenRecursive

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXGDTFToFixtureTypeConverter.h, строка 47 · prototype

```
TArray<const FXmlNode * > UE::DMX::GDTF::FDMXGDTFToFixtureTypeConverter::GetChildrenRecursive(const FXmlNode & ParentNode) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866873)

Комментарий исходника

```
Returns all nodes that are decendants of the node
```

<a id="sym-866880"></a>

## UDMXLibraryFactory::UDMXLibraryFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFactory.cpp, строка 10 · function

```
UDMXLibraryFactory::UDMXLibraryFactory()
```

AST · строки 10–15

```
12 Записывает в SupportedClass значение UDMXLibrary::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
```

<a id="sym-866881"></a>

## UDMXLibraryFactory::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFactory.cpp, строка 17 · function

```
UObject * UDMXLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–22

```
19 Объявляет — UDMXLibrary* DMXLibrary = NewObject<UDMXLibrary>(InParent, Name, Flags);
21 Возвращает DMXLibrary
```

<a id="sym-866882"></a>

## UDMXLibraryFactory::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFactory.cpp, строка 24 · function

```
uint32 UDMXLibraryFactory::GetMenuCategories() const
```

AST · строки 24–27

```
26 Возвращает (uint32)FDMXEditorModule::GetAssetCategory()
```

<a id="sym-866883"></a>

## UDMXLibraryFromMVRFactory::UDMXLibraryFromMVRFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 24 · function

```
UDMXLibraryFromMVRFactory::UDMXLibraryFromMVRFactory()
```

AST · строки 24–31

```
26 Записывает в bEditorImport значение true
27 Записывает в bEditAfterNew значение true
28 Записывает в SupportedClass значение UDMXLibrary::StaticClass()
30 Вызывает Formats.Add(TEXT("mvr;My Virtual Rig"))
```

<a id="sym-866884"></a>

## UDMXLibraryFromMVRFactory::FactoryCreateFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 33 · function

```
UObject * UDMXLibraryFromMVRFactory::FactoryCreateFile(UClass * InClass,UObject * Parent,FName InName,EObjectFlags Flags,const FString & InFilename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCancelled)
```

AST · строки 33–71

```
35 Записывает в CurrentFilename значение InFilename
37 Если (!FPaths::FileExists(InFilename))
39   Вызывает UE_LOGF(LogDMXEditor, Error, "Failed to create DMX Library for MVR '%ls'. Cannot find file.", *InFilename)
40   Возвращает nullptr
42 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
43 Вызывает check(DMXEditorSettings)
44 Записывает в DMXEditorSettings->LastMVRImportPath значение FPaths::GetPath(InFilename)
46 Объявляет — FDMXLibraryFromMVRImporter MVRImporter;
47 Если (!MVRImporter.LoadMVRFile(InFilename))
49   Возвращает nullptr
52 Объявляет — UDMXLibraryFromMVRImportOptions* ImportOptions = NewObject<UDMXLibraryFromMVRImportOptions>();
53 Вызывает MVRImporter.UpdateImportOptionsFromModalWindow(ImportOptions, bOutOperationCancelled)
54 Если (ImportOptions->bCancelled)
56   Возвращает nullptr
59 Объявляет — UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>();
60 Вызывает ImportSubsystem->BroadcastAssetPreImport(this, UDMXLibrary::StaticClass(), Parent, InName, *MVRFileExtension)
62 Объявляет — UDMXLibrary* NewDMXLibrary = nullptr;
63 Объявляет — TArray<UDMXImportGDTF*> GDTFs;
64 Вызывает MVRImporter.Import(Parent, InName, Flags | RF_Public, ImportOptions, NewDMXLibrary, GDTFs, bOutOperationCancelled)
66 Вызывает ImportSubsystem->BroadcastAssetPostImport(this, NewDMXLibrary)
68 Вызывает ImportOptions->ApplyOptions(NewDMXLibrary)
70 Возвращает NewDMXLibrary
```

<a id="sym-866885"></a>

## UDMXLibraryFromMVRFactory::FactoryCanImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 73 · function

```
bool UDMXLibraryFromMVRFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 73–82

```
75 Объявляет — const FString TargetExtension = FPaths::GetExtension(Filename);
76 Если (TargetExtension.Equals(UDMXLibraryFromMVRFactory::MVRFileExtension, ESearchCase::IgnoreCase))
78   Возвращает true
81 Возвращает false
```

<a id="sym-866886"></a>

## UDMXLibraryFromMVRFactory::CanReimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 84 · function

```
bool UDMXLibraryFromMVRFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 84–95

```
86 Объявляет — UDMXMVRAssetImportData* MVRAssetImportData = GetMVRAssetImportData(Obj);
87 Если (!MVRAssetImportData)
89   Возвращает false
92 Объявляет — const FString SourceFilename = MVRAssetImportData->GetFilePathAndName();
93 Вызывает OutFilenames.Add(SourceFilename)
94 Возвращает true
```

<a id="sym-866887"></a>

## UDMXLibraryFromMVRFactory::SetReimportPaths

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 97 · function

```
void UDMXLibraryFromMVRFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 97–111

```
99 Объявляет — UDMXMVRAssetImportData* MVRAssetImportData = GetMVRAssetImportData(Obj);
100 Если (!ensureMsgf(MVRAssetImportData, TEXT("Invalid MVR Asset Import Data for General Scene Description.")))
102   Завершает вызов без значения
105 Если (!ensureMsgf(NewReimportPaths.Num() == 1, TEXT("Unexpected, more than one or no new reimport path when reimporting DMX Library from MVR.")))
107   Завершает вызов без значения
110 Вызывает MVRAssetImportData->SetSourceFile(NewReimportPaths[0])
```

<a id="sym-866888"></a>

## UDMXLibraryFromMVRFactory::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 113 · function

```
EReimportResult::Type UDMXLibraryFromMVRFactory::Reimport(UObject * Obj)
```

AST · строки 113–185

```
115 Объявляет — UDMXMVRAssetImportData* MVRAssetImportData = GetMVRAssetImportData(Obj);
116 Если (!ensureMsgf(MVRAssetImportData, TEXT("Invalid MVR Asset Import Data for General Scene Description.")))
118   Возвращает EReimportResult::Failed
120 Объявляет — FString SourceFilename = MVRAssetImportData->GetFilePathAndName();
122 Объявляет — UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(Obj);
123 Если (!ensureMsgf(DMXLibrary, TEXT("Invalid DMX Library when trying to reimport DMX Library.")))
125   Возвращает EReimportResult::Failed
128 Объявляет — FDMXLibraryFromMVRImporter MVRImporter;
129 Если (!MVRImporter.LoadMVRFile(SourceFilename))
131   Возвращает EReimportResult::Failed
134 Объявляет — UDMXLibraryFromMVRImportOptions* ImportOptions = NewObject<UDMXLibraryFromMVRImportOptions>();
135 Записывает в ImportOptions->ImportIntoDMXLibrary значение CastChecked<UDMXLibrary>(Obj)
136 Записывает в ImportOptions->bIsReimport значение true
137 Записывает в ImportOptions->bCreateNewDMXLibrary значение false
139 Объявляет — bool bOperationCancelled;
140 Вызывает MVRImporter.UpdateImportOptionsFromModalWindow(ImportOptions, bOperationCancelled)
141 Если (bOperationCancelled)
143   Возвращает EReimportResult::Cancelled
146 Если (ImportOptions->bCreateNewDMXLibrary)
149   Объявляет — const FName NewDMXLibraryName = MakeUniqueObjectName(DMXLibrary->GetOuter(), UDMXLibrary::StaticClass(), *DMXLibrary->GetName(), EUniqueObjectNameOptions::GloballyUnique);
151   Объявляет — UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>();
152   Вызывает ImportSubsystem->BroadcastAssetPreImport(this, UDMXLibrary::StaticClass(), DMXLibrary->GetOuter(), NewDMXLibraryName, *MVRFileExtension)
154   Объявляет — UDMXLibrary* NewDMXLibrary = DuplicateObject(DMXLibrary, DMXLibrary->GetOuter());
155   Вызывает NewDMXLibrary->Rename(*NewDMXLibraryName.ToString())
157   Объявляет — TArray<UDMXImportGDTF*> GDTFs;
158   Вызывает MVRImporter.Reimport(DMXLibrary, ImportOptions, GDTFs)
160   Вызывает ImportSubsystem->BroadcastAssetPostImport(this, NewDMXLibrary)
161   Вызывает FAssetRegistryModule::AssetCreated(NewDMXLibrary)
163   Вызывает ImportOptions->ApplyOptions(NewDMXLibrary)
166   Возвращает EReimportResult::Cancelled
168 Иначе
170   Если (ImportOptions->ImportIntoDMXLibrary && ImportOptions->ImportIntoDMXLibrary != DMXLibrary)
174     Записывает в DMXLibrary значение ImportOptions->ImportIntoDMXLibrary
178   Объявляет — TArray<UDMXImportGDTF*> GDTFs;
179   Вызывает MVRImporter.Reimport(DMXLibrary, ImportOptions, GDTFs)
181   Вызывает ImportOptions->ApplyOptions(DMXLibrary)
183   Возвращает EReimportResult::Succeeded
```

<a id="sym-866889"></a>

## UDMXLibraryFromMVRFactory::GetPriority

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 187 · function

```
int32 UDMXLibraryFromMVRFactory::GetPriority() const
```

AST · строки 187–190

```
189 Возвращает ImportPriority
```

<a id="sym-866890"></a>

## UDMXLibraryFromMVRFactory::GetMVRAssetImportData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRFactory.cpp, строка 192 · function

```
UDMXMVRAssetImportData * UDMXLibraryFromMVRFactory::GetMVRAssetImportData(UObject * DMXLibraryObject) const
```

AST · строки 192–207

```
194 Объявляет — UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(DMXLibraryObject);
195 Если (!DMXLibrary)
197   Возвращает nullptr
200 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
201 Если (!ensureMsgf(GeneralSceneDescription, TEXT("Invalid General Scene Description in DMX Library.")))
203   Возвращает nullptr
206 Возвращает GeneralSceneDescription->GetMVRAssetImportData()
```

<a id="sym-866891"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.cpp, строка 18 · function

```
void UDMXLibraryFromMVRImportOptions::ApplyOptions(UDMXLibrary * DMXLibrary)
```

AST · строки 18–119

```
20 Если (!ensureAlwaysMsgf(DMXLibrary, TEXT("Trying to apply MVR Import Options, but DMX Library is invalid.")))
22   Завершает вызов без значения
25 Если (!ensureAlwaysMsgf(!bCancelled, TEXT("Trying to apply MVR Import Options, but import was Cancelled while the options were presented.")))
27   Завершает вызов без значения
30 Объявляет — const TArray<UDMXEntityFixturePatch*> TempFixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
31 Если (TempFixturePatches.IsEmpty())
33   Завершает вызов без значения
35 Объявляет — const UDMXEntityFixturePatch* const* FirstPatchPtr = Algo::MinElementBy(TempFixturePatches, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID(); });
39 Объявляет — const UDMXEntityFixturePatch* const* LastPatchPtr = Algo::MaxElementBy(TempFixturePatches, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID(); });
43 Вызывает checkf(FirstPatchPtr && LastPatchPtr, TEXT("Unexpected, cannot find Min and Max element in an array that is not empty."))
45 Объявляет — const int32 FirstUniverse = (*FirstPatchPtr)->GetUniverseID();
46 Объявляет — const int32 NumUniverses = FMath::Max(1, FMath::Clamp((*LastPatchPtr)->GetUniverseID() - FirstUniverse + 1, 0, TNumericLimits<int32>::Max()));
48 Если (bUpdateInputPort)
50   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
51   Объявляет — const TSharedPtr<FDMXInputPort> InputPort = FDMXPortManager::Get().FindInputPortByGuid(InputPortToUpdate.GetPortGuid());
52   Если (InputPort.IsValid())
54     Объявляет — FDMXInputPortConfig* InputPortConfigPtr = Algo::FindByPredicate(ProtocolSettings->InputPortConfigs, [&InputPort](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == InputPort->GetPortGuid(); });
58     Если (ensureAlwaysMsgf(InputPortConfigPtr, TEXT("Cannot find config of Input Port '%s' in Project Settings."), *InputPort->GetPortName()))
60       Объявляет — FDMXInputPortConfig& PortConfig = *InputPortConfigPtr;
62       Объявляет — FDMXInputPortConfigParams ConfigParams(PortConfig);
63       Записывает в ConfigParams.LocalUniverseStart значение FMath::Min(PortConfig.GetLocalUniverseStart(), FirstUniverse)
64       Записывает в ConfigParams.NumUniverses значение FMath::Max(PortConfig.GetNumUniverses(), NumUniverses)
66       Записывает в PortConfig значение FDMXInputPortConfig(PortConfig.GetPortGuid(), ConfigParams)
69   Иначе
71     Объявляет — FDMXInputPortConfig NewConfig;
72     Объявляет — FDMXInputPortConfigParams ConfigParams(NewConfig);
73     Записывает в ConfigParams.LocalUniverseStart значение FMath::Min(NewConfig.GetLocalUniverseStart(), FirstUniverse)
74     Записывает в ConfigParams.NumUniverses значение FMath::Max(NewConfig.GetNumUniverses(), NumUniverses)
76     Вызывает ProtocolSettings->PreEditChange(UDMXProtocolSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, InputPortConfigs)))
77     Вызывает ProtocolSettings->InputPortConfigs.Add(NewConfig)
78     Вызывает ProtocolSettings->PostEditChange()
80   Вызывает ProtocolSettings->TryUpdateDefaultConfigFile()
83 Если (bUpdateOutputPort)
85   Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
86   Объявляет — const TSharedPtr<FDMXOutputPort> OutputPort = FDMXPortManager::Get().FindOutputPortByGuid(OutputPortToUpdate.GetPortGuid());
87   Если (OutputPort.IsValid())
89     Объявляет — FDMXOutputPortConfig* OutputPortConfigPtr = Algo::FindByPredicate(ProtocolSettings->OutputPortConfigs, [&OutputPort](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == OutputPort->GetPortGuid(); });
93     Если (ensureAlwaysMsgf(OutputPortConfigPtr, TEXT("Cannot find config of Output Port '%s' in Project Settings."), *OutputPort->GetPortName()))
95       Объявляет — FDMXOutputPortConfig& PortConfig = *OutputPortConfigPtr;
97       Объявляет — FDMXOutputPortConfigParams ConfigParams(PortConfig);
98       Записывает в ConfigParams.LocalUniverseStart значение FMath::Min(PortConfig.GetLocalUniverseStart(), FirstUniverse)
99       Записывает в ConfigParams.NumUniverses значение FMath::Max(PortConfig.GetNumUniverses(), NumUniverses)
101       Записывает в PortConfig значение FDMXOutputPortConfig(PortConfig.GetPortGuid(), ConfigParams)
104   Иначе
106     Объявляет — FDMXOutputPortConfig NewConfig;
107     Объявляет — FDMXOutputPortConfigParams ConfigParams(NewConfig);
108     Записывает в ConfigParams.LocalUniverseStart значение FMath::Min(NewConfig.GetLocalUniverseStart(), FirstUniverse)
109     Записывает в ConfigParams.NumUniverses значение FMath::Max(NewConfig.GetNumUniverses(), NumUniverses)
111     Вызывает ProtocolSettings->PreEditChange(UDMXProtocolSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXProtocolSettings, OutputPortConfigs)))
112     Вызывает ProtocolSettings->OutputPortConfigs.Add(NewConfig)
113     Вызывает ProtocolSettings->PostEditChange()
115   Вызывает ProtocolSettings->TryUpdateDefaultConfigFile()
118 Вызывает FDMXPortManager::Get().UpdateFromProtocolSettings()
```

<a id="sym-866892"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.cpp, строка 36 · function

```
UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00102(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает FixturePatch->GetUniverseID()
```

<a id="sym-866893"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.cpp, строка 40 · function

```
UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00202(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает FixturePatch->GetUniverseID()
```

<a id="sym-866894"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.cpp, строка 55 · function

```
UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00302(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&InputPort]
56 Возвращает InputPortConfig.GetPortGuid() == InputPort->GetPortGuid()
```

<a id="sym-866895"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.cpp, строка 90 · function

```
UDMXLibraryFromMVRImportOptions::ApplyOptions::__anond243d2f00402(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&OutputPort]
91 Возвращает OutputPortConfig.GetPortGuid() == OutputPort->GetPortGuid()
```

<a id="sym-866896"></a>

## UDMXLibraryFromMVRImportOptions::ApplyOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImportOptions.h, строка 31 · prototype

```
void UDMXLibraryFromMVRImportOptions::ApplyOptions(UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866891)

Комментарий исходника

```
Applies the options to the project (e.g. port changes).
```

<a id="sym-866897"></a>

## UE::DMX::DMXLibraryFromMVRImporter::Private::FindGDTFFilenameInMVRZip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 33 · function

```
bool UE::DMX::DMXLibraryFromMVRImporter::Private::FindGDTFFilenameInMVRZip(const TSharedRef<FDMXZipper> & MVRZip,const FString & GDTFSpec,FString & OutGDTFFilename)
```

AST · строки 33–58

```
35 Вызывает OutGDTFFilename.Reset()
38 Объявляет — TArray<FString> Filenames = MVRZip->GetFiles();
39 Объявляет — const FString* FilenamePtr = Algo::FindByPredicate(Filenames, [GDTFSpec](const FString& Filename) { if (GDTFSpec == Filename) { return true; } else if (GDTFSpec + TEXT(".gdtf") == Filename) { return true; } return false; });
52 Если (FilenamePtr)
54   Записывает в OutGDTFFilename значение *FilenamePtr
55   Возвращает true
57 Возвращает false
```

<a id="sym-866898"></a>

## UE::DMX::DMXLibraryFromMVRImporter::Private::FindGDTFFilenameInMVRZip::__anon382baefb0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 40 · function

```
UE::DMX::DMXLibraryFromMVRImporter::Private::FindGDTFFilenameInMVRZip::__anon382baefb0102(const FString& Filename)
```

Лямбда AST · строки 40–50

```
39 Захват лямбды — [GDTFSpec]
41 Если (GDTFSpec == Filename)
43   Возвращает true
45 Иначе
45   Если (GDTFSpec + TEXT(".gdtf") == Filename)
47     Возвращает true
49 Возвращает false
```

<a id="sym-866899"></a>

## UE::DMX::DMXLibraryFromMVRImporter::Private::FDMXLibraryFromMVROptionsWindow::FDMXLibraryFromMVROptionsWindow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 65 · function

```
UE::DMX::DMXLibraryFromMVRImporter::Private::FDMXLibraryFromMVROptionsWindow::FDMXLibraryFromMVROptionsWindow(UDMXLibraryFromMVRImportOptions * InOptions)
```

AST · строки 65–105

```
67 Если (!ensureAlwaysMsgf(InOptions, TEXT("Cannot create MVR import options window, options are invalid.")))
69   Завершает вызов без значения
72 Объявляет — TSharedPtr<SWindow> ParentWindow;
73 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
75   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
76   Записывает в ParentWindow значение MainFrame.GetParentWindow()
79 Объявляет — const FVector2D WindowSize = FVector2D(512.f, 338.f);
81 Объявляет — const FSlateRect WorkAreaRect = FSlateApplicationBase::Get().GetPreferredWorkArea();
82 Объявляет — const FVector2D DisplayTopLeft(WorkAreaRect.Left, WorkAreaRect.Top);
83 Объявляет — const FVector2D DisplaySize(WorkAreaRect.Right - WorkAreaRect.Left, WorkAreaRect.Bottom - WorkAreaRect.Top);
85 Объявляет — const FVector2D WindowPosition = (DisplayTopLeft + (DisplaySize - WindowSize) / 2.0f);
87 Объявляет — const FText Caption = InOptions->bIsReimport ? LOCTEXT("ReimportWindowCaption", "MVR Reimport Options") : LOCTEXT("ImportWindowCaption", "MVR Import Options");
91 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(Caption) .SizingRule(ESizingRule::FixedSize) .AutoCenter(EAutoCenter::None) .ClientSize(WindowSize) .ScreenPosition(WindowPosition);
98 Вызывает Window->SetContent ( SNew(SDMXLibraryFromMVRImportOptions, Window, InOptions) .MaxWidgetSize(WindowPosition) )
104 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
```

<a id="sym-866900"></a>

## FDMXLibraryFromMVRImporter::LoadMVRFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 109 · function

```
bool FDMXLibraryFromMVRImporter::LoadMVRFile(const FString & InFilename)
```

AST · строки 109–138

```
111 Записывает в Filename значение InFilename
112 Если (!ensureAlwaysMsgf(FPaths::FileExists(InFilename), TEXT("Cannot import MVR File '%s'. File does not exist."), *InFilename))
114   Возвращает false
118 Записывает в Zip значение MakeShared<FDMXZipper>()
119 Если (!Zip->LoadFromFile(InFilename))
121   Вызывает UE_LOGF(LogDMXEditor, Error, "Cannot read MVR '%ls'. File is not a valid MVR.", *InFilename)
122   Возвращает false
126 Записывает в GeneralSceneDescription значение CreateGeneralSceneDescription(GetTransientPackage())
127 Если (!GeneralSceneDescription)
129   Вызывает UE_LOGF(LogDMXEditor, Error, "Cannot read General Scene Description from MVR '%ls'. File is not a valid MVR.", *Filename)
130   Возвращает false
134 Объявляет — UDMXMVRAssetImportData* MVRAssetImportData = GeneralSceneDescription->GetMVRAssetImportData();
135 Вызывает MVRAssetImportData->SetSourceFile(Filename)
137 Возвращает true
```

<a id="sym-866901"></a>

## FDMXLibraryFromMVRImporter::UpdateImportOptionsFromModalWindow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 140 · function

```
void FDMXLibraryFromMVRImporter::UpdateImportOptionsFromModalWindow(UDMXLibraryFromMVRImportOptions * InOutImportOptions,bool & bOutCancelled)
```

AST · строки 140–154

```
142 Если (!ensureAlwaysMsgf(InOutImportOptions, TEXT("Invalid Import Options when trying to display an Import Options Window.")))
144   Завершает вызов без значения
147 Записывает в InOutImportOptions->Filename значение Filename
150 Объявляет — using namespace UE::DMX::DMXLibraryFromMVRImporter::Private;
151 Объявляет — FDMXLibraryFromMVROptionsWindow OptionsWindow(InOutImportOptions);
153 Записывает в bOutCancelled значение InOutImportOptions->bCancelled
```

<a id="sym-866902"></a>

## FDMXLibraryFromMVRImporter::Import

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 156 · function

```
void FDMXLibraryFromMVRImporter::Import(UObject * InOuter,const FName & InName,EObjectFlags InFlags,UDMXLibraryFromMVRImportOptions * InImportOptions,UDMXLibrary * & OutDMXLibrary,TArray<UDMXImportGDTF * > & OutGDTFs,bool & bOutCancelled)
```

AST · строки 156–176

```
158 Вызывает check(GeneralSceneDescription)
160 Записывает в OutDMXLibrary значение nullptr
161 Вызывает OutGDTFs.Reset()
163 Объявляет — UDMXLibrary* NewDMXLibrary = NewObject<UDMXLibrary>(InOuter, InName, InFlags | RF_Public);
164 Вызывает check(NewDMXLibrary)
166 Вызывает GeneralSceneDescription->Rename(nullptr, NewDMXLibrary)
167 Вызывает NewDMXLibrary->SetMVRGeneralSceneDescription(GeneralSceneDescription)
169 Объявляет — const bool bReimportExisitingGDTFs = InImportOptions ? InImportOptions->bReimportExisitingGDTFs : true;
170 Объявляет — const TArray<UDMXImportGDTF*> NewGDTFs = CreateGDTFs(InOuter, InFlags, bReimportExisitingGDTFs);
172 Вызывает InitializeDMXLibrary(NewDMXLibrary, NewGDTFs)
174 Записывает в OutDMXLibrary значение NewDMXLibrary
175 Записывает в OutGDTFs значение NewGDTFs
```

<a id="sym-866903"></a>

## FDMXLibraryFromMVRImporter::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 178 · function

```
void FDMXLibraryFromMVRImporter::Reimport(UDMXLibrary * InDMXLibrary,UDMXLibraryFromMVRImportOptions * InImportOptions,TArray<UDMXImportGDTF * > & OutGDTFs)
```

AST · строки 178–193

```
180 Вызывает check(GeneralSceneDescription)
182 Вызывает OutGDTFs.Reset()
184 Вызывает GeneralSceneDescription->Rename(nullptr, InDMXLibrary)
185 Вызывает InDMXLibrary->SetMVRGeneralSceneDescription(GeneralSceneDescription)
187 Объявляет — const bool bReimportExistingGDTFs = InImportOptions ? InImportOptions->bReimportExisitingGDTFs : true;
188 Объявляет — const TArray<UDMXImportGDTF*> NewGDTFs = CreateGDTFs(InDMXLibrary->GetOuter(), InDMXLibrary->GetFlags(), bReimportExistingGDTFs);
190 Вызывает InitializeDMXLibrary(InDMXLibrary, NewGDTFs)
192 Записывает в OutGDTFs значение NewGDTFs
```

<a id="sym-866904"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 195 · function

```
void FDMXLibraryFromMVRImporter::InitializeDMXLibrary(UDMXLibrary * DMXLibrary,const TArray<UDMXImportGDTF * > & GDTFAssets)
```

AST с фрагментами · строки 195–349

```
197 Объявляет — using namespace UE::DMX::GDTF;
199 Вызывает check(DMXLibrary)
200 Вызывает check(Zip.IsValid())
201 Вызывает check(GeneralSceneDescription)
204 Вызывает GeneralSceneDescription->Rename(nullptr, DMXLibrary)
205 Вызывает DMXLibrary->SetMVRGeneralSceneDescription(GeneralSceneDescription)
208 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>();
209 Объявляет — TMap<FString, UDMXEntityFixtureType*> GDTFSpecToFixtureTypeMap;
210 Объявляет — TMap<UDMXEntityFixtureType*, FLinearColor> FixtureTypeToColorMap;
211 Перебор — for (UDMXImportGDTF* GDTF : GDTFAssets)
213   Объявляет — UDMXGDTFAssetImportData* GDTFAssetImportData = GDTF->GetGDTFAssetImportData();
214   Если (!GDTFAssetImportData)
216     Переходит к следующей итерации — continue;
218   Объявляет — const FString GDTFSourceFilename = GDTFAssetImportData->GetFilePathAndName();
219   Объявляет — const FString GDTFFilename = FPaths::GetCleanFilename(GDTFSourceFilename);
221   Объявляет — UDMXEntityFixtureType* const* ExistingFixtureTypePtr = Algo::FindByPredicate(FixtureTypes, [GDTF](const UDMXEntityFixtureType* FixtureType) { return FixtureType->GDTFSource == GDTF; });
225   Если (ExistingFixtureTypePtr)
227     Вызывает GDTFSpecToFixtureTypeMap.Add(GDTFFilename, *ExistingFixtureTypePtr)
229   Иначе
231     Объявляет — FDMXEntityFixtureTypeConstructionParams FixtureTypeConstructionParams;
232     Записывает в FixtureTypeConstructionParams.DMXCategory значение FDMXFixtureCategory(FDMXFixtureCategory::GetFirstValue())
233     Записывает в FixtureTypeConstructionParams.ParentDMXLibrary значение DMXLibrary
235     Объявляет — UDMXEntityFixtureType* NewFixtureType = UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FixtureTypeConstructionParams, FPaths::GetBaseFilename(GDTFFilename));
236     Записывает в NewFixtureType->GDTFSource значение GDTF
238     Объявляет — constexpr bool bUpdateFixtureTypeName = true;
239     Вызывает FDMXGDTFToFixtureTypeConverter::ConvertGDTF(*NewFixtureType, *GDTF, bUpdateFixtureTypeName)
241     Вызывает GDTFSpecToFixtureTypeMap.Add(GDTFFilename, NewFixtureType)
246 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
247 Вызывает GeneralSceneDescription->GetFixtureNodes(FixtureNodes)
248 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
249 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
251   Объявляет — UDMXMVRFixtureNode** CorrespondingFixtureNodePtr = Algo::FindByPredicate(FixtureNodes, [FixturePatch](const UDMXMVRFixtureNode* FixtureNode) { return FixturePatch->GetMVRFixtureUUID() == FixtureNode->UUID; });
255   Если (!CorrespondingFixtureNodePtr)
257     Вызывает UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(FDMXEntityFixturePatchRef(FixturePatch))
260 Записывает в FixturePatches значение DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>()
263 Перебор — for (const UDMXMVRFixtureNode* FixtureNode : FixtureNodes)
265   Если (!FixtureNode)
267     Переходит к следующей итерации — continue;
271   Объявляет — FString GDTFFilename = FixtureNode->GDTFSpec;
272   Если (!GDTFSpecToFixtureTypeMap.Contains(GDTFFilename))
274     Записывает в GDTFFilename значение FixtureNode->GDTFSpec + TEXT(".gdtf")
276   Если (!GDTFSpecToFixtureTypeMap.Contains(GDTFFilename))
278     Переходит к следующей итерации — continue;
281   Объявляет — UDMXEntityFixtureType* FixtureType = GDTFSpecToFixtureTypeMap[GDTFFilename];
282   Если (!FixtureTypeToColorMap.Contains(FixtureType))
284     Объявляет — FLinearColor FixtureTypeColor = FLinearColor::MakeRandomColor();
287     Если (FixtureTypeColor.R > 0.75f)
289       Записывает в FixtureTypeColor.R значение FMath::Abs(FixtureTypeColor.R - 1.0f)
292     Вызывает FixtureTypeToColorMap.Add(FixtureType, FixtureTypeColor)
295   Объявляет — int32 ActiveModeIndex = FixtureType->Modes.IndexOfByPredicate([FixtureNode](const FDMXFixtureMode& Mode) { const FString TrimmedModeName = Mode.ModeName.TrimStartAndEnd(); const FString TrimmedGDTFModeName = FixtureNode->GDTFMode.TrimStartAndEnd(); return TrimmedModeName.Equals(TrimmedGDTFModeName); });
302   Если (ActiveModeIndex != INDEX_NONE)
304     Объявляет — const int32 DesiredFixtureID = [FixtureNode]() { int32 Value; return LexTryParseString(Value, *FixtureNode->FixtureID) ? Value : 1; }();
310     Объявляет — UDMXEntityFixturePatch* const* ExistingFixturePatchPtr = Algo::FindByPredicate(FixturePatches, [FixtureNode](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetMVRFixtureUUID() == FixtureNode->UUID; });
314     Если (ExistingFixturePatchPtr)
317       Объявляет — UDMXEntityFixturePatch& ExistingFixturePatch = **ExistingFixturePatchPtr;
319       Вызывает ExistingFixturePatch.SetFixtureType(FixtureType)
320       Вызывает ExistingFixturePatch.GenerateFixtureID(DesiredFixtureID)
321       Вызывает ExistingFixturePatch.SetActiveModeIndex(ActiveModeIndex)
322       Вызывает ExistingFixturePatch.SetUniverseID(FixtureNode->GetUniverseID())
323       Вызывает ExistingFixturePatch.SetStartingChannel(FixtureNode->GetStartingChannel())
324       Записывает в ExistingFixturePatch.EditorColor значение FixtureTypeToColorMap.FindChecked(FixtureType)
326     Иначе
329       Объявляет — FDMXEntityFixturePatchConstructionParams FixturePatchConstructionParams;
330       Записывает в FixturePatchConstructionParams.ActiveMode значение ActiveModeIndex
331       Записывает в FixturePatchConstructionParams.FixtureTypeRef значение FDMXEntityFixtureTypeRef(FixtureType)
332       Записывает в FixturePatchConstructionParams.UniverseID значение FixtureNode->GetUniverseID()
333       Записывает в FixturePatchConstructionParams.StartingAddress значение FixtureNode->GetStartingChannel()
334       Записывает в FixturePatchConstructionParams.MVRFixtureUUID значение FixtureNode->UUID
335       Записывает в FixturePatchConstructionParams.DefaultTransform значение FixtureNode->GetTransformAbsolute()
337       Объявляет — UDMXEntityFixturePatch* FixturePatch = UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FixturePatchConstructionParams, FixtureNode->Name);
338       Вызывает FixturePatch->GenerateFixtureID(DesiredFixtureID)
339       Записывает в FixturePatch->EditorColor значение FixtureTypeToColorMap.FindChecked(FixtureType)
342   Иначе
344     Вызывает UE_LOGF(LogDMXEditor, Warning, "Skipped creating a Fixture Patch for '%ls', cannot find Mode '%ls' in '%ls'.", *FixtureNode->Name, *FixtureNode->GDTFMode, *FixtureNode->GDTFSpec)
348 Вызывает DMXLibrary->UpdateGeneralSceneDescription()
```

<a id="sym-866905"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 222 · function

```
FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0202(const UDMXEntityFixtureType* FixtureType)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [GDTF]
223 Возвращает FixtureType->GDTFSource == GDTF
```

<a id="sym-866906"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 252 · function

```
FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0302(const UDMXMVRFixtureNode* FixtureNode)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [FixturePatch]
253 Возвращает FixturePatch->GetMVRFixtureUUID() == FixtureNode->UUID
```

<a id="sym-866907"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 296 · function

```
FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0402(const FDMXFixtureMode& Mode)
```

Лямбда AST · строки 296–300

```
295 Захват лямбды — [FixtureNode]
297 Объявляет — const FString TrimmedModeName = Mode.ModeName.TrimStartAndEnd();
298 Объявляет — const FString TrimmedGDTFModeName = FixtureNode->GDTFMode.TrimStartAndEnd();
299 Возвращает TrimmedModeName.Equals(TrimmedGDTFModeName)
```

<a id="sym-866908"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 305 · function

```
FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0502()
```

Лямбда AST · строки 305–308

```
304 Захват лямбды — [FixtureNode]
306 Объявляет — int32 Value;
307 Возвращает LexTryParseString(Value, *FixtureNode->FixtureID) ? Value : 1
```

<a id="sym-866909"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 311 · function

```
FDMXLibraryFromMVRImporter::InitializeDMXLibrary::__anon382baefb0602(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [FixtureNode]
312 Возвращает FixturePatch->GetMVRFixtureUUID() == FixtureNode->UUID
```

<a id="sym-866910"></a>

## FDMXLibraryFromMVRImporter::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 351 · function

```
void FDMXLibraryFromMVRImporter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами GeneralSceneDescription. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает Collector.AddReferencedObject(GeneralSceneDescription)
```

<a id="sym-866911"></a>

## FDMXLibraryFromMVRImporter::CreateGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 356 · function

```
UDMXMVRGeneralSceneDescription * FDMXLibraryFromMVRImporter::CreateGeneralSceneDescription(UObject * Outer) const
```

AST · строки 356–378

```
358 Если (!Zip.IsValid())
360   Возвращает nullptr
363 Объявляет — TArray64<uint8> XMLData;
364 Если (!Zip->GetFileContent(TEXT("GeneralSceneDescription.xml"), XMLData))
366   Возвращает nullptr
371 Объявляет — const FUTF8ToTCHAR TCHARData(reinterpret_cast<const ANSICHAR*>(XMLData.GetData()), XMLData.Num());
373 Объявляет — const TSharedRef<FXmlFile> GeneralSceneDescriptionXml = MakeShared<FXmlFile>(FString::ConstructFromPtrSize(TCHARData.Get(), TCHARData.Length()), EConstructMethod::ConstructFromBuffer);
375 Объявляет — UDMXMVRGeneralSceneDescription* NewGeneralSceneDescription = UDMXMVRGeneralSceneDescription::CreateFromXmlFile(GeneralSceneDescriptionXml, Outer, NAME_None);
377 Возвращает NewGeneralSceneDescription
```

<a id="sym-866912"></a>

## FDMXLibraryFromMVRImporter::CreateGDTFs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.cpp, строка 380 · function

```
TArray<UDMXImportGDTF * > FDMXLibraryFromMVRImporter::CreateGDTFs(UObject * InParent,EObjectFlags InFlags,bool bReimportExisting)
```

AST с фрагментами · строки 380–473

```
382 Если (!GeneralSceneDescription || !Zip.IsValid())
384   Возвращает TArray<UDMXImportGDTF*>()
387 Объявляет — const FString Path = FPaths::GetPath(InParent->GetName()) + TEXT("/GDTFs");
389 Объявляет — TArray<FAssetData> ExistingGDTFAssets;
390 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
391 Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(Path), ExistingGDTFAssets)
393 Объявляет — TArray<UDMXImportGDTF*> ExistingGDTFs;
394 Перебор — for (const FAssetData& AssetData : ExistingGDTFAssets)
396   Если (UDMXImportGDTF* GDTF = Cast<UDMXImportGDTF>(AssetData.GetAsset()))
398     Вызывает ExistingGDTFs.AddUnique(GDTF)
402 Объявляет — UDMXGDTFFactory* GDTFFactory = NewObject<UDMXGDTFFactory>();
403 Объявляет — TArray<UDMXImportGDTF*> ImportedGDTFs;
404 Объявляет — TArray<FString> ImportedGDTFNames;
405 Если (ExistingGDTFs.Num() > 0 && bReimportExisting)
407   Перебор — for (UDMXImportGDTF* GDTFAsset : ExistingGDTFs)
409     Если (GDTFFactory->Reimport(GDTFAsset) == EReimportResult::Succeeded)
411       Вызывает ImportedGDTFs.Add(GDTFAsset)
413       Если (UDMXGDTFAssetImportData* GDTFAssetImportData = GDTFAsset->GetGDTFAssetImportData())
415         Объявляет — const FString SourceFilename = FPaths::GetCleanFilename(GDTFAssetImportData->GetFilePathAndName());
416         Вызывает ImportedGDTFNames.Add(SourceFilename)
423 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
424 Вызывает GeneralSceneDescription->GetFixtureNodes(FixtureNodes)
425 Перебор — for (const UDMXMVRFixtureNode* FixtureNode : FixtureNodes)
428   Если (!ImportedGDTFNames.Contains(FixtureNode->GDTFSpec))
430     Объявляет — using namespace UE::DMX::DMXLibraryFromMVRImporter::Private;
432     Объявляет — FString GDTFFilename;
433     Если (!FindGDTFFilenameInMVRZip(Zip.ToSharedRef(), FixtureNode->GDTFSpec, GDTFFilename))
435       Вызывает UE_LOGF(LogDMXEditor, Warning, "Cannot find a GDTF file that corresponds to GDTF Spec '%ls' of Fixture Node '%ls'. Ignoring Fixture.", *FixtureNode->GDTFSpec, *FixtureNode->Name)
437       Переходит к следующей итерации — continue;
441     Объявляет — const FDMXZipper::FDMXScopedUnzipToTempFile ScopedUnzipGDTF(Zip.ToSharedRef(), GDTFFilename);
442     Если (!ScopedUnzipGDTF.TempFilePathAndName.IsEmpty())
444       Объявляет — constexpr bool bRemovePathFromDesiredName = true;
445       Объявляет — const FString BaseFileName = FPaths::GetBaseFilename(ScopedUnzipGDTF.TempFilePathAndName, bRemovePathFromDesiredName);
446       Объявляет — FString AssetName = ObjectTools::SanitizeObjectName(BaseFileName);
448       Объявляет — FString GDTFPackageName;
449       Объявляет — FString GDTFName;
450       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
451       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Path / AssetName, TEXT(""), GDTFPackageName, GDTFName)
453       Объявляет — UPackage* Package = CreatePackage(*GDTFPackageName);
454       Вызывает check(Package)
455       Вызывает Package->FullyLoad()
457       Объявляет — bool bCancelled;
458       Объявляет — UObject* NewGDTFObject = GDTFFactory->FactoryCreateFile(UDMXImportGDTF::StaticClass(), Package, *GDTFName, InFlags | RF_Public, ScopedUnzipGDTF.TempFilePathAndName, nullptr, GWarn, bCancelled);
460       Если (UDMXImportGDTF* NewGDTF = Cast<UDMXImportGDTF>(NewGDTFObject))
462         Вызывает ImportedGDTFs.Add(NewGDTF)
463         Вызывает ImportedGDTFNames.Add(FixtureNode->GDTFSpec)
465         Вызывает FAssetRegistryModule::AssetCreated(NewGDTF)
466         Вызывает Package->MarkPackageDirty()
472 Возвращает ImportedGDTFs
```

<a id="sym-866913"></a>

## FDMXLibraryFromMVRImporter::LoadMVRFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 33 · prototype

```
bool FDMXLibraryFromMVRImporter::LoadMVRFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0867.md#sym-866900)

Комментарий исходника

```
Loads the MVR File
```

<a id="sym-866914"></a>

## FDMXLibraryFromMVRImporter::UpdateImportOptionsFromModalWindow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 36 · prototype

```
void FDMXLibraryFromMVRImporter::UpdateImportOptionsFromModalWindow(UDMXLibraryFromMVRImportOptions * InOutImportOptions,bool & bOutCancelled)
```

[Разбор связанной реализации](symbols-0867.md#sym-866901)

Комментарий исходника

```
Creates a modal window that allows the user to change import options.
```

<a id="sym-866915"></a>

## FDMXLibraryFromMVRImporter::Import

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 49 · prototype

```
void FDMXLibraryFromMVRImporter::Import(UObject * InOuter,const FName & InName,EObjectFlags InFlags,UDMXLibraryFromMVRImportOptions * ImportOptions,UDMXLibrary * & OutDMXLibrary,TArray<UDMXImportGDTF * > & OutGDTFs,bool & bOutCancelled)
```

[Разбор связанной реализации](symbols-0867.md#sym-866902)

Комментарий исходника

```
Imports an MVR File into a newly created DMX Library. Creates GDTF assets and reimports if specified so in ImportOptions.

@param InOuter			The outer in which the new objects will be created
@param InName			The name of the DMX Library (GDTFs will be auto named)
@param InFlag			Flags with which the new objects are constructed
@param ImportOptions		Can be null. If set, displays a dialog where the user can configure the import.
@param OutDMXLibrary		The resulting DMX Library
@param OutGDTFs			The resulting GDTFs
#param bOutCancelled		True if the import was cancelled
```

<a id="sym-866916"></a>

## FDMXLibraryFromMVRImporter::Reimport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 63 · prototype

```
void FDMXLibraryFromMVRImporter::Reimport(UDMXLibrary * InDMXLibrary,UDMXLibraryFromMVRImportOptions * InImportOptions,TArray<UDMXImportGDTF * > & OutGDTFs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866903)

<a id="sym-866917"></a>

## FDMXLibraryFromMVRImporter::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 67 · prototype

```
void FDMXLibraryFromMVRImporter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0867.md#sym-866910)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-866918"></a>

## FDMXLibraryFromMVRImporter::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 68 · function

```
FString FDMXLibraryFromMVRImporter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXLibraryFromMVRImporter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("FDMXLibraryFromMVRImporter")
```

<a id="sym-866919"></a>

## FDMXLibraryFromMVRImporter::CreateGeneralSceneDescription

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 76 · prototype

```
UDMXMVRGeneralSceneDescription * FDMXLibraryFromMVRImporter::CreateGeneralSceneDescription(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866911)

Комментарий исходника

```
Creates a General Scene Description from the MVR zip. Returns the General Scene Description or nullptr if not a valid MVR zip.
```

<a id="sym-866920"></a>

## FDMXLibraryFromMVRImporter::CreateGDTFs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 79 · prototype

```
TArray<UDMXImportGDTF * > FDMXLibraryFromMVRImporter::CreateGDTFs(UObject * InParent,EObjectFlags InFlags,bool bReimportExisting)
```

[Разбор связанной реализации](symbols-0867.md#sym-866912)

Комментарий исходника

```
Creates GDTF assets from the MVR
```

<a id="sym-866921"></a>

## FDMXLibraryFromMVRImporter::InitializeDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXLibraryFromMVRImporter.h, строка 82 · prototype

```
void FDMXLibraryFromMVRImporter::InitializeDMXLibrary(UDMXLibrary * DMXLibrary,const TArray<UDMXImportGDTF * > & GDTFs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866904)

Комментарий исходника

```
Initializes the DMX Library from the MVR data present and specified GDTFs
```

<a id="sym-866922"></a>

## UDMXMVRSceneActorFactory::UDMXMVRSceneActorFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.cpp, строка 17 · function

```
UDMXMVRSceneActorFactory::UDMXMVRSceneActorFactory()
```

AST · строки 17–21

```
19 Записывает в DisplayName значение NSLOCTEXT("DMXMVRSceneActorFactory", "DMXMVRSceneActorFactoryDisplayName", "MVR Scene Actor")
20 Записывает в NewActorClass значение ADMXMVRSceneActor::StaticClass()
```

<a id="sym-866923"></a>

## UDMXMVRSceneActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.cpp, строка 23 · function

```
bool UDMXMVRSceneActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 23–35

```
25 Если (AssetData.IsValid())
27   Объявляет — UClass* AssetClass = AssetData.GetClass();
28   Если (AssetClass && AssetClass == UDMXLibrary::StaticClass())
30     Возвращает true
34 Возвращает false
```

<a id="sym-866924"></a>

## UDMXMVRSceneActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.cpp, строка 37 · function

```
AActor * UDMXMVRSceneActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 37–88

```
39 Объявляет — UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(Asset);
41 Если (!DMXLibrary)
43   Возвращает nullptr
46 Если (InSpawnParams.ObjectFlags & RF_Transient)
50   Объявляет — FActorSpawnParameters SpawnInfo(InSpawnParams);
51   Записывает в SpawnInfo.OverrideLevel значение InLevel
52   Объявляет — AStaticMeshActor* DragActor = Cast<AStaticMeshActor>(InLevel->GetWorld()->SpawnActor(AStaticMeshActor::StaticClass(), &Transform, SpawnInfo));
53   Вызывает DragActor->GetStaticMeshComponent()->SetStaticMesh(Cast< UStaticMesh >(FSoftObjectPath(TEXT("StaticMesh'/Engine/EditorMeshes/EditorSphere.EditorSphere'")).TryLoad()))
54   Вызывает DragActor->SetActorScale3D(FVector(0.1f))
56   Возвращает DragActor
58 Иначе
60   Если (!InLevel)
62     Возвращает nullptr
65   Объявляет — UWorld* World = InLevel->GetWorld();
66   Если (!World)
68     Возвращает nullptr
71   Если (IsDMXLibraryAlreadySpawned(World, DMXLibrary))
73     Вызывает NotifyDMXLibraryAlreadySpawned()
75     Возвращает nullptr
78   Объявляет — ADMXMVRSceneActor* MVRSceneActor = World->SpawnActor<ADMXMVRSceneActor>(ADMXMVRSceneActor::StaticClass());
79   Если (MVRSceneActor)
81     Вызывает MVRSceneActor->SetDMXLibrary(DMXLibrary)
83     Возвращает MVRSceneActor
87 Возвращает nullptr
```

<a id="sym-866925"></a>

## UDMXMVRSceneActorFactory::IsDMXLibraryAlreadySpawned

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.cpp, строка 90 · function

```
bool UDMXMVRSceneActorFactory::IsDMXLibraryAlreadySpawned(UWorld * World,UDMXLibrary * DMXLibrary) const
```

AST · строки 90–104

```
92 Если (World && DMXLibrary)
94   Цикл — for (TActorIterator<ADMXMVRSceneActor> It(World, ADMXMVRSceneActor::StaticClass()); It; ++It)
96     Объявляет — ADMXMVRSceneActor* MVRSceneActor = *It;
97     Если (MVRSceneActor && MVRSceneActor->GetDMXLibrary() == DMXLibrary)
99       Возвращает true
103 Возвращает false
```

<a id="sym-866926"></a>

## UDMXMVRSceneActorFactory::NotifyDMXLibraryAlreadySpawned

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.cpp, строка 106 · function

```
void UDMXMVRSceneActorFactory::NotifyDMXLibraryAlreadySpawned()
```

AST · строки 106–114

```
108 Если (!DMXLibraryAlreadySpawnedNotification.IsValid())
110   Объявляет — FNotificationInfo NotificationInfo(NSLOCTEXT("DMXMVRSceneActorFactory", "DMXLibraryAlreadySpawnedInSceneNotification", "DMX Library is already spawned in this scene."));
111   Записывает в NotificationInfo.ExpireDuration значение 5.f
112   Записывает в DMXLibraryAlreadySpawnedNotification значение FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-866927"></a>

## UDMXMVRSceneActorFactory::UDMXMVRSceneActorFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.h, строка 27 · prototype

```
UDMXMVRSceneActorFactory::UDMXMVRSceneActorFactory()
```

[Разбор связанной реализации](symbols-0867.md#sym-866922)

<a id="sym-866928"></a>

## UDMXMVRSceneActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.h, строка 30 · prototype

```
bool UDMXMVRSceneActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0867.md#sym-866923)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-866929"></a>

## UDMXMVRSceneActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.h, строка 31 · prototype

```
AActor * UDMXMVRSceneActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0867.md#sym-866924)

<a id="sym-866930"></a>

## UDMXMVRSceneActorFactory::IsDMXLibraryAlreadySpawned

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.h, строка 36 · prototype

```
bool UDMXMVRSceneActorFactory::IsDMXLibraryAlreadySpawned(UWorld * World,UDMXLibrary * DMXLibrary) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866925)

Комментарий исходника

```
Returns true if the DMX Library is already spawned as an MVR Scene Actor in the world
```

<a id="sym-866931"></a>

## UDMXMVRSceneActorFactory::NotifyDMXLibraryAlreadySpawned

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Factories/DMXMVRSceneActorFactory.h, строка 39 · prototype

```
void UDMXMVRSceneActorFactory::NotifyDMXLibraryAlreadySpawned()
```

[Разбор связанной реализации](symbols-0867.md#sym-866926)

Комментарий исходника

```
Creates a notification that the DMX Library is already spawned as an MVR Scene Actor in the world
```

<a id="sym-866932"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 18 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(int64 LowerBoundInclusive,int64 UpperBoundExclusive)
```

AST · строки 18–20

```
19 Инициализирует — : AbsoluteRange(TRange<int64>(LowerBoundInclusive, UpperBoundExclusive))
20 Пустое тело функции.
```

<a id="sym-866933"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 22 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(const TRange<int64> & InAbsoluteRange)
```

AST · строки 22–24

```
23 Инициализирует — : AbsoluteRange(InAbsoluteRange)
24 Пустое тело функции.
```

<a id="sym-866934"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 26 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(UDMXEntityFixturePatch & FixturePatch)
```

AST · строки 26–32

```
27 Инициализирует — : WeakFixturePatch(&FixturePatch)
29 Объявляет — const int64 AbsoluteStartingChannel = FixturePatch.GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch.GetStartingChannel() - 1;
30 Объявляет — const int64 AbsoluteEndingChannel = AbsoluteStartingChannel + FixturePatch.GetChannelSpan();
31 Записывает в AbsoluteRange значение TRange<int64>(AbsoluteStartingChannel, AbsoluteEndingChannel)
```

<a id="sym-866935"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 34 · function

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUniverse() const
```

AST · строки 34–38

```
36 Объявляет — const int64 Universe = AbsoluteRange.GetLowerBoundValue() / DMX_UNIVERSE_SIZE;
37 Возвращает FMath::Clamp(Universe, 1, std::numeric_limits<int32>::max())
```

<a id="sym-866936"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 40 · function

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetChannel() const
```

AST · строки 40–44

```
42 Объявляет — const int64 Channel = AbsoluteRange.GetLowerBoundValue() % DMX_UNIVERSE_SIZE;
43 Возвращает FMath::Clamp(Channel, 1, std::numeric_limits<int32>::max())
```

<a id="sym-866937"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetSize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 46 · function

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetSize() const
```

AST · строки 46–49

```
48 Возвращает AbsoluteRange.Size<int64>()
```

<a id="sym-866938"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetLowerBoundValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 51 · function

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetLowerBoundValue() const
```

Возвращает результат AbsoluteRange.GetLowerBoundValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AbsoluteRange.GetLowerBoundValue()
```

<a id="sym-866939"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUpperBoundValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 56 · function

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUpperBoundValue() const
```

Возвращает результат AbsoluteRange.GetUpperBoundValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает AbsoluteRange.GetUpperBoundValue()
```

<a id="sym-866940"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::SetAbsoluteStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 61 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::SetAbsoluteStartingChannel(int64 NewStartingChannel)
```

AST · строки 61–65

```
63 Объявляет — const int64 NewEndingAddress = NewStartingChannel + AbsoluteRange.GetUpperBoundValue() - AbsoluteRange.GetLowerBoundValue();
64 Записывает в AbsoluteRange значение TRange<int64>(NewStartingChannel, NewEndingAddress)
```

<a id="sym-866941"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::AlignAfter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 67 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::AlignAfter(const TSharedRef<FAutoAssignElement> & Other)
```

AST · строки 67–80

```
69 Объявляет — const bool bFitsCurrentUniverse = (Other->GetUpperBoundValue() + GetSize() - 1) / DMX_UNIVERSE_SIZE == Other->GetUpperBoundValue() / DMX_UNIVERSE_SIZE;
70 Если (bFitsCurrentUniverse)
72   Вызывает SetAbsoluteStartingChannel(Other->GetUpperBoundValue())
74 Иначе
77   Объявляет — const int64 NewStartingChannel = (Other->GetUpperBoundValue() + DMX_UNIVERSE_SIZE) / DMX_UNIVERSE_SIZE * DMX_UNIVERSE_SIZE;
78   Вызывает SetAbsoluteStartingChannel(NewStartingChannel)
```

<a id="sym-866942"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::ApplyToPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 82 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::ApplyToPatch()
```

AST · строки 82–105

```
84 Если (UDMXEntityFixturePatch* Patch = WeakFixturePatch.Get())
87   Объявляет — int64 Universe = (GetLowerBoundValue() + 1) / DMX_UNIVERSE_SIZE;
88   Объявляет — int64 Channel = (GetLowerBoundValue() + 1) % DMX_UNIVERSE_SIZE;
89   Если (Channel == 0)
91     Записывает в Channel значение 512
92     Операция — --Universe
94   Если (!ensureMsgf(Universe >= 1 && Channel >= 1 && Channel <= DMX_UNIVERSE_SIZE, TEXT("Invalid universe and channel resulting from auto assign. Channels not applied for '%s'."), *Patch->Name))
96     Завершает вызов без значения
99   Объявляет — const int32 UniverseSafe = FMath::Clamp(Universe, 1, std::numeric_limits<int32>::max());
100   Объявляет — const int32 ChannelSafe = FMath::Clamp(Channel, 1, std::numeric_limits<int32>::max());
102   Вызывает Patch->SetUniverseID(UniverseSafe)
103   Вызывает Patch->SetStartingChannel(ChannelSafe)
```

<a id="sym-866943"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 107 · function

```
UDMXEntityFixturePatch * UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetFixturePatch() const
```

Возвращает результат WeakFixturePatch.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает WeakFixturePatch.Get()
```

<a id="sym-866944"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Assign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 112 · function

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Assign(TArray<TSharedRef<FAutoAssignElement>> ElementsToAssign,int32 AssignToUniverse,int32 AssignToChannel)
```

AST · строки 112–152

```
114 Если (ElementsToAssign.IsEmpty())
116   Возвращает 1
119 Если (!EnsureValidPatchElements(ElementsToAssign))
121   Возвращает 1
124 Вызывает Algo::StableSortBy(ElementsToAssign, &FAutoAssignElement::GetLowerBoundValue)
126 Объявляет — const int64 AssignToChannelAbsolute = FMath::Max(AssignToUniverse * DMX_UNIVERSE_SIZE + AssignToChannel - 1, (int64)DMX_UNIVERSE_SIZE);
128 Объявляет — int64 Offset = AssignToChannelAbsolute - ElementsToAssign[0]->GetLowerBoundValue();
129 Перебор — for (const TSharedRef<FAutoAssignElement>& Element : ElementsToAssign)
131   Объявляет — const bool bFitsCurrentUniverse = (Element->GetLowerBoundValue() + Offset) / DMX_UNIVERSE_SIZE == (Element->GetUpperBoundValue() - 1 + Offset) / DMX_UNIVERSE_SIZE;
132   Если (bFitsCurrentUniverse)
134     Объявляет — const int64 NewStartingChannel = Element->GetLowerBoundValue() + Offset;
135     Вызывает Element->SetAbsoluteStartingChannel(NewStartingChannel)
137   Иначе
140     Объявляет — const int64 OldStartingChannel = Element->GetLowerBoundValue() + Offset;
141     Объявляет — const int64 NewStartingChannel = (Element->GetLowerBoundValue() + Offset + DMX_UNIVERSE_SIZE) / DMX_UNIVERSE_SIZE * DMX_UNIVERSE_SIZE;
142     Вызывает Element->SetAbsoluteStartingChannel(NewStartingChannel)
144     Обновляет Offset операцией += с NewStartingChannel - OldStartingChannel
147   Вызывает Element->ApplyToPatch()
150 Объявляет — const int64 FirstPatchedUniverse = ElementsToAssign[0]->GetLowerBoundValue() / DMX_UNIVERSE_SIZE;
151 Возвращает FirstPatchedUniverse
```

<a id="sym-866945"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 154 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align(TArray<TSharedRef<FAutoAssignElement>> ElementsToAlign,bool bRetainStacks)
```

AST · строки 154–237

```
156 Если (ElementsToAlign.IsEmpty())
158   Завершает вызов без значения
161 Если (!EnsureValidPatchElements(ElementsToAlign))
163   Завершает вызов без значения
166 Вызывает Algo::StableSortBy(ElementsToAlign, &FAutoAssignElement::GetLowerBoundValue)
169 Если (ElementsToAlign[0]->GetLowerBoundValue() < DMX_UNIVERSE_SIZE)
171   Объявляет — const int64 Offset = DMX_UNIVERSE_SIZE - ElementsToAlign[0]->GetLowerBoundValue();
172   Перебор — for (const TSharedRef<FAutoAssignElement>& ElementToAlign : ElementsToAlign)
174     Вызывает ElementToAlign->SetAbsoluteStartingChannel(ElementToAlign->GetLowerBoundValue() + Offset)
178 Если (bRetainStacks)
181   Объявляет — TArray<TArray<TSharedRef<FAutoAssignElement>>> StackedElements;
182   Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementsToAlign.Num(); ElementIndex++)
184     Объявляет — const bool bIsStack = [&ElementsToAlign, ElementIndex]() { if (ElementsToAlign.IsValidIndex(ElementIndex - 1)) { return AreElementsStacked(ElementsToAlign[ElementIndex - 1], ElementsToAlign[ElementIndex]); } else { return false; } }();
196     Если (bIsStack && ensureMsgf(!StackedElements.IsEmpty(), TEXT("Trying to group auto assign elements into a stack, but cannot find the stack.")))
199       Вызывает StackedElements.Last().Add(ElementsToAlign[ElementIndex])
201     Иначе
203       Вызывает StackedElements.Add(TArray<TSharedRef<FAutoAssignElement>>({ ElementsToAlign[ElementIndex] }))
208   Цикл — for (int32 StackIndex = 1; StackIndex < StackedElements.Num(); StackIndex++)
210     Объявляет — const TArray<TSharedRef<FAutoAssignElement>>& PreviousStack = StackedElements[StackIndex - 1];
211     Если (!ensureMsgf(!PreviousStack.IsEmpty(), TEXT("Cannot find elements in previous stack, cannot align elements retaining the stack.")))
213       Переходит к следующей итерации — continue;
215     Объявляет — const TSharedRef<FAutoAssignElement>& PreviousElement = PreviousStack[0];
217     Объявляет — const TArray<TSharedRef<FAutoAssignElement>>& Stack = StackedElements[StackIndex];
218     Перебор — for (const TSharedRef<FAutoAssignElement>& Element : Stack)
220       Вызывает Element->AlignAfter(PreviousElement)
221       Вызывает Element->ApplyToPatch()
225 Иначе
228   Цикл — for (int32 ElementIndex = 1; ElementIndex < ElementsToAlign.Num(); ElementIndex++)
230     Объявляет — const TSharedRef<FAutoAssignElement>& PreviousElement = ElementsToAlign[ElementIndex - 1];
231     Объявляет — const TSharedRef<FAutoAssignElement>& Element = ElementsToAlign[ElementIndex];
233     Вызывает Element->AlignAfter(PreviousElement)
234     Вызывает Element->ApplyToPatch()
```

<a id="sym-866946"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align::__anon26aef81c0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 185 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align::__anon26aef81c0102()
```

Лямбда AST · строки 185–194

```
184 Захват лямбды — [&ElementsToAlign, ElementIndex]
186 Если (ElementsToAlign.IsValidIndex(ElementIndex - 1))
188   Возвращает AreElementsStacked(ElementsToAlign[ElementIndex - 1], ElementsToAlign[ElementIndex])
190 Иначе
192   Возвращает false
```

<a id="sym-866947"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 239 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack(TArray<TSharedRef<FAutoAssignElement>> ElementsToStack)
```

AST · строки 239–277

```
241 Если (ElementsToStack.IsEmpty())
243   Завершает вызов без значения
246 Если (!EnsureValidPatchElements(ElementsToStack))
248   Завершает вызов без значения
251 Вызывает Algo::StableSortBy(ElementsToStack, &FAutoAssignElement::GetLowerBoundValue)
254 Объявляет — const TSharedRef<FAutoAssignElement>* const LargestElement = Algo::MaxElementBy(ElementsToStack, &FAutoAssignElement::GetSize);
256 Объявляет — const int64 EndingChannelForLargestExclusive = ElementsToStack[0]->GetLowerBoundValue() + (*LargestElement)->GetSize();
257 Объявляет — const bool bOffsetToLargestPatch = (EndingChannelForLargestExclusive - 1) / DMX_UNIVERSE_SIZE != ElementsToStack[0]->GetLowerBoundValue() / DMX_UNIVERSE_SIZE;
259 Объявляет — const int64 StackOnChannel = [&ElementsToStack, EndingChannelForLargestExclusive, bOffsetToLargestPatch]() { if (bOffsetToLargestPatch) { const int64 Offset = EndingChannelForLargestExclusive % DMX_UNIVERSE_SIZE; return FMath::Max(ElementsToStack[0]->GetLowerBoundValue() - Offset, (int64)DMX_UNIVERSE_SIZE); } else { return FMath::Max(ElementsToStack[0]->GetLowerBoundValue(), (int64)DMX_UNIVERSE_SIZE); } }();
272 Перебор — for (const TSharedRef<FAutoAssignElement>& Element : ElementsToStack)
274   Вызывает Element->SetAbsoluteStartingChannel(StackOnChannel)
275   Вызывает Element->ApplyToPatch()
```

<a id="sym-866948"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack::__anon26aef81c0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 260 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack::__anon26aef81c0202()
```

Лямбда AST · строки 260–270

```
259 Захват лямбды — [&ElementsToStack, EndingChannelForLargestExclusive, bOffsetToLargestPatch]
261 Если (bOffsetToLargestPatch)
263   Объявляет — const int64 Offset = EndingChannelForLargestExclusive % DMX_UNIVERSE_SIZE;
264   Возвращает FMath::Max(ElementsToStack[0]->GetLowerBoundValue() - Offset, (int64)DMX_UNIVERSE_SIZE)
266 Иначе
268   Возвращает FMath::Max(ElementsToStack[0]->GetLowerBoundValue(), (int64)DMX_UNIVERSE_SIZE)
```

<a id="sym-866949"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 279 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses(TArray<TSharedRef<FAutoAssignElement>> ElementsToSpread)
```

AST · строки 279–318

```
281 Если (ElementsToSpread.IsEmpty())
283   Завершает вызов без значения
286 Если (!EnsureValidPatchElements(ElementsToSpread))
288   Завершает вызов без значения
290 Вызывает Algo::StableSortBy(ElementsToSpread, &FAutoAssignElement::GetLowerBoundValue)
293 Объявляет — const TSharedRef<FAutoAssignElement>* const LargestElement = Algo::MaxElementBy(ElementsToSpread, &FAutoAssignElement::GetSize);
295 Объявляет — const int64 EndingChannelForLargestExclusive = ElementsToSpread[0]->GetLowerBoundValue() + (*LargestElement)->GetSize();
296 Объявляет — const bool bOffsetToLargestPatch = (EndingChannelForLargestExclusive - 1) / DMX_UNIVERSE_SIZE != ElementsToSpread[0]->GetLowerBoundValue() / DMX_UNIVERSE_SIZE;
298 Объявляет — int64 SpreadOnChannel = [&ElementsToSpread, EndingChannelForLargestExclusive, bOffsetToLargestPatch]() { if (bOffsetToLargestPatch) { const int64 Offset = EndingChannelForLargestExclusive % DMX_UNIVERSE_SIZE; return FMath::Max(ElementsToSpread[0]->GetLowerBoundValue() - Offset, (int64)DMX_UNIVERSE_SIZE); } else { return FMath::Max(ElementsToSpread[0]->GetLowerBoundValue(), (int64)DMX_UNIVERSE_SIZE); } }();
311 Перебор — for (const TSharedRef<FAutoAssignElement>& Element : ElementsToSpread)
313   Вызывает Element->SetAbsoluteStartingChannel(SpreadOnChannel)
314   Обновляет SpreadOnChannel операцией += с DMX_UNIVERSE_SIZE
316   Вызывает Element->ApplyToPatch()
```

<a id="sym-866950"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses::__anon26aef81c0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 299 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses::__anon26aef81c0302()
```

Лямбда AST · строки 299–309

```
298 Захват лямбды — [&ElementsToSpread, EndingChannelForLargestExclusive, bOffsetToLargestPatch]
300 Если (bOffsetToLargestPatch)
302   Объявляет — const int64 Offset = EndingChannelForLargestExclusive % DMX_UNIVERSE_SIZE;
303   Возвращает FMath::Max(ElementsToSpread[0]->GetLowerBoundValue() - Offset, (int64)DMX_UNIVERSE_SIZE)
305 Иначе
307   Возвращает FMath::Max(ElementsToSpread[0]->GetLowerBoundValue(), (int64)DMX_UNIVERSE_SIZE)
```

<a id="sym-866951"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AutoAssign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 320 · function

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AutoAssign(const TArray<TSharedRef<FAutoAssignElement>> & FreeElements,TArray<TSharedRef<FAutoAssignElement>> AutoAssignElements)
```

AST · строки 320–375

```
322 Если (AutoAssignElements.IsEmpty())
324   Завершает вызов без значения
327 Если (!EnsureValidPatchElements(AutoAssignElements))
329   Завершает вызов без значения
331 Вызывает Algo::StableSortBy(AutoAssignElements, &FAutoAssignElement::GetLowerBoundValue)
333 Объявляет — constexpr bool bRetainStacks = true;
334 Вызывает Align(AutoAssignElements, bRetainStacks)
336 Объявляет — TArray<int64> StartingChannels;
337 Перебор — for (const TSharedRef<FAutoAssignElement>& FreeElement : FreeElements)
339   Вызывает StartingChannels.Reset()
340   Объявляет — const int64 AssignToChannelAbsolute = FMath::Max(FreeElement->GetLowerBoundValue(), (int64)DMX_UNIVERSE_SIZE);
342   Объявляет — int64 Offset = AssignToChannelAbsolute - AutoAssignElements[0]->GetLowerBoundValue();
343   Перебор — for (const TSharedRef<FAutoAssignElement>& Element : AutoAssignElements)
345     Объявляет — const bool bFitsCurrentUniverse = (Element->GetLowerBoundValue() + Offset) / DMX_UNIVERSE_SIZE == (Element->GetUpperBoundValue() - 1 + Offset) / DMX_UNIVERSE_SIZE;
346     Если (bFitsCurrentUniverse)
348       Объявляет — const int64 NewStartingChannel = Element->GetLowerBoundValue() + Offset;
349       Вызывает StartingChannels.Add(NewStartingChannel)
351     Иначе
354       Объявляет — const int64 OldStartingChannel = Element->GetLowerBoundValue() + Offset;
355       Объявляет — const int64 NewStartingChannel = (Element->GetLowerBoundValue() + Offset + DMX_UNIVERSE_SIZE) / DMX_UNIVERSE_SIZE * DMX_UNIVERSE_SIZE;
357       Вызывает StartingChannels.Add(NewStartingChannel)
359       Обновляет Offset операцией += с NewStartingChannel - OldStartingChannel
363   Объявляет — const TRange<int64> AssignedRange(StartingChannels[0], StartingChannels.Last() + AutoAssignElements.Last()->GetSize() - 1);
364   Если (AssignedRange.Size<int64>() <= FreeElement->GetSize())
366     Цикл — for (int64 ElementIndex = 0; ElementIndex < AutoAssignElements.Num(); ElementIndex++)
368       Вызывает AutoAssignElements[ElementIndex]->SetAbsoluteStartingChannel(StartingChannels[ElementIndex])
369       Вызывает AutoAssignElements[ElementIndex]->ApplyToPatch()
372     Завершает вызов без значения
```

<a id="sym-866952"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AreElementsStacked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 377 · function

```
bool UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AreElementsStacked(const TSharedRef<FAutoAssignElement> & FirstElement,const TSharedRef<FAutoAssignElement> & SecondElement)
```

AST · строки 377–398

```
379 Если (FirstElement->GetLowerBoundValue() != SecondElement->GetLowerBoundValue() || FirstElement->GetUpperBoundValue() != SecondElement->GetUpperBoundValue())
382   Возвращает false
385 Объявляет — const UDMXEntityFixturePatch* FirstFixturePatch = FirstElement->GetFixturePatch();
386 Объявляет — const UDMXEntityFixturePatch* SecondFixturePatch = SecondElement->GetFixturePatch();
388 Если (FirstFixturePatch && SecondFixturePatch)
390   Возвращает FirstFixturePatch->GetFixtureType() && FirstFixturePatch->GetFixtureType() == SecondFixturePatch->GetFixtureType()
394 Иначе
396   Возвращает FirstElement->GetSize() == SecondElement->GetSize()
```

<a id="sym-866953"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 400 · function

```
bool UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements(const TArray<TSharedRef<FAutoAssignElement>> & Elements)
```

AST · строки 400–415

```
402 Объявляет — const bool bValidElements = Algo::FindByPredicate(Elements, [](const TSharedRef<FAutoAssignElement>& Element) { // Find an invalid element return Element->GetLowerBoundValue() > Element->GetUpperBoundValue() || Element->GetSize() < 0 || Element->GetSize() > DMX_UNIVERSE_SIZE; }) == nullptr;
410 Если (!ensureMsgf(bValidElements, TEXT("Elements to assign are not in valid DMX range. Ignoring call.")))
412   Возвращает false
414 Возвращает true
```

<a id="sym-866954"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements::__anon26aef81c0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 403 · function

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements::__anon26aef81c0402(const TSharedRef<FAutoAssignElement>& Element)
```

Лямбда AST · строки 403–409

```
402 Захват лямбды — []
405 Возвращает Element->GetLowerBoundValue() > Element->GetUpperBoundValue() || Element->GetSize() < 0 || Element->GetSize() > DMX_UNIVERSE_SIZE
```

<a id="sym-866955"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Assign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 421 · function

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::Assign(TArray<UDMXEntityFixturePatch * > FixturePatches,int32 AssignToUniverse,int32 AssignToChannel)
```

AST · строки 421–428

```
423 Объявляет — FAutoAssignUtility Instance;
425 Объявляет — using namespace Private;
426 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> PatchElements = Instance.CreatePatchElements(FixturePatches);
427 Возвращает FAutoAssignElementsUtility::Assign(PatchElements, AssignToUniverse, AssignToChannel)
```

<a id="sym-866956"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Align

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 430 · function

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::Align(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

AST · строки 430–439

```
432 Объявляет — FAutoAssignUtility Instance;
434 Объявляет — using namespace Private;
435 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> PatchElements = Instance.CreatePatchElements(FixturePatches);
437 Объявляет — constexpr bool bRetainStacks = false;
438 Вызывает FAutoAssignElementsUtility::Align(PatchElements, bRetainStacks)
```

<a id="sym-866957"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Stack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 441 · function

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::Stack(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

AST · строки 441–448

```
443 Объявляет — FAutoAssignUtility Instance;
445 Объявляет — using namespace Private;
446 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> PatchElements = Instance.CreatePatchElements(FixturePatches);
447 Вызывает FAutoAssignElementsUtility::Stack(PatchElements)
```

<a id="sym-866958"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::SpreadOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 450 · function

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::SpreadOverUniverses(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

AST · строки 450–457

```
452 Объявляет — FAutoAssignUtility Instance;
454 Объявляет — using namespace Private;
455 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> PatchElements = Instance.CreatePatchElements(FixturePatches);
456 Вызывает FAutoAssignElementsUtility::SpreadOverUniverses(PatchElements)
```

<a id="sym-866959"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 459 · function

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssign(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,TArray<UDMXEntityFixturePatch * > FixturePatches,int32 UserDefinedUniverse,int32 UserDefinedChannel)
```

AST · строки 459–463

```
461 Объявляет — FAutoAssignUtility Instance;
462 Возвращает Instance.AutoAssignInternal(Mode, DMXEditor, FixturePatches, UserDefinedUniverse, UserDefinedChannel)
```

<a id="sym-866960"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 465 · function

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,TArray<UDMXEntityFixturePatch * > FixturePatches,int32 UserDefinedUniverse,int32 UserDefinedChannel)
```

AST · строки 465–490

```
467 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary(FixturePatches);
468 Если (!DMXLibrary)
470   Возвращает 1
473 Объявляет — using namespace Private;
474 Объявляет — const int64 AbsoluteStartingChannel = FindAbsoluteStartingChannel(Mode, DMXEditor , *DMXLibrary, FixturePatches, UserDefinedUniverse, UserDefinedChannel);
475 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> FreeElements = CreateFreeElements(*DMXLibrary, FixturePatches, AbsoluteStartingChannel);
476 Объявляет — const TArray<TSharedRef<FAutoAssignElement>> PatchElements = CreatePatchElements(FixturePatches);
478 Вызывает FAutoAssignElementsUtility::AutoAssign(FreeElements, PatchElements)
480 Объявляет — const TSharedRef<FAutoAssignElement>* const FirstPatchElementPtr = Algo::FindByPredicate(PatchElements, [](const TSharedRef<FAutoAssignElement>& Element) { return Element->GetLowerBoundValue(); });
484 Если (!ensureMsgf(FirstPatchElementPtr, TEXT("Unexpected FAutoAssignElementsUtility::AutoAssign cannot find first patch elements.")))
486   Возвращает 1
489 Возвращает (*FirstPatchElementPtr)->GetLowerBoundValue() / DMX_UNIVERSE_SIZE
```

<a id="sym-866961"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal::__anon26aef81c0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 481 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal::__anon26aef81c0502(const TSharedRef<FAutoAssignElement>& Element)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — []
482 Возвращает Element->GetLowerBoundValue()
```

<a id="sym-866962"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 492 · function

```
int64 UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches,int32 UniverseUnderMouse,int32 UserDefinedChannel) const
```

AST · строки 492–559

```
494 Если (!ensureMsgf(!FixturePatches.IsEmpty() && !FixturePatches.Contains(nullptr), TEXT("Unexpected no fixture patches or null entry in Fixture Patches. Expected to be handled during FAutoAssignUtility construction.")))
496   Возвращает DMX_UNIVERSE_SIZE
499 Если (!ensureMsgf( Mode != EAutoAssignMode::UserDefinedChannel || (UniverseUnderMouse > 0 && UniverseUnderMouse <= DMX_UNIVERSE_SIZE && UserDefinedChannel > 0 && UserDefinedChannel <= DMX_UNIVERSE_SIZE), TEXT("Trying to auto assign to channel under mouse, but provided channels are not valid. Skipping auto assign.")))
504   Возвращает DMX_UNIVERSE_SIZE
507 Если (Mode == EAutoAssignMode::UserDefinedChannel)
509   Возвращает (int64)UniverseUnderMouse * DMX_UNIVERSE_SIZE + UserDefinedChannel - 1
511 Иначе
511   Если (Mode == EAutoAssignMode::SelectedUniverse)
513     Возвращает DMXEditor->GetFixturePatchSharedData()->GetSelectedUniverse() * DMX_UNIVERSE_SIZE
515   Иначе
515     Если (Mode == EAutoAssignMode::FirstReachableUniverse)
517       Объявляет — const FDMXInputPortSharedRef* const FirstReachableInputPortPtr = Algo::MinElementBy(DMXLibrary.GetInputPorts(), &FDMXInputPort::GetLocalUniverseStart);
518       Объявляет — const FDMXOutputPortSharedRef* const FirstReachableOutputPortPtr = Algo::MinElementBy(DMXLibrary.GetOutputPorts(), &FDMXOutputPort::GetLocalUniverseStart);
520       Если (FirstReachableInputPortPtr && FirstReachableOutputPortPtr)
522         Возвращает (int64)FMath::Max((*FirstReachableInputPortPtr)->GetLocalUniverseStart(), (*FirstReachableOutputPortPtr)->GetLocalUniverseStart()) * DMX_UNIVERSE_SIZE
524       Иначе
524         Если (FirstReachableInputPortPtr)
526           Возвращает (int64)(*FirstReachableInputPortPtr)->GetLocalUniverseStart() * DMX_UNIVERSE_SIZE
528         Иначе
528           Если (FirstReachableOutputPortPtr)
530             Возвращает (int64)(*FirstReachableOutputPortPtr)->GetLocalUniverseStart() * DMX_UNIVERSE_SIZE
534       Возвращает DMX_UNIVERSE_SIZE
536     Иначе
536       Если (Mode == EAutoAssignMode::AfterLastPatchedUniverse)
538         Объявляет — const TArray<UDMXEntityFixturePatch*> OtherPatches = FindOtherPatchesInLibrary(DMXLibrary, FixturePatches);
540         Объявляет — const UDMXEntityFixturePatch* const* LastOtherFixturePatchPtr = Algo::MaxElementBy(OtherPatches, [](const UDMXEntityFixturePatch* OtherPatch) { return OtherPatch->GetUniverseID() * DMX_UNIVERSE_SIZE + OtherPatch->GetStartingChannel() + OtherPatch->GetChannelSpan(); });
545         Если (LastOtherFixturePatchPtr)
547           Возвращает (int64)(*LastOtherFixturePatchPtr)->GetUniverseID() * DMX_UNIVERSE_SIZE + (*LastOtherFixturePatchPtr)->GetStartingChannel() + (*LastOtherFixturePatchPtr)->GetChannelSpan() - 1
549         Иначе
551           Возвращает DMX_UNIVERSE_SIZE
554       Иначе
556         Вызывает checkf(0, TEXT("Unhandled enum value in FAutoAssignUtility::FindAbsoluteStartingChannel"))
557         Возвращает DMX_UNIVERSE_SIZE
```

<a id="sym-866963"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel::__anon26aef81c0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 541 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel::__anon26aef81c0602(const UDMXEntityFixturePatch* OtherPatch)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — []
542 Возвращает OtherPatch->GetUniverseID() * DMX_UNIVERSE_SIZE + OtherPatch->GetStartingChannel() + OtherPatch->GetChannelSpan()
```

<a id="sym-866964"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 561 · function

```
UDMXLibrary * UE::DMXEditor::AutoAssign::FAutoAssignUtility::GetDMXLibrary(TArray<UDMXEntityFixturePatch * > FixturePatches) const
```

AST · строки 561–586

```
563 Если (FixturePatches.IsEmpty())
565   Возвращает nullptr
567 Вызывает FixturePatches.Remove(nullptr)
570 Объявляет — UDMXLibrary* DMXLibrary = FixturePatches[0]->GetParentLibrary();
571 Если (!ensureMsgf(DMXLibrary, TEXT("Trying to auto assign fixture patches but the DMX Library of its patches is not valid.")))
573   Возвращает nullptr
575 Вызывает check(DMXLibrary)
577 Перебор — for (const UDMXEntityFixturePatch* FixturePatch : FixturePatches)
579   Если (!ensureMsgf(FixturePatch->GetParentLibrary() == DMXLibrary, TEXT("Trying to auto assign fixture patches, but the patches don't share a common DMX Library. This is not supported")))
581     Возвращает nullptr
585 Возвращает DMXLibrary
```

<a id="sym-866965"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 588 · function

```
TArray<TSharedRef<Private::FAutoAssignElement>> UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements(UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches,int64 AbsoluteStartingChannel) const
```

AST · строки 588–622

```
590 Объявляет — using namespace Private;
591 Объявляет — TArray<UDMXEntityFixturePatch*> OtherPatchesInLibrary = FindOtherPatchesInLibrary(DMXLibrary, FixturePatches);
592 Вызывает Algo::StableSortBy(OtherPatchesInLibrary, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); })
597 Объявляет — TArray<FAutoAssignElement> OtherPatchElements;
598 Перебор — for (UDMXEntityFixturePatch* FixturePatch : OtherPatchesInLibrary)
600   Если (IsValid(FixturePatch))
602     Вызывает OtherPatchElements.Add(FAutoAssignElement(*FixturePatch))
606 Объявляет — TArray<TSharedRef<FAutoAssignElement>> FreeElements;
607 Объявляет — int64 StartingChannelOfFreeRange = FMath::Max(AbsoluteStartingChannel, (int64)DMX_UNIVERSE_SIZE);
608 Перебор — for (const FAutoAssignElement& OtherPatchElement : OtherPatchElements)
610   Если (StartingChannelOfFreeRange < OtherPatchElement.GetUpperBoundValue())
612     Объявляет — const TRange<int64> FreeRange(StartingChannelOfFreeRange, OtherPatchElement.GetLowerBoundValue() - 1);
613     Вызывает FreeElements.Add(MakeShared<FAutoAssignElement>(FreeRange))
615     Записывает в StartingChannelOfFreeRange значение OtherPatchElement.GetUpperBoundValue()
618 Объявляет — const TSharedRef<FAutoAssignElement> LastFreeElement = MakeShared<FAutoAssignElement>(TRange<int64>(StartingChannelOfFreeRange, std::numeric_limits<int64>::max()));
619 Вызывает FreeElements.Add(LastFreeElement)
621 Возвращает FreeElements
```

<a id="sym-866966"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements::__anon26aef81c0702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 593 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements::__anon26aef81c0702(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — []
594 Возвращает FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
```

<a id="sym-866967"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 624 · function

```
TArray<TSharedRef<Private::FAutoAssignElement>> UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements(TArray<UDMXEntityFixturePatch * > FixturePatches) const
```

AST · строки 624–651

```
626 Объявляет — using namespace Private;
627 Объявляет — TArray<TSharedRef<FAutoAssignElement>> PatchElements;
628 Если (!ensureMsgf(!FixturePatches.IsEmpty() && !FixturePatches.Contains(nullptr), TEXT("Unexpected no fixture patches or null entry in Fixture Patches. Expected to be handled during FAutoAssignUtility construction.")))
630   Возвращает PatchElements
633 Вызывает Algo::StableSortBy(FixturePatches, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); })
638 Вызывает Algo::TransformIf(FixturePatches, PatchElements, [](UDMXEntityFixturePatch* FixturePatch) { return IsValid(FixturePatch); }, [](UDMXEntityFixturePatch* FixturePatch) { return MakeShared<FAutoAssignElement>(*FixturePatch); })
648 Вызывает Algo::StableSortBy(PatchElements, &FAutoAssignElement::GetLowerBoundValue)
650 Возвращает PatchElements
```

<a id="sym-866968"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 634 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0802(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — []
635 Возвращает FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
```

<a id="sym-866969"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 640 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0902(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — []
641 Возвращает IsValid(FixturePatch)
```

<a id="sym-866970"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 644 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements::__anon26aef81c0a02(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Возвращает MakeShared<FAutoAssignElement>(*FixturePatch)
```

<a id="sym-866971"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 653 · function

```
TArray<UDMXEntityFixturePatch * > UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary(const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches) const
```

AST · строки 653–671

```
655 Объявляет — TArray<UDMXEntityFixturePatch*> Result = DMXLibrary.GetEntitiesTypeCast<UDMXEntityFixturePatch>();
656 Вызывает Result.RemoveAll([FixturePatches](const UDMXEntityFixturePatch* FixturePatch) { return !FixturePatch || !FixturePatch->GetFixtureType() || FixturePatches.Contains(FixturePatch); })
665 Вызывает Algo::StableSortBy(Result, [](UDMXEntityFixturePatch* FixturePatch) { return ((uint64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE) + FixturePatch->GetStartingChannel(); })
670 Возвращает Result
```

<a id="sym-866972"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary::__anon26aef81c0b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 657 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary::__anon26aef81c0b02(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 657–662

```
656 Захват лямбды — [FixturePatches]
658 Возвращает !FixturePatch || !FixturePatch->GetFixtureType() || FixturePatches.Contains(FixturePatch)
```

<a id="sym-866973"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary::__anon26aef81c0c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.cpp, строка 666 · function

```
UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary::__anon26aef81c0c02(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — []
667 Возвращает ((uint64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE) + FixturePatch->GetStartingChannel()
```

<a id="sym-866974"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 24 · prototype

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(int64 LowerBoundInclusive,int64 UpperBoundExclusive)
```

[Разбор связанной реализации](symbols-0867.md#sym-866932)

<a id="sym-866975"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 25 · prototype

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(const TRange<int64> & InAbsoluteRange)
```

[Разбор связанной реализации](symbols-0867.md#sym-866933)

<a id="sym-866976"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 26 · prototype

```
UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::FAutoAssignElement(UDMXEntityFixturePatch & FixturePatch)
```

[Разбор связанной реализации](symbols-0867.md#sym-866934)

<a id="sym-866977"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetLowerBoundValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 29 · prototype

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetLowerBoundValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866938)

Комментарий исходника

```
Returns the lower bound value, inclusive
```

<a id="sym-866978"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUpperBoundValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 32 · prototype

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUpperBoundValue() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866939)

Комментарий исходника

```
Returns the upper bound value, exclusive
```

<a id="sym-866979"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetSize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 35 · prototype

```
int64 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetSize() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866937)

Комментарий исходника

```
Returns the size
```

<a id="sym-866980"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 38 · function

```
const TRange<int64> & UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetRange() const
```

Границы Ctags · строки 38–38

```
38 Возвращает AbsoluteRange
```

<a id="sym-866981"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::SetAbsoluteStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 41 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::SetAbsoluteStartingChannel(int64 NewStartingAddress)
```

[Разбор связанной реализации](symbols-0867.md#sym-866940)

Комментарий исходника

```
Sets the absolute starting channel
```

<a id="sym-866982"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::AlignAfter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 44 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::AlignAfter(const TSharedRef<FAutoAssignElement> & Other)
```

[Разбор связанной реализации](symbols-0867.md#sym-866941)

Комментарий исходника

```
Aligns this element after the other
```

<a id="sym-866983"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::ApplyToPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 47 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::ApplyToPatch()
```

[Разбор связанной реализации](symbols-0867.md#sym-866942)

Комментарий исходника

```
If the element has a patch, writes the current range to the patch
```

<a id="sym-866984"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 50 · prototype

```
UDMXEntityFixturePatch * UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866943)

Комментарий исходника

```
Returns the fixture patch, or nullptr if the element has no patch
```

<a id="sym-866985"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 53 · prototype

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetUniverse() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866935)

<a id="sym-866986"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 54 · prototype

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElement::GetChannel() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866936)

<a id="sym-866987"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Assign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 73 · prototype

```
int32 UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Assign(TArray<TSharedRef<FAutoAssignElement>> ElementsToAssign,int32 AssignToUniverse,int32 AssignToChannel)
```

[Разбор связанной реализации](symbols-0867.md#sym-866944)

Комментарий исходника

```
Assigns the elements. Returns the universe of the first assigned patch
```

<a id="sym-866988"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 76 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Align(TArray<TSharedRef<FAutoAssignElement>> ElementsToAlign,bool bRetainStacks)
```

[Разбор связанной реализации](symbols-0867.md#sym-866945)

Комментарий исходника

```
Aligns the elements. If bRetainStacks is true, retains stacks instead of aligning them too.
```

<a id="sym-866989"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 79 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::Stack(TArray<TSharedRef<FAutoAssignElement>> ElementsToStack)
```

[Разбор связанной реализации](symbols-0867.md#sym-866947)

Комментарий исходника

```
Stacks the elements
```

<a id="sym-866990"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 82 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::SpreadOverUniverses(TArray<TSharedRef<FAutoAssignElement>> ElementsToSpread)
```

[Разбор связанной реализации](symbols-0867.md#sym-866949)

Комментарий исходника

```
Spreads the elements over universes
```

<a id="sym-866991"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AutoAssign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 85 · prototype

```
void UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AutoAssign(const TArray<TSharedRef<FAutoAssignElement>> & FreeElements,TArray<TSharedRef<FAutoAssignElement>> AutoAssignElements)
```

[Разбор связанной реализации](symbols-0867.md#sym-866951)

Комментарий исходника

```
Auto-assigns a set of elements to free elements. Note, free elements need be in the range of { DMX_UNIVERSE_SIZE, std::numeric_limits<int64>::Max() ), ensured.
```

<a id="sym-866992"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AreElementsStacked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 89 · prototype

```
bool UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::AreElementsStacked(const TSharedRef<FAutoAssignElement> & FirstElement,const TSharedRef<FAutoAssignElement> & SecondElement)
```

[Разбор связанной реализации](symbols-0867.md#sym-866952)

Комментарий исходника

```
Returns true if the elements are stacked.
```

<a id="sym-866993"></a>

## UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 92 · prototype

```
bool UE::DMXEditor::AutoAssign::Private::FAutoAssignElementsUtility::EnsureValidPatchElements(const TArray<TSharedRef<FAutoAssignElement>> & Elements)
```

[Разбор связанной реализации](symbols-0867.md#sym-866953)

Комментарий исходника

```
Returns true if elments are in valid DMX range. Hits an ensure condition if elements are not valid.
```

<a id="sym-866994"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Assign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 112 · prototype

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::Assign(TArray<UDMXEntityFixturePatch * > FixturePatches,int32 AssignToUniverse,int32 AssignToChannel)
```

[Разбор связанной реализации](symbols-0867.md#sym-866955)

Комментарий исходника

```
Aligns FixturePatches
```

<a id="sym-866995"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Align

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 115 · prototype

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::Align(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

[Разбор связанной реализации](symbols-0867.md#sym-866956)

Комментарий исходника

```
Aligns FixturePatches
```

<a id="sym-866996"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::Stack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 118 · prototype

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::Stack(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

[Разбор связанной реализации](symbols-0867.md#sym-866957)

Комментарий исходника

```
Stacks FixturePatches
```

<a id="sym-866997"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::SpreadOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 121 · prototype

```
void UE::DMXEditor::AutoAssign::FAutoAssignUtility::SpreadOverUniverses(TArray<UDMXEntityFixturePatch * > FixturePatches)
```

[Разбор связанной реализации](symbols-0867.md#sym-866958)

Комментарий исходника

```
Auto assigns FixturePatches, one patch per Universe. Returns the Universe the first patch was auto assigned to.
```

<a id="sym-866998"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssign

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 124 · prototype

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssign(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,TArray<UDMXEntityFixturePatch * > FixturePatches,int32 UniverseUnderMouse=0,int32 UserDefinedChannel=0)
```

[Разбор связанной реализации](symbols-0867.md#sym-866959)

Комментарий исходника

```
Auto assigns FixturePatches. Returns the Universe the first patch was auto assigned to.
```

<a id="sym-866999"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 128 · prototype

```
int32 UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssignInternal(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,TArray<UDMXEntityFixturePatch * > FixturePatches,int32 UniverseUnderMouse=0,int32 UserDefinedChannel=0)
```

[Разбор связанной реализации](symbols-0867.md#sym-866960)

Комментарий исходника

```
Non-static implementation of auto assign
```

<a id="sym-867000"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 131 · prototype

```
int64 UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindAbsoluteStartingChannel(EAutoAssignMode Mode,const TSharedRef<FDMXEditor> & DMXEditor,const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches,int32 UniverseUnderMouse,int32 UserDefinedChannel) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866962)

Комментарий исходника

```
Finds the absolute starting channel from options
```

