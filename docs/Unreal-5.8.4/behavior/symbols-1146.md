# Записи 1145001–1146000

[По модулям](README.md) · [Предыдущий том](symbols-1145.md) · [Следующий том](symbols-1147.md)

<a id="sym-1145001"></a>

## AVREditorFloatingUI::GetScale

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 443 · function

```
float AVREditorFloatingUI::GetScale() const
```

AST · строки 443–446

```
445 Возвращает Scale
```

<a id="sym-1145002"></a>

## AVREditorFloatingUI::SetScale

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 448 · function

```
void AVREditorFloatingUI::SetScale(const float NewSize,const bool bScaleWidget)
```

AST · строки 448–458

```
450 Записывает в Scale значение NewSize
452 Если (bScaleWidget)
454   Объявляет — const float WorldScaleFactor = Owner->GetOwner().GetWorldScaleFactor();
455   Объявляет — const FVector NewScale( Scale * WorldScaleFactor );
456   Вызывает SetWidgetComponentScale(NewScale)
```

<a id="sym-1145003"></a>

## AVREditorFloatingUI::SetWidgetComponentScale

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 460 · function

```
void AVREditorFloatingUI::SetWidgetComponentScale(const FVector & InScale)
```

AST · строки 460–464

```
462 Объявляет — const float Aspect = (float)Resolution.X / (float)Resolution.Y;
463 Вызывает WidgetComponent->SetWorldScale3D(FVector(1.0f / InScale.X, 1.0f / (float)Resolution.X, 1.0f / (float)Resolution.Y / Aspect) * InScale)
```

<a id="sym-1145004"></a>

## AVREditorFloatingUI::GetID

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 466 · function

```
VREditorPanelID AVREditorFloatingUI::GetID() const
```

AST · строки 466–469

```
468 Возвращает UISystemID
```

<a id="sym-1145005"></a>

## AVREditorFloatingUI::GetSlateWidget

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 471 · function

```
TSharedPtr<SWidget> AVREditorFloatingUI::GetSlateWidget() const
```

AST · строки 471–474

```
473 Возвращает SlateWidget
```

<a id="sym-1145006"></a>

## AVREditorFloatingUI::SetWindowMesh

Source/Editor/VREditor/Private/UI/VREditorFloatingUI.cpp, строка 476 · function

```
void AVREditorFloatingUI::SetWindowMesh(class UStaticMesh * InWindowMesh)
```

AST · строки 476–480

```
478 Вызывает check(InWindowMesh != nullptr)
479 Вызывает WindowMeshComponent->SetStaticMesh(InWindowMesh)
```

<a id="sym-1145007"></a>

## AVREditorRadialFloatingUI::AVREditorRadialFloatingUI

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 32 · function

```
AVREditorRadialFloatingUI::AVREditorRadialFloatingUI()
```

AST · строки 32–47

```
33 Инициализирует — : Super(), Resolution( 0, 0 ), Owner( nullptr ), bShouldBeVisible(), FadeAlpha( 1.0f ), FadeDelay( 0.0f ), InitialScale( 1.0f )
41 Объявляет — const bool bTransient = true;
42 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"), bTransient);
43 Вызывает check(SceneComponent != nullptr)
44 Записывает в this->RootComponent значение SceneComponent
46 Записывает в DefaultGlowAmount значение 2.0f
```

<a id="sym-1145008"></a>

## AVREditorRadialFloatingUI::PostActorCreated

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 50 · function

```
void AVREditorRadialFloatingUI::PostActorCreated()
```

AST · строки 50–127

```
52 Вызывает Super::PostActorCreated()
54 Объявляет — const UVREditorAssetContainer& AssetContainer = UVREditorMode::LoadAssetContainer();
57 Записывает в WindowMeshComponent значение NewObject<UStaticMeshComponent>(this, TEXT("WindowMesh"))
58 Вызывает WindowMeshComponent->SetMobility(EComponentMobility::Movable)
59 Вызывает WindowMeshComponent->SetupAttachment(RootComponent)
60 Вызывает WindowMeshComponent->RegisterComponent()
61 Вызывает WindowMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
62 Вызывает WindowMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
64 Вызывает WindowMeshComponent->SetStaticMesh(AssetContainer.RadialMenuMainMesh)
65 Вызывает WindowMeshComponent->CreateAndSetMaterialInstanceDynamic(0)
66 Объявляет — UMaterialInstanceDynamic* DiskMaterial = Cast<UMaterialInstanceDynamic>(WindowMeshComponent->GetMaterial(0));
67 Записывает в GlowAmount значение DefaultGlowAmount
68 Вызывает DiskMaterial->SetScalarParameterValue("GlowAmount", GlowAmount)
69 Вызывает WindowMeshComponent->SetRelativeLocation(FVector(-4.0f, 0.0f, 0.0f))
70 Вызывает WindowMeshComponent->SetRelativeRotation(FRotator(-90.0f, 0.0f, 0.0f).Quaternion())
71 Вызывает WindowMeshComponent->SetRelativeScale3D(FVector(2.5f))
73 Вызывает WindowMeshComponent->SetGenerateOverlapEvents(false)
74 Вызывает WindowMeshComponent->SetCanEverAffectNavigation(false)
75 Записывает в WindowMeshComponent->bCastDynamicShadow значение false
76 Записывает в WindowMeshComponent->bCastStaticShadow значение false
77 Записывает в WindowMeshComponent->bAffectDistanceFieldLighting значение false
78 Записывает в WindowMeshComponent->bSelectable значение false
82 Записывает в ArrowMeshComponent значение NewObject<UStaticMeshComponent>(this, TEXT("ArrowMesh"))
83 Вызывает ArrowMeshComponent->SetMobility(EComponentMobility::Movable)
84 Вызывает ArrowMeshComponent->SetupAttachment(WindowMeshComponent)
85 Вызывает ArrowMeshComponent->RegisterComponent()
86 Вызывает ArrowMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
87 Вызывает ArrowMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
89 Вызывает ArrowMeshComponent->SetStaticMesh(AssetContainer.RadialMenuPointerMesh)
90 Вызывает ArrowMeshComponent->CreateAndSetMaterialInstanceDynamic(0)
91 Объявляет — UMaterialInstanceDynamic* ArrowMaterial = Cast<UMaterialInstanceDynamic>(ArrowMeshComponent->GetMaterial(0));
92 Записывает в ArrowAlpha значение 0.0f
93 Вызывает ArrowMaterial->SetScalarParameterValue("Alpha", ArrowAlpha)
94 Вызывает ArrowMeshComponent->SetGenerateOverlapEvents(false)
95 Вызывает ArrowMeshComponent->SetCanEverAffectNavigation(false)
96 Записывает в ArrowMeshComponent->bCastDynamicShadow значение false
97 Записывает в ArrowMeshComponent->bCastStaticShadow значение false
98 Записывает в ArrowMeshComponent->bAffectDistanceFieldLighting значение false
99 Записывает в ArrowMeshComponent->bSelectable значение false
100 Вызывает ArrowMeshComponent->SetVisibility(false)
104 Записывает в CentralWidgetComponent значение NewObject<UVREditorWidgetComponent>(this, TEXT("CentralWidget"))
105 Вызывает CentralWidgetComponent->SetupAttachment(RootComponent)
106 Вызывает CentralWidgetComponent->RegisterComponent()
107 Вызывает CentralWidgetComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
108 Вызывает CentralWidgetComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
109 Вызывает CentralWidgetComponent->SetGenerateOverlapEvents(false)
110 Вызывает CentralWidgetComponent->SetCanEverAffectNavigation(false)
111 Записывает в CentralWidgetComponent->bCastDynamicShadow значение false
112 Записывает в CentralWidgetComponent->bCastStaticShadow значение false
113 Записывает в CentralWidgetComponent->bAffectDistanceFieldLighting значение false
114 Записывает в CentralWidgetComponent->bSelectable значение false
115 Записывает в CentralWidgetComponent->PrimaryComponentTick.bTickEvenWhenPaused значение true
116 Если (CentralSlateWidget.IsValid())
118   Вызывает CentralWidgetComponent->SetSlateWidget(CentralSlateWidget)
120 Вызывает CentralWidgetComponent->SetEditTimeUsable(true)
121 Вызывает CentralWidgetComponent->SetTwoSided(false)
122 Вызывает CentralWidgetComponent->SetOpacityFromTexture(1.0f)
123 Вызывает CentralWidgetComponent->SetBackgroundColor(FLinearColor::Transparent)
124 Вызывает CentralWidgetComponent->SetBlendMode(EWidgetBlendMode::Transparent)
125 Вызывает CentralWidgetComponent->SetDrawSize(FVector2D(VREd::CentralWidgetX->GetFloat(), VREd::CentralWidgetY->GetFloat()))
```

<a id="sym-1145009"></a>

## AVREditorRadialFloatingUI::SetupWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 129 · function

```
void AVREditorRadialFloatingUI::SetupWidgetComponent(TSharedPtr<SWidget> SlateWidget)
```

AST · строки 129–166

```
132 Объявляет — const float WorldScaleFactor = GetOwner().GetOwner().GetWorldScaleFactor();
134 Объявляет — UVREditorWidgetComponent* NewWidgetComponent = NewObject<UVREditorWidgetComponent>(this);
135 Вызывает NewWidgetComponent->SetEditTimeUsable(true)
136 Вызывает NewWidgetComponent->SetupAttachment(RootComponent)
137 Записывает в NewWidgetComponent->PrimaryComponentTick.bTickEvenWhenPaused значение true
138 Вызывает AddOwnedComponent(NewWidgetComponent)
139 Вызывает NewWidgetComponent->RegisterComponent()
141 Записывает в InitialScale значение Scale
142 Вызывает NewWidgetComponent->SetTwoSided( false )
143 Вызывает NewWidgetComponent->SetOpacityFromTexture( 1.0f )
144 Вызывает NewWidgetComponent->SetBackgroundColor( FLinearColor::Transparent )
145 Вызывает NewWidgetComponent->SetBlendMode( EWidgetBlendMode::Masked )
147 Объявляет — const int32 PositionSoFar = WidgetComponents.Num();
148 Объявляет — const float Radius = 14.0f * WorldScaleFactor;
149 Объявляет — float RadialX = -Radius * FMath::Sin(PositionSoFar * ((2.0f*PI) / NumberOfEntries));
150 Объявляет — float RadialY = Radius * FMath::Cos(PositionSoFar * ((2.0f*PI) / NumberOfEntries));
151 Вызывает NewWidgetComponent->SetRelativeScale3D(FVector(1.0f / 25.0f) * WorldScaleFactor)
152 Вызывает NewWidgetComponent->SetRelativeLocation(FVector(0.0f, RadialX, RadialY))
156 Вызывает NewWidgetComponent->SetDrawSize( FVector2D(Resolution.X, Resolution.Y ) )
159 Если ( SlateWidget.IsValid() )
161   Вызывает NewWidgetComponent->SetSlateWidget( SlateWidget.ToSharedRef() )
164 Вызывает WidgetComponents.Add(NewWidgetComponent)
```

<a id="sym-1145010"></a>

## AVREditorRadialFloatingUI::Reset

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 168 · function

```
void AVREditorRadialFloatingUI::Reset()
```

AST · строки 168–186

```
170 Перебор — for (UVREditorWidgetComponent* WidgetComponent : WidgetComponents)
172   Если (WidgetComponent != nullptr)
175     Вызывает WidgetComponent->SetSlateWidget(nullptr)
176     Вызывает WidgetComponent->DestroyComponent()
180 Перебор — for (TSharedPtr<SWidget> &SlateWidget : SlateWidgets)
182   Записывает в SlateWidget значение nullptr
184 Вызывает WidgetComponents.Empty()
185 Вызывает SlateWidgets.Empty()
```

<a id="sym-1145011"></a>

## AVREditorRadialFloatingUI::SetSlateWidget

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 188 · function

```
void AVREditorRadialFloatingUI::SetSlateWidget(UVREditorUISystem & InitOwner,const TSharedRef<SWidget> & InitSlateWidget,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

AST · строки 188–206

```
190 Записывает в Owner значение &InitOwner
191 Вызывает SetVRMode( &Owner->GetOwner() )
193 Вызывает InitSlateWidget->SetVisibility(EVisibility::Visible)
195 Вызывает SlateWidgets.Add(InitSlateWidget)
197 Записывает в Resolution значение InitResolution
198 Вызывает check( Resolution.X > 0 && Resolution.Y > 0 )
200 Записывает в Scale значение InitScale
201 Записывает в InitialScale значение Scale
203 Вызывает SetDockedTo( InitDockedTo )
205 Вызывает SetupWidgetComponent(InitSlateWidget)
```

<a id="sym-1145012"></a>

## AVREditorRadialFloatingUI::Destroyed

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 208 · function

```
void AVREditorRadialFloatingUI::Destroyed()
```

AST · строки 208–230

```
210 Перебор — for (UVREditorWidgetComponent* WidgetComponent : WidgetComponents)
212   Если (WidgetComponent != nullptr)
215     Вызывает WidgetComponent->SetSlateWidget(nullptr)
216     Записывает в WidgetComponent значение nullptr
220 Вызывает CentralWidgetComponent->SetSlateWidget(nullptr)
221 Записывает в CentralWidgetComponent значение nullptr
223 Перебор — for(TSharedPtr<SWidget> &SlateWidget : SlateWidgets)
225   Записывает в SlateWidget значение nullptr
227 Записывает в CentralSlateWidget значение nullptr
229 Вызывает Super::Destroyed()
```

<a id="sym-1145013"></a>

## AVREditorRadialFloatingUI::SetTransform

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 232 · function

```
void AVREditorRadialFloatingUI::SetTransform(const FTransform & Transform)
```

AST · строки 232–263

```
234 Объявляет — const FVector AnimatedScale = CalculateAnimatedScale();
235 Объявляет — const float WorldScaleFactor = GetOwner().GetOwner().GetWorldScaleFactor();
236 Объявляет — FTransform AnimatedTransform = Transform;
237 Вызывает AnimatedTransform.SetScale3D( AnimatedTransform.GetScale3D() * AnimatedScale )
239 Объявляет — const float Aspect = ( float ) Resolution.X / ( float ) Resolution.Y;
241 Вызывает RootComponent->SetWorldLocation( AnimatedTransform.GetLocation() )
242 Вызывает RootComponent->SetWorldRotation( AnimatedTransform.GetRotation() )
245 Объявляет — const float WindowMeshSize = 20.0f;
246 Объявляет — const FVector WindowMeshScale = FVector( GetSize().X / WindowMeshSize, GetSize().Y / WindowMeshSize, 1.0f) * AnimatedScale * WorldScaleFactor;
250 Вызывает WindowMeshComponent->SetRelativeScale3D(WindowMeshScale)
252 Вызывает CentralWidgetComponent->SetRelativeScale3D(FVector(1.0f / 100.0f) * WorldScaleFactor)
253 Цикл — for (int32 Index = 0; Index < WidgetComponents.Num(); Index++)
255   Объявляет — const float Radius = 14.0f * WorldScaleFactor;
256   Объявляет — float RadialX = -Radius * FMath::Sin(Index * ((2.0f*PI) / NumberOfEntries));
257   Объявляет — float RadialY = Radius * FMath::Cos(Index * ((2.0f*PI) / NumberOfEntries));
259   Вызывает WidgetComponents[Index]->SetRelativeLocation(FVector(0.0f, RadialX, RadialY))
261 Вызывает CentralWidgetComponent->SetRelativeLocation(FVector(2.0f*(WorldScaleFactor), 0.0f, 0.0f))
262 Вызывает WindowMeshComponent->SetRelativeLocation(FVector(-4.0f*(WorldScaleFactor), 0.0f, 0.0f))
```

<a id="sym-1145014"></a>

## AVREditorRadialFloatingUI::UpdateFadingState

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 266 · function

```
void AVREditorRadialFloatingUI::UpdateFadingState(const float DeltaTime)
```

AST · строки 266–350

```
268 Если (WindowMeshComponent != nullptr)
270   Объявляет — UMaterialInstanceDynamic* DiskMaterial = Cast<UMaterialInstanceDynamic>(WindowMeshComponent->GetMaterial(0));
271   Если (GlowAmount > DefaultGlowAmount)
273     Записывает в GlowAmount значение FMath::Max(DefaultGlowAmount, GlowAmount - VREd::RadialUIFadeSpeed->GetFloat() * DeltaTime)
275   Вызывает DiskMaterial->SetScalarParameterValue("GlowAmount", GlowAmount)
277 Если (ArrowMeshComponent != nullptr)
279   Объявляет — UMaterialInstanceDynamic* ArrowMaterial = Cast<UMaterialInstanceDynamic>(ArrowMeshComponent->GetMaterial(0));
280   Если (ArrowAlpha < 1.0 && ArrowMeshComponent->IsVisible())
282     Записывает в ArrowAlpha значение FMath::Min(1.0f, ArrowAlpha + VREd::RadialUIFadeSpeed->GetFloat() * DeltaTime)
284   Если (!ArrowMeshComponent->IsVisible())
286     Записывает в ArrowAlpha значение 0.0f
288   Вызывает ArrowMaterial->SetScalarParameterValue("Alpha", ArrowAlpha)
290 Если (FadeDelay > 0.f)
292   Обновляет FadeDelay операцией -= с DeltaTime
294 Иначе
296   Если (bShouldBeVisible.GetValue())
298     Обновляет FadeAlpha операцией += с VREd::RadialUIFadeSpeed->GetFloat() * DeltaTime
300   Иначе
302     Обновляет FadeAlpha операцией -= с VREd::RadialUIFadeSpeed->GetFloat() * DeltaTime
304   Записывает в FadeAlpha значение FMath::Clamp(FadeAlpha, 0.0f, 1.0f)
306   Если (FadeAlpha > 0.0f + KINDA_SMALL_NUMBER)
309     Если (IsHidden())
311       Вызывает SetHidden(false)
312       Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
313       Вызывает GetComponents(ComponentArray)
314       Перебор — for (USceneComponent* Component : ComponentArray)
316         Вызывает Component->SetVisibility(true)
318       Записывает в FadeDelay значение 0.0f
322   Если (FadeAlpha >= 1.0f - KINDA_SMALL_NUMBER)
326   Иначе
326     Если (FadeAlpha <= 0.0f + KINDA_SMALL_NUMBER)
329       Если (!IsHidden())
331         Вызывает SetHidden(true)
332         Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
333         Вызывает GetComponents(ComponentArray)
334         Перебор — for (USceneComponent* Component : ComponentArray)
336           Вызывает Component->SetVisibility(false)
338         Записывает в FadeDelay значение 0.0f
343   Объявляет — const float UIBrightness = FadeAlpha * GetDefault<UVRModeSettings>()->UIBrightness;
343   Операция — ;
344   Перебор — for (UVREditorWidgetComponent* WidgetComponent : WidgetComponents)
346     Вызывает WidgetComponent->SetTintColorAndOpacity(FLinearColor(UIBrightness, UIBrightness, UIBrightness).CopyWithNewOpacity(FadeAlpha))
```

<a id="sym-1145015"></a>

## AVREditorRadialFloatingUI::CalculateAnimatedScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 352 · function

```
FVector AVREditorRadialFloatingUI::CalculateAnimatedScale() const
```

AST · строки 352–367

```
354 Объявляет — const float AnimationOvershootAmount = 0.7f;
355 Объявляет — float EasedAlpha = UVREditorMode::OvershootEaseOut( FadeAlpha, AnimationOvershootAmount );
356 Записывает в EasedAlpha значение FMath::Clamp(EasedAlpha, 0.01f, 1.0f + AnimationOvershootAmount)
359 Объявляет — const float ZScale = FMath::Max( 0.001f, EasedAlpha );
360 Объявляет — const float YScale = FMath::Max( 0.001f, 0.7f + 0.3f * EasedAlpha );
362 Объявляет — FVector AnimatedScale = FVector( 1.0f, YScale, ZScale );
363 Обновляет AnimatedScale.Y операцией *= с YScale
364 Обновляет AnimatedScale.Z операцией *= с ZScale
366 Возвращает AnimatedScale
```

<a id="sym-1145016"></a>

## AVREditorRadialFloatingUI::SetCollision

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 369 · function

```
void AVREditorRadialFloatingUI::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

AST · строки 369–381

```
371 Вызывает WindowMeshComponent->SetCollisionEnabled(InCollisionType)
372 Вызывает WindowMeshComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
373 Вызывает WindowMeshComponent->SetCollisionObjectType(InCollisionChannel)
375 Перебор — for (UVREditorWidgetComponent* WidgetComponent : WidgetComponents)
377   Вызывает WidgetComponent->SetCollisionEnabled(InCollisionType)
378   Вызывает WidgetComponent->SetCollisionResponseToAllChannels(InCollisionResponse)
379   Вызывает WidgetComponent->SetCollisionObjectType(InCollisionChannel)
```

<a id="sym-1145017"></a>

## AVREditorRadialFloatingUI::GetInitialScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 383 · function

```
float AVREditorRadialFloatingUI::GetInitialScale() const
```

AST · строки 383–386

```
385 Возвращает InitialScale
```

<a id="sym-1145018"></a>

## AVREditorRadialFloatingUI::ShowUI

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 389 · function

```
void AVREditorRadialFloatingUI::ShowUI(const bool bShow,const bool bAllowFading,const float InitFadeDelay,const bool bPlaySound)
```

AST · строки 389–425

```
391 Если ( !bShouldBeVisible.IsSet() || bShow != bShouldBeVisible.GetValue() )
393   Записывает в bShouldBeVisible значение bShow
395   Если ( !bAllowFading )
397     Вызывает SetHidden(!bShow)
398     Объявляет — TInlineComponentArray<USceneComponent*> ComponentArray;
399     Вызывает GetComponents(ComponentArray)
400     Перебор — for (USceneComponent* Component : ComponentArray)
402       Вызывает Component->SetVisibility(bShow)
404     Записывает в FadeAlpha значение bShow ? 1.0f : 0.0f
408   Если (bShow)
410     Вызывает SetCollision(ECollisionEnabled::QueryOnly, ECollisionResponse::ECR_Block, ECollisionChannel::ECC_WorldStatic)
412   Иначе
414     Вызывает SetCollision(ECollisionEnabled::NoCollision, ECollisionResponse::ECR_Ignore, ECollisionChannel::ECC_Visibility)
417   Если (VRMode != nullptr && bPlaySound)
419     Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
420     Вызывает VRMode->PlaySound(bShow ? AssetContainer.RadialMenuOpenSound : AssetContainer.RadialMenuCloseSound, GetActorLocation())
423   Записывает в FadeDelay значение InitFadeDelay
```

<a id="sym-1145019"></a>

## AVREditorRadialFloatingUI::GetSize

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 428 · function

```
FVector2D AVREditorRadialFloatingUI::GetSize() const
```

AST · строки 428–432

```
430 Объявляет — const float Aspect = (float)Resolution.X / (float)Resolution.Y;
431 Возвращает FVector2D( Scale, Scale / Aspect )
```

<a id="sym-1145020"></a>

## AVREditorRadialFloatingUI::GetScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 434 · function

```
float AVREditorRadialFloatingUI::GetScale() const
```

AST · строки 434–437

```
436 Возвращает Scale
```

<a id="sym-1145021"></a>

## AVREditorRadialFloatingUI::SetScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 439 · function

```
void AVREditorRadialFloatingUI::SetScale(const float NewSize)
```

AST · строки 439–445

```
441 Записывает в Scale значение NewSize
442 Объявляет — const float WorldScaleFactor = Owner->GetOwner().GetWorldScaleFactor();
443 Объявляет — const FVector NewScale( Scale * WorldScaleFactor );
444 Объявляет — const float Aspect = (float)Resolution.X / (float)Resolution.Y;
```

<a id="sym-1145022"></a>

## AVREditorRadialFloatingUI::HighlightSlot

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 448 · function

```
const void AVREditorRadialFloatingUI::HighlightSlot(const FVector2D & TrackpadPosition)
```

AST · строки 448–545

```
450 Если (TrackpadPosition.GetAbsMax() < VREd::MinJoystickOffsetBeforeRadialMenu->GetFloat())
452   Если (CurrentlyHoveredButton.Get() != nullptr)
454     Объявляет — const FPointerEvent& SimulatedPointer = FPointerEvent();
455     Вызывает CurrentlyHoveredButton->OnMouseLeave(SimulatedPointer)
456     Если (CurrentlyHoveredWidget != nullptr)
458       Вызывает Owner->OnHoverEndEffect(CurrentlyHoveredWidget)
460     Записывает в CurrentlyHoveredButton значение nullptr
462   Вызывает ArrowMeshComponent->SetVisibility(false)
463   Завершает вызов без значения
466 Объявляет — const float AnglePerItem = 360.0f / NumberOfEntries;
467 Объявляет — float Angle = (float) FRotator::NormalizeAxis(FMath::RadiansToDegrees(FMath::Atan2(TrackpadPosition.X, TrackpadPosition.Y)));
470 Объявляет — float ArrowAngle = Angle - 90.0f;
471 Если (ArrowAngle < 0)
473   Записывает в ArrowAngle значение ArrowAngle + 360.0f
475 Если (ArrowAngle > 360.0f)
477   Записывает в ArrowAngle значение ArrowAngle - 360.0f
480 Обновляет Angle операцией += с AnglePerItem / 2.0f
482 Если (Angle < 0)
484   Записывает в Angle значение Angle + 360.0f
486 Если (Angle > 360.0f)
488   Записывает в Angle значение Angle - 360.0f
490 Вызывает ArrowMeshComponent->SetRelativeRotation(FRotator(0.0f, ArrowAngle, 0.0f).Quaternion())
491 Объявляет — float NewArrowScaleFactor = (float) TrackpadPosition.Size();
492 Если (TrackpadPosition.GetAbsMax() > VREd::MinJoystickOffsetBeforeRadialMenu->GetFloat())
494   Вызывает ArrowMeshComponent->SetVisibility(true)
495   Если (NewArrowScaleFactor > 0.8f)
497     Записывает в NewArrowScaleFactor значение 1.0f
499   Объявляет — const FVector NewArrowScale = FVector(NewArrowScaleFactor, NewArrowScaleFactor, 2.0f * NewArrowScaleFactor);
500   Вызывает ArrowMeshComponent->SetRelativeScale3D(NewArrowScale)
502 Иначе
504   Вызывает ArrowMeshComponent->SetVisibility(false)
507 Объявляет — const FPointerEvent& SimulatedPointer = FPointerEvent();
508 Объявляет — const FGeometry& ChildGeometry = FGeometry();
509 Объявляет — TSharedRef<SWidget> TestWidget = SNullWidget::NullWidget;
510 Объявляет — const int32 Index = (int32) (Angle / AnglePerItem);
512 Если (WidgetComponents.IsValidIndex(Index) && WidgetComponents[Index]->GetSlateWidget())
514   Объявляет — TSharedRef<SWidget> CurrentChild = WidgetComponents[Index]->GetSlateWidget().ToSharedRef();
515   Записывает в TestWidget значение UVREditorUISystem::FindWidgetOfType(CurrentChild, ButtonTypeOverride)
517 Если (TestWidget != SNullWidget::NullWidget)
519   Записывает в CurrentlyHoveredButton значение StaticCastSharedRef<SButton>(TestWidget)
520   Записывает в CurrentlyHoveredWidget значение WidgetComponents[Index]
523   Если (!(CurrentlyHoveredButton->IsHovered()))
525     Вызывает CurrentlyHoveredButton->OnMouseEnter(ChildGeometry, SimulatedPointer)
526     Вызывает Owner->OnHoverBeginEffect(CurrentlyHoveredWidget)
530 Цикл — for (int32 ButtonCount = 0; ButtonCount < (NumberOfEntries); ButtonCount++)
532   Если (ButtonCount != Index && WidgetComponents.IsValidIndex(ButtonCount) && WidgetComponents[ButtonCount]->GetSlateWidget())
534     Объявляет — TSharedRef<SWidget> ChildWidget = WidgetComponents[ButtonCount]->GetSlateWidget().ToSharedRef();
535     Записывает в TestWidget значение UVREditorUISystem::FindWidgetOfType(ChildWidget, ButtonTypeOverride)
536     Объявляет — TSharedRef<SButton> TestButton = StaticCastSharedRef<SButton>(TestWidget);
537     Если (TestButton->IsHovered())
539       Вызывает TestButton->OnMouseLeave(SimulatedPointer)
540       Вызывает Owner->OnHoverEndEffect(WidgetComponents[ButtonCount])
```

<a id="sym-1145023"></a>

## AVREditorRadialFloatingUI::SimulateLeftClick

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 547 · function

```
void AVREditorRadialFloatingUI::SimulateLeftClick()
```

AST · строки 547–569

```
550 Если (CurrentlyHoveredButton.Get() != nullptr)
552   Если (ButtonTypeOverride == FName(TEXT("SMenuEntryButton")))
554     Вызывает FSlateApplication::Get().SetKeyboardFocus(CurrentlyHoveredButton, EFocusCause::SetDirectly)
555     Вызывает FVREditorActionCallbacks::SimulateKeyDown(EKeys::Enter, false)
556     Вызывает FVREditorActionCallbacks::SimulateKeyUp(EKeys::Enter)
558   Если (ButtonTypeOverride == FName(TEXT("SButton")))
560     Объявляет — const FPointerEvent& SimulatedPointer = FPointerEvent(uint32(0), uint32(0), FVector2D::ZeroVector, FVector2D::ZeroVector, TSet<FKey>(), EKeys::LeftMouseButton, 0.0f, FModifierKeysState());
561     Объявляет — const FGeometry& ChildGeometry = FGeometry();
562     Вызывает CurrentlyHoveredButton->OnMouseButtonDown(ChildGeometry, SimulatedPointer)
563     Вызывает CurrentlyHoveredButton->OnMouseButtonUp(ChildGeometry, SimulatedPointer)
565   Объявляет — UMaterialInstanceDynamic* DiskMaterial = Cast<UMaterialInstanceDynamic>(WindowMeshComponent->GetMaterial(0));
566   Записывает в GlowAmount значение 2.0f*DefaultGlowAmount
567   Вызывает DiskMaterial->SetScalarParameterValue("GlowAmount", GlowAmount)
```

<a id="sym-1145024"></a>

## AVREditorRadialFloatingUI::GetCurrentlyHoveredButton

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 571 · function

```
const TSharedPtr<SButton> & AVREditorRadialFloatingUI::GetCurrentlyHoveredButton()
```

Границы Ctags · строки 571–574

```
573 Возвращает CurrentlyHoveredButton
```

<a id="sym-1145025"></a>

## AVREditorRadialFloatingUI::UpdateCentralWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.cpp, строка 576 · function

```
void AVREditorRadialFloatingUI::UpdateCentralWidgetComponent(const TSharedPtr<SWidget> & NewCentralSlateWidget)
```

AST · строки 576–587

```
579 Если (NewCentralSlateWidget.IsValid())
581   Записывает в CentralSlateWidget значение NewCentralSlateWidget
582   Если (CentralWidgetComponent != nullptr)
584     Вызывает CentralWidgetComponent->SetSlateWidget(NewCentralSlateWidget.ToSharedRef())
```

<a id="sym-1145026"></a>

## AVREditorRadialFloatingUI::AVREditorRadialFloatingUI

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 30 · prototype

```
AVREditorRadialFloatingUI::AVREditorRadialFloatingUI()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145007)

Комментарий исходника

```
Default constructor which sets up safe defaults
```

<a id="sym-1145027"></a>

## AVREditorRadialFloatingUI::PostActorCreated

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 31 · prototype

```
void AVREditorRadialFloatingUI::PostActorCreated()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145008)

<a id="sym-1145028"></a>

## AVREditorRadialFloatingUI::SetSlateWidget

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 34 · prototype

```
void AVREditorRadialFloatingUI::SetSlateWidget(class UVREditorUISystem & InitOwner,const TSharedRef<SWidget> & InitSlateWidget,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145011)

Комментарий исходника

```
Creates a FVREditorFloatingUI using a Slate widget, and sets up safe defaults
```

<a id="sym-1145029"></a>

## AVREditorRadialFloatingUI::IsUIVisible

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 37 · function

```
bool AVREditorRadialFloatingUI::IsUIVisible() const
```

Возвращает результат bShouldBeVisible.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает bShouldBeVisible.GetValue()
```

<a id="sym-1145030"></a>

## AVREditorRadialFloatingUI::ShowUI

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 43 · prototype

```
void AVREditorRadialFloatingUI::ShowUI(const bool bShow,const bool bAllowFading=true,const float InitFadeDelay=0.0f,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145018)

Комментарий исходника

```
Shows or hides the UI (also enables collision, and performs a transition effect)
```

<a id="sym-1145031"></a>

## AVREditorRadialFloatingUI::GetWidgetComponents

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 46 · function

```
const TArray<class UVREditorWidgetComponent * > & AVREditorRadialFloatingUI::GetWidgetComponents() const
```

Границы Ctags · строки 46–49

```
48 Возвращает WidgetComponents
```

<a id="sym-1145032"></a>

## AVREditorRadialFloatingUI::GetMeshComponent

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 52 · function

```
class:UStaticMeshComponent * AVREditorRadialFloatingUI::GetMeshComponent()
```

AST · строки 52–55

```
54 Возвращает WindowMeshComponent
```

<a id="sym-1145033"></a>

## AVREditorRadialFloatingUI::GetSize

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 58 · prototype

```
FVector2D AVREditorRadialFloatingUI::GetSize() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145019)

Комментарий исходника

```
Returns the actual size of the UI in either axis, after scaling has been applied.  Does not take into animation or world scaling
```

<a id="sym-1145034"></a>

## AVREditorRadialFloatingUI::GetScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 61 · prototype

```
float AVREditorRadialFloatingUI::GetScale() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145020)

Комментарий исходника

```
Gets the scale
```

<a id="sym-1145035"></a>

## AVREditorRadialFloatingUI::SetScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 64 · prototype

```
void AVREditorRadialFloatingUI::SetScale(const float NewSize)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145021)

Комментарий исходника

```
Sets a new size for the UI
```

<a id="sym-1145036"></a>

## AVREditorRadialFloatingUI::SetTransform

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 67 · prototype

```
void AVREditorRadialFloatingUI::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145013)

Комментарий исходника

```
Sets the UI transform
```

<a id="sym-1145037"></a>

## AVREditorRadialFloatingUI::Destroyed

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 70 · prototype

```
void AVREditorRadialFloatingUI::Destroyed()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145012)

Комментарий исходника

```
AActor overrides
```

<a id="sym-1145038"></a>

## AVREditorRadialFloatingUI::IsEditorOnly

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 71 · function

```
bool AVREditorRadialFloatingUI::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-1145039"></a>

## AVREditorRadialFloatingUI::GetOwner

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 78 · function

```
UVREditorUISystem & AVREditorRadialFloatingUI::GetOwner()
```

Границы Ctags · строки 78–82

```
80 Вызывает check( Owner != nullptr )
81 Возвращает *Owner
```

<a id="sym-1145040"></a>

## AVREditorRadialFloatingUI::GetOwner

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 85 · function

```
const UVREditorUISystem & AVREditorRadialFloatingUI::GetOwner() const
```

Границы Ctags · строки 85–89

```
87 Вызывает check( Owner != nullptr )
88 Возвращает *Owner
```

<a id="sym-1145041"></a>

## AVREditorRadialFloatingUI::GetInitialScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 92 · prototype

```
float AVREditorRadialFloatingUI::GetInitialScale() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145017)

Комментарий исходника

```
Gets the initial size of this UI
```

<a id="sym-1145042"></a>

## AVREditorRadialFloatingUI::SetupWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 95 · prototype

```
void AVREditorRadialFloatingUI::SetupWidgetComponent(TSharedPtr<SWidget> SlateWidget)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145009)

Комментарий исходника

```
Called to finish setting everything up, after a widget has been assigned
```

<a id="sym-1145043"></a>

## AVREditorRadialFloatingUI::Reset

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 98 · prototype

```
void AVREditorRadialFloatingUI::Reset()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145010)

Комментарий исходника

```
Reset for the next radial menu to be created
```

<a id="sym-1145044"></a>

## AVREditorRadialFloatingUI::SetNumberOfEntries

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 101 · function

```
void AVREditorRadialFloatingUI::SetNumberOfEntries(const float InNumberOfEntries)
```

Выполняет присваивание NumberOfEntries из InNumberOfEntries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в NumberOfEntries значение InNumberOfEntries
```

<a id="sym-1145045"></a>

## AVREditorRadialFloatingUI::SetButtonTypeOverride

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 107 · function

```
void AVREditorRadialFloatingUI::SetButtonTypeOverride(const FName InButtonTypeOverride)
```

Выполняет присваивание ButtonTypeOverride из InButtonTypeOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в ButtonTypeOverride значение InButtonTypeOverride
```

<a id="sym-1145046"></a>

## AVREditorRadialFloatingUI::SetCurrentMenuWidget

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 113 · function

```
void AVREditorRadialFloatingUI::SetCurrentMenuWidget(const TSharedPtr<class SMultiBoxWidget> InWidget)
```

Выполняет присваивание MenuMultiBoxWidget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в MenuMultiBoxWidget значение InWidget
```

<a id="sym-1145047"></a>

## AVREditorRadialFloatingUI::GetCurrentMenuWidget

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 119 · function

```
const TSharedPtr<class SMultiBoxWidget> AVREditorRadialFloatingUI::GetCurrentMenuWidget()
```

AST · строки 119–122

```
121 Возвращает MenuMultiBoxWidget
```

<a id="sym-1145048"></a>

## AVREditorRadialFloatingUI::HighlightSlot

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 129 · prototype

```
const void AVREditorRadialFloatingUI::HighlightSlot(const FVector2D & TrackpadPosition)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145022)

Комментарий исходника

```
Highlight the widget in a slot based on a given trackpad position

@param	TrackpadPosition	The current trackpad or thumbstick position
```

<a id="sym-1145049"></a>

## AVREditorRadialFloatingUI::SimulateLeftClick

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 132 · prototype

```
void AVREditorRadialFloatingUI::SimulateLeftClick()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145023)

Комментарий исходника

```
Simulate a left-mouse click (down and up) on the currently hovered button
```

<a id="sym-1145050"></a>

## AVREditorRadialFloatingUI::GetCurrentlyHoveredButton

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 135 · prototype

```
const TSharedPtr<SButton> & AVREditorRadialFloatingUI::GetCurrentlyHoveredButton()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145024)

Комментарий исходника

```
Gets the currently hovered button
```

<a id="sym-1145051"></a>

## AVREditorRadialFloatingUI::UpdateCentralWidgetComponent

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 137 · prototype

```
void AVREditorRadialFloatingUI::UpdateCentralWidgetComponent(const TSharedPtr<SWidget> & NewCentralSlateWidget)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145025)

<a id="sym-1145052"></a>

## AVREditorRadialFloatingUI::CalculateAnimatedScale

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 142 · prototype

```
FVector AVREditorRadialFloatingUI::CalculateAnimatedScale() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145015)

Комментарий исходника

```
Returns a scale to use for this widget that takes into account animation
```

<a id="sym-1145053"></a>

## AVREditorRadialFloatingUI::SetCollision

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 145 · prototype

```
void AVREditorRadialFloatingUI::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145016)

Комментарий исходника

```
Set collision on components
```

<a id="sym-1145054"></a>

## AVREditorRadialFloatingUI::UpdateFadingState

Source/Editor/VREditor/Private/UI/VREditorRadialFloatingUI.h, строка 150 · prototype

```
void AVREditorRadialFloatingUI::UpdateFadingState(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145014)

Комментарий исходника

```
Called after spawning, and every Tick, to update opacity of the widget
```

<a id="sym-1145055"></a>

## UVREditorUISystem::UVREditorUISystem

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 144 · function

```
UVREditorUISystem::UVREditorUISystem()
```

AST · строки 144–163

```
144 Инициализирует — : Super(), VRMode( nullptr ), FloatingUIs(), PreviewWindowInfo(), InfoDisplayPanel( nullptr ), QuickRadialMenu( nullptr ), RadialMenuHideDelayTime( 0.0f ), InteractorDraggingUI( nullptr ), DraggingUIOffsetTransform( FTransform::Identity ), DraggingUI( nullptr ), ColorPickerUI( nullptr ), bRefocusViewport(false), LastDraggingHoverLocation( FVector::ZeroVector ), bSequencerOpenedFromRadialMenu(false), bDragPanelFromOpen(false), DragPanelFromOpenTime(0.0f), bPanelCanScale(true)
162 Пустое тело функции.
```

<a id="sym-1145056"></a>

## UVREditorUISystem::Init

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 165 · function

```
void UVREditorUISystem::Init(UVREditorMode * InVRMode)
```

AST · строки 165–197

```
167 Вызывает check (InVRMode != nullptr)
168 Записывает в VRMode значение InVRMode
171 Вызывает GetOwner().GetWorldInteraction().OnPreviewInputAction().AddUObject( this, &UVREditorUISystem::OnPreviewInputAction )
172 Вызывает GetOwner().GetWorldInteraction().OnViewportInteractionInputAction().AddUObject( this, &UVREditorUISystem::OnVRAction )
173 Вызывает GetOwner().GetWorldInteraction().OnViewportInteractionHoverUpdate().AddUObject( this, &UVREditorUISystem::OnVRHoverUpdate )
174 Вызывает GetOwner().OnToggleDebugMode().AddUObject(this, &UVREditorUISystem::ToggledDebugMode)
176 Вызывает FSlateApplication::Get().OnDragDropCheckOverride.BindUObject(this, &UVREditorUISystem::CheckForVRDragDrop)
178 Вызывает UpdateInteractors()
181 Записывает в bRadialMenuIsNumpad значение false
182 Записывает в RadialMenuHandler значение NewObject<UVRRadialMenuHandler>()
183 Вызывает RadialMenuHandler->Init(this)
185 Вызывает CreateUIs()
188 Вызывает FGlobalTabmanager::Get()->OnOverrideDockableAreaRestore_Handler.BindUObject(this, &UVREditorUISystem::DockableAreaRestored)
190 Записывает в FVREditorActionCallbacks::GizmoCoordinateSystemText значение FVREditorActionCallbacks::GetGizmoCoordinateSystemText()
191 Записывает в FVREditorActionCallbacks::GizmoModeText значение FVREditorActionCallbacks::GetGizmoModeText()
192 Вызывает FVREditorActionCallbacks::UpdateSelectingCandidateActorsText(VRMode)
193 Записывает в FVREditorActionCallbacks::SelectingCandidateActorsText значение FVREditorActionCallbacks::GetSelectingCandidateActorsText()
195 Записывает в AssetEditorCloseDelegate значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddUObject(this, &UVREditorUISystem::OnCloseAssetEditor)
```

<a id="sym-1145057"></a>

## UVREditorUISystem::UpdateInteractors

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 199 · function

```
void UVREditorUISystem::UpdateInteractors()
```

AST · строки 199–214

```
202 Если (GetDefault<UVRModeSettings>()->InteractorHand == EInteractorHand::Left)
204   Записывает в LaserInteractor значение Cast<UVREditorInteractor>( GetOwner().GetHandInteractor( EControllerHand::Left ) )
205   Записывает в UIInteractor значение Cast<UVREditorInteractor>( GetOwner().GetHandInteractor( EControllerHand::Right ) )
207 Иначе
209   Записывает в UIInteractor значение Cast<UVREditorInteractor>( GetOwner().GetHandInteractor( EControllerHand::Left ) )
210   Записывает в LaserInteractor значение Cast<UVREditorInteractor>( GetOwner().GetHandInteractor( EControllerHand::Right ) )
212 Вызывает UIInteractor->SetControllerType( EControllerType::UI )
213 Вызывает LaserInteractor->SetControllerType(EControllerType::Laser)
```

<a id="sym-1145058"></a>

## UVREditorUISystem::Shutdown

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 217 · function

```
void UVREditorUISystem::Shutdown()
```

AST · строки 217–281

```
219 Вызывает FSlateApplication::Get().OnDragDropCheckOverride.Unbind()
221 Если (VRMode != nullptr)
223   Объявляет — UViewportWorldInteraction& WorldInteraction = VRMode->GetWorldInteraction();
224   Вызывает WorldInteraction.OnPreviewInputAction().RemoveAll(this)
225   Вызывает WorldInteraction.OnViewportInteractionInputAction().RemoveAll(this)
226   Вызывает WorldInteraction.OnViewportInteractionHoverUpdate().RemoveAll(this)
227   Вызывает VRMode->OnToggleDebugMode().RemoveAll(this)
230 Вызывает GLevelEditorModeTools().OnEditorModeIDChanged().RemoveAll(this)
233 Вызывает SColorPicker::OnColorPickerNonModalCreateOverride.Unbind()
234 Вызывает SColorPicker::OnColorPickerDestroyOverride.Unbind()
235 Вызывает FGlobalTabmanager::Get()->OnOverrideDockableAreaRestore_Handler.Unbind()
238 Если (GetOwner().GetCurrentSequencer() != nullptr)
240   Объявляет — AVREditorFloatingUI* SequencerPanel = GetPanel(SequencerPanelID);
241   Если (SequencerPanel != nullptr)
243     Вызывает SequencerPanel->SetSlateWidget(*this, SequencerPanelID, SNullWidget::NullWidget, FIntPoint((int32)VREd::SequencerUIResolutionX->GetFloat(), (int32)VREd::SequencerUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
245   Вызывает FVREditorActionCallbacks::CloseSequencer(GetOwner().GetCurrentSequencer()->GetRootMovieSceneSequence())
248 Если (InfoDisplayPanel != nullptr)
250   Вызывает InfoDisplayPanel->SetSlateWidget(SNullWidget::NullWidget)
253 Перебор — for (auto& CurrentUI : FloatingUIs)
255   Объявляет — AVREditorFloatingUI* UIPanel = CurrentUI.Value;
256   Если (UIPanel != nullptr)
258     Вызывает VRMode->DestroyTransientActor(UIPanel)
262 Вызывает FloatingUIs.Reset()
263 Вызывает PreviewWindowInfo.Reset()
264 Вызывает VRMode->DestroyTransientActor(QuickRadialMenu)
265 Записывает в QuickRadialMenu значение nullptr
266 Записывает в InfoDisplayPanel значение nullptr
267 Вызывает CurrentWidgetOnInfoDisplay.Reset()
269 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
270 Вызывает LevelEditorModule.GetLevelEditorTabManager().ToSharedRef()->SetCanDoDragOperation(true)
272 Вызывает ProxyTabManager.Reset()
275 Вызывает FGlobalTabmanager::Get()->SetProxyTabManager(TSharedPtr<FProxyTabmanager>())
276 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorOpened().RemoveAll(this)
277 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().RemoveAll(this)
278 Записывает в VRMode значение nullptr
279 Записывает в DraggingUI значение nullptr
280 Записывает в ColorPickerUI значение nullptr
```

<a id="sym-1145059"></a>

## UVREditorUISystem::OnPreviewInputAction

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 284 · function

```
void UVREditorUISystem::OnPreviewInputAction(FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

AST · строки 284–581

```
287 Объявляет — static const FName SteamVR(TEXT("SteamVR"));
288 Объявляет — static const FName OculusHMD(TEXT("OculusHMD"));
290 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>(Interactor);
293 Если (VREditorInteractor && UIInteractor != nullptr && DraggingUI != nullptr && InteractorDraggingUI != nullptr && UIInteractor == InteractorDraggingUI && VREditorInteractor == UIInteractor && Action.Event == EInputEvent::IE_Released && ((VRMode->GetHMDDeviceType() != SteamVR && Action.ActionType == ViewportWorldActionTypes::SelectAndMove) || (VRMode->GetHMDDeviceType() == SteamVR && Action.ActionType == VRActionTypes::ConfirmRadialSelection)))
297   Записывает в bDragPanelFromOpen значение false
298   Объявляет — UViewportDragOperationComponent* DragOperationComponent = DraggingUI->GetDragOperationComponent();
299   Если (DragOperationComponent)
301     Вызывает DragOperationComponent->ClearDragOperation()
303   Объявляет — const bool bPlaySound = false;
304   Вызывает StopDraggingDockUI(InteractorDraggingUI, bPlaySound)
308 Если (VREditorInteractor && VREditorInteractor == UIInteractor && (VREditorInteractor->GetDraggingMode() != EViewportInteractionDraggingMode::World || (VREditorInteractor->GetOtherInteractor() != nullptr && VREditorInteractor->GetOtherInteractor()->GetDraggingMode() != EViewportInteractionDraggingMode::World && VREditorInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::AssistingDrag )))
312   Если (Action.Event == EInputEvent::IE_Pressed && VRMode->GetHMDDeviceType() == OculusHMD && Action.ActionType == VRActionTypes::ConfirmRadialSelection && GIsDemoMode)
317     Вызывает ResetAll()
318     Записывает в bWasHandled значение true
321   Если (!bWasHandled)
323     Если (IsShowingRadialMenu(VREditorInteractor))
326       Если (bRadialMenuIsNumpad && Action.Event == IE_Pressed)
329         Если (Action.ActionType == VRActionTypes::Modifier)
331           Объявляет — const bool bRepeat = false;
332           Вызывает FVREditorActionCallbacks::SimulateBackspace()
333           Записывает в bWasHandled значение true
336         Если (Action.ActionType == ViewportWorldActionTypes::WorldMovement)
338           Объявляет — const bool bRepeat = false;
339           Вызывает FVREditorActionCallbacks::SimulateKeyDown(EKeys::Enter, bRepeat)
340           Вызывает FVREditorActionCallbacks::SimulateKeyUp(EKeys::Enter)
342           Вызывает SwapRadialMenu()
343           Если (!bRadialMenuVisibleAtSwap)
345             Вызывает HideRadialMenu()
347           Записывает в bWasHandled значение true
350       Если (Action.ActionType == VRActionTypes::Modifier && Action.Event == IE_Pressed && !bRadialMenuIsNumpad && !bWasHandled)
355         Если (RadialMenuHandler && RadialMenuHandler->GetCurrentMenuGenerator().GetHandle() != RadialMenuHandler->GetHomeMenuGenerator().GetHandle())
357           Вызывает RadialMenuHandler->BackOutMenu()
360       Если (!bWasHandled)
362         Если ((VRMode->GetHMDDeviceType() == OculusHMD && Action.ActionType == ViewportWorldActionTypes::SelectAndMove) || (VRMode->GetHMDDeviceType() == SteamVR && Action.ActionType == VRActionTypes::ConfirmRadialSelection))
366           Если (QuickRadialMenu->GetCurrentlyHoveredButton().IsValid())
368             Если ((Action.Event == IE_Pressed))
370               Вызывает QuickRadialMenu->SimulateLeftClick()
371               Записывает в bOutIsInputCaptured значение true
373             Если (Action.Event == IE_Released)
375               Записывает в bOutIsInputCaptured значение false
377             Записывает в bWasHandled значение true
382     Иначе
382       Если (Action.ActionType == VRActionTypes::TrackpadUp && Action.Event == EInputEvent::IE_Pressed && VREditorInteractor->GetDraggingMode() != EViewportInteractionDraggingMode::AssistingDrag && VREditorInteractor->GetDraggingMode() != EViewportInteractionDraggingMode::TransformablesFreely)
387         Объявляет — const bool bForceRefresh = false;
388         Вызывает TryToSpawnRadialMenu(VREditorInteractor, bForceRefresh)
389         Записывает в bWasHandled значение true
395 Если (VREditorInteractor && VREditorInteractor->GetControllerType() == EControllerType::Laser && Action.ActionType == ViewportWorldActionTypes::SelectAndMove && VREditorInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::Nothing)
400   Объявляет — FVector LaserPointerStart, LaserPointerEnd;
402   Если (VREditorInteractor->GetLaserPointer(LaserPointerStart, LaserPointerEnd))
404     Объявляет — FHitResult HitResult = VREditorInteractor->GetHitResultFromLaserPointer();
405     Если (HitResult.HitObjectHandle.IsValid())
407       Объявляет — UWidgetComponent* WidgetComponent = Cast<UWidgetComponent>(HitResult.GetComponent());
409       Если (WidgetComponent == nullptr)
412         Объявляет — const bool bIsRightClicking = (Action.Event == IE_Pressed && VREditorInteractor->IsModifierPressed()) || (Action.Event == IE_Released && VREditorInteractor->IsRightClickingOnUI());
415         Объявляет — TSet<FKey> PressedButtons;
416         Объявляет — FPointerEvent PointerEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), FVector2D::ZeroVector, FVector2D::ZeroVector, PressedButtons, bIsRightClicking ? EKeys::RightMouseButton : EKeys::LeftMouseButton, 0.0f, // Wheel delta FModifierKeysState());
425         Объявляет — FWidgetPath EmptyWidgetPath;
426         Объявляет — FReply Reply = FSlateApplication::Get().RoutePointerDownEvent(EmptyWidgetPath, PointerEvent);
427         Если (bRadialMenuIsNumpad)
430           Вызывает SwapRadialMenu()
431           Если (!bRadialMenuVisibleAtSwap)
433             Вызывает HideRadialMenu()
437       Иначе
441         Записывает в bWasHandled значение true
443         Если (Action.Event != IE_Repeat)
446           Объявляет — const bool bIsRightClicking = (Action.Event == IE_Pressed && VREditorInteractor->IsModifierPressed()) || (Action.Event == IE_Released && VREditorInteractor->IsRightClickingOnUI());
450           Объявляет — FVector2D LastLocalHitLocation = WidgetComponent->GetLastLocalHitLocation();
452           Объявляет — FVector2D LocalHitLocation;
453           Вызывает WidgetComponent->GetLocalHitLocation(HitResult.ImpactPoint, LocalHitLocation)
456           Если (WidgetComponent != VREditorInteractor->GetLastHoveredWidgetComponent())
458             Записывает в LastLocalHitLocation значение LocalHitLocation
460             Если (UVREditorWidgetComponent* VRWidgetComponent = Cast<UVREditorWidgetComponent>(VREditorInteractor->GetLastHoveredWidgetComponent()))
462               Вызывает VRWidgetComponent->SetIsHovering(false)
463               Вызывает OnHoverEndEffect(VRWidgetComponent)
467           Объявляет — FWidgetPath WidgetPathUnderFinger = FWidgetPath(WidgetComponent->GetHitWidgetPath(HitResult.ImpactPoint, /*bIgnoreEnabledStatus*/ false));
468           Если (WidgetPathUnderFinger.IsValid())
470             Объявляет — TSet<FKey> PressedButtons;
471             Если (Action.Event == IE_Pressed)
473               Вызывает PressedButtons.Add(bIsRightClicking ? EKeys::RightMouseButton : EKeys::LeftMouseButton)
476             Объявляет — FPointerEvent PointerEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), LocalHitLocation, LastLocalHitLocation, PressedButtons, bIsRightClicking ? EKeys::RightMouseButton : EKeys::LeftMouseButton, 0.0f, // Wheel delta FModifierKeysState());
485             Вызывает VREditorInteractor->SetLastHoveredWidgetComponent(WidgetComponent)
487             Если (UVREditorWidgetComponent* VRWidgetComponent = Cast<UVREditorWidgetComponent>(VREditorInteractor->GetLastHoveredWidgetComponent()))
489               Вызывает VRWidgetComponent->SetIsHovering(true)
490               Вызывает OnHoverBeginEffect(VRWidgetComponent)
493             Объявляет — FReply Reply = FReply::Unhandled();
494             Если (Action.Event == IE_Pressed)
496               Объявляет — const double CurrentTime = FPlatformTime::Seconds();
497               Если (CurrentTime - VREditorInteractor->GetLastUIPressTime() <= GetDefault<UVRModeSettings>()->DoubleClickTime)
500                 Записывает в Reply значение FSlateApplication::Get().RoutePointerDoubleClickEvent(WidgetPathUnderFinger, PointerEvent)
502               Иначе
505                 Если (WidgetPathUnderFinger.Widgets.Last().Widget->GetTypeAsString() == TEXT("SEditableText") && (bRadialMenuIsNumpad == false))
507                   Если (!QuickRadialMenu->IsHidden())
509                     Записывает в bRadialMenuVisibleAtSwap значение true
511                   Иначе
513                     Записывает в bRadialMenuVisibleAtSwap значение false
515                     Объявляет — const bool bForceRefresh = false;
516                     Вызывает TryToSpawnRadialMenu(UIInteractor, bForceRefresh)
518                   Вызывает SwapRadialMenu()
520                 Записывает в Reply значение FSlateApplication::Get().RoutePointerDownEvent(WidgetPathUnderFinger, PointerEvent)
524               Если (!IVREditorModule::Get().IsVREditorModeActive())
526                 Записывает в bWasHandled значение true
527                 Завершает вызов без значения
530               Вызывает VREditorInteractor->SetIsClickingOnUI(true)
531               Вызывает VREditorInteractor->SetIsRightClickingOnUI(bIsRightClicking)
532               Вызывает VREditorInteractor->SetLastUIPressTime(CurrentTime)
533               Записывает в bOutIsInputCaptured значение true
536               Вызывает VREditorInteractor->PlayHapticEffect(VREd::UIPressHapticFeedbackStrength->GetFloat())
538             Иначе
538               Если (Action.Event == IE_Released)
540                 Записывает в Reply значение FSlateApplication::Get().RoutePointerUpEvent(WidgetPathUnderFinger, PointerEvent)
547   Если (Action.Event == IE_Released)
549     Объявляет — bool bWasRightClicking = false;
550     Если (VREditorInteractor->IsClickingOnUI())
552       Если (VREditorInteractor->IsRightClickingOnUI())
554         Записывает в bWasRightClicking значение true
556       Вызывает VREditorInteractor->SetIsClickingOnUI(false)
557       Вызывает VREditorInteractor->SetIsRightClickingOnUI(false)
558       Записывает в bOutIsInputCaptured значение false
561     Если (!bWasHandled)
563       Объявляет — TSet<FKey> PressedButtons;
564       Объявляет — FPointerEvent PointerEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), FVector2D::ZeroVector, FVector2D::ZeroVector, PressedButtons, bWasRightClicking ? EKeys::RightMouseButton : EKeys::LeftMouseButton, 0.0f, // Wheel delta FModifierKeysState());
573       Объявляет — FWidgetPath EmptyWidgetPath;
575       Вызывает VREditorInteractor->SetIsClickingOnUI(false)
576       Вызывает VREditorInteractor->SetIsRightClickingOnUI(false)
577       Объявляет — FReply Reply = FSlateApplication::Get().RoutePointerUpEvent(EmptyWidgetPath, PointerEvent);
```

<a id="sym-1145060"></a>

## UVREditorUISystem::OnVRAction

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 584 · function

```
void UVREditorUISystem::OnVRAction(FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

AST · строки 584–588

```
586 Пустое тело функции.
```

<a id="sym-1145061"></a>

## UVREditorUISystem::OnVRHoverUpdate

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 590 · function

```
void UVREditorUISystem::OnVRHoverUpdate(UViewportInteractor * Interactor,FVector & HoverImpactPoint,bool & bWasHandled)
```

AST · строки 590–785

```
592 Объявляет — static const FName SteamVR(TEXT("SteamVR"));
593 Объявляет — UVREditorInteractor* VREditorInteractor = Cast<UVREditorInteractor>( Interactor );
594 Если ( VREditorInteractor != nullptr )
596   Если ( !bWasHandled && Interactor->GetDraggingMode() == EViewportInteractionDraggingMode::Nothing )
598     Объявляет — FVector LaserPointerStart, LaserPointerEnd;
599     Если ( Interactor->GetLaserPointer( LaserPointerStart, LaserPointerEnd ) )
601       Объявляет — FHitResult HitResult = Interactor->GetHitResultFromLaserPointer();
602       Если ( HitResult.HitObjectHandle.IsValid() )
605         Если ((HitResult.HitObjectHandle == QuickRadialMenu) && (QuickRadialMenu != nullptr))
607           Записывает в RadialMenuModifierSpawnTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
608           Объявляет — FVector2D ReturnToCenter = FVector2D::ZeroVector;
609           Вызывает QuickRadialMenu->HighlightSlot(ReturnToCenter)
613         Объявляет — UVREditorWidgetComponent* WidgetComponent = Cast<UVREditorWidgetComponent>( HitResult.GetComponent() );
614         Если ( WidgetComponent != nullptr )
616           Объявляет — FVector2D LastLocalHitLocation = WidgetComponent->GetLastLocalHitLocation();
618           Объявляет — FVector2D LocalHitLocation;
619           Вызывает WidgetComponent->GetLocalHitLocation( HitResult.ImpactPoint, LocalHitLocation )
622           Если ( WidgetComponent != VREditorInteractor->GetLastHoveredWidgetComponent() )
624             Записывает в LastLocalHitLocation значение LocalHitLocation
626             Если ( UVREditorWidgetComponent* VRWidgetComponent = Cast<UVREditorWidgetComponent>( VREditorInteractor->GetLastHoveredWidgetComponent() ) )
628               Вызывает VRWidgetComponent->SetIsHovering(false)
629               Вызывает OnHoverEndEffect(VRWidgetComponent)
634           Объявляет — FWidgetPath WidgetPathUnderFinger = FWidgetPath( WidgetComponent->GetHitWidgetPath( HitResult.ImpactPoint, /*bIgnoreEnabledStatus*/ false ) );
635           Если ( WidgetPathUnderFinger.IsValid() )
637             Записывает в HoverImpactPoint значение HitResult.ImpactPoint
638             Записывает в VREditorInteractor->GetInteractorData().LastHoverLocationOverUI значение HitResult.ImpactPoint
639             Вызывает VREditorInteractor->SetLastHoveredWidgetComponent( WidgetComponent )
640             Вызывает VREditorInteractor->SetIsHoveringOverUI( true )
642             Объявляет — TSet<FKey> PressedButtons;
643             Если ( VREditorInteractor->IsClickingOnUI() == true )
645               Вызывает PressedButtons.Add( EKeys::LeftMouseButton )
647             Иначе
647               Если ( VREditorInteractor->IsRightClickingOnUI() == true )
649                 Вызывает PressedButtons.Add( EKeys::RightMouseButton )
652             Объявляет — FPointerEvent PointerEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), LocalHitLocation, LastLocalHitLocation, LocalHitLocation - LastLocalHitLocation, PressedButtons, FModifierKeysState());
660             Вызывает FSlateApplication::Get().RoutePointerMoveEvent(WidgetPathUnderFinger, PointerEvent, false)
662             Записывает в bWasHandled значение true
664             Вызывает WidgetComponent->SetIsHovering(true)
665             Вызывает OnHoverBeginEffect(WidgetComponent)
668             Если ( VREditorInteractor->IsTrackpadPositionValid( 1 ) )
670               Объявляет — const bool bIsAbsolute = ( GetOwner().GetHMDDeviceType() == SteamVR );
672               Объявляет — float ScrollDelta = 0.0f;
674               Если (( VREditorInteractor->IsTouchingTrackpad() || !bIsAbsolute) && !bRadialMenuIsNumpad)
676                 Если ( bIsAbsolute )
678                   Объявляет — const float ScrollSpeed = VREd::UIAbsoluteScrollSpeed->GetFloat();
679                   Записывает в ScrollDelta значение (float) ( VREditorInteractor->GetTrackpadPosition().Y - VREditorInteractor->GetLastTrackpadPosition().Y ) * ScrollSpeed
681                 Иначе
683                   Объявляет — const float ScrollSpeed = VREd::UIRelativeScrollSpeed->GetFloat();
684                   Записывает в ScrollDelta значение (float) VREditorInteractor->GetTrackpadPosition().Y * ScrollSpeed
689               Если ( GetOwner().GetHMDDeviceType() == SteamVR )
691                 Обновляет ScrollDelta операцией *= с -1.0f
694               Если ( !FMath::IsNearlyZero( ScrollDelta ) )
696                 Объявляет — FPointerEvent MouseWheelEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), LocalHitLocation, LastLocalHitLocation, PressedButtons, EKeys::MouseWheelAxis, ScrollDelta, FModifierKeysState() );
705                 Вызывает FSlateApplication::Get().RouteMouseWheelOrGestureEvent(WidgetPathUnderFinger, MouseWheelEvent, nullptr)
707                 Вызывает VREditorInteractor->SetUIScrollVelocity( 0.0f )
710                 Если ( bIsAbsolute && FMath::Abs( ScrollDelta ) >= VREd::MinUIScrollDeltaForInertia->GetFloat() )
713                   Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FPlatformTime::Seconds() );
714                   Если ( CurrentTime - VREditorInteractor->GetLastTrackpadPositionUpdateTime() < FTimespan::FromSeconds( 1.0f / 30.0f ) )
717                     Вызывает VREditorInteractor->SetUIScrollVelocity( ScrollDelta )
722             Иначе
724               Если ( !FMath::IsNearlyZero( VREditorInteractor->GetUIScrollVelocity() ) )
727                 Объявляет — const float ScrollDelta = VREditorInteractor->GetUIScrollVelocity();
729                 Объявляет — FPointerEvent MouseWheelEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), LocalHitLocation, LastLocalHitLocation, PressedButtons, EKeys::MouseWheelAxis, ScrollDelta, FModifierKeysState() );
738                 Вызывает FSlateApplication::Get().RouteMouseWheelOrGestureEvent( WidgetPathUnderFinger, MouseWheelEvent, nullptr )
742                 Объявляет — FVector ScrollVelocityVector( VREditorInteractor->GetUIScrollVelocity(), 0.0f, 0.0f );
743                 Объявляет — const bool bVelocitySensitive = false;
744                 Вызывает GetOwner().GetWorldInteraction().ApplyVelocityDamping( ScrollVelocityVector, bVelocitySensitive )
745                 Вызывает VREditorInteractor->SetUIScrollVelocity( (float)ScrollVelocityVector.X )
747               Иначе
749                 Вызывает VREditorInteractor->SetUIScrollVelocity( 0.0f )
759   Если ( !bWasHandled && VREditorInteractor->GetLastHoveredWidgetComponent() != nullptr )
761     Если ( UVREditorWidgetComponent* VRWidgetComponent = Cast<UVREditorWidgetComponent>( VREditorInteractor->GetLastHoveredWidgetComponent() ) )
763       Вызывает VRWidgetComponent->SetIsHovering( false )
764       Вызывает OnHoverEndEffect(VRWidgetComponent)
767     Объявляет — const FVector2D LastLocalHitLocation = VREditorInteractor->GetLastHoveredWidgetComponent()->GetLastLocalHitLocation();
768     Вызывает VREditorInteractor->SetLastHoveredWidgetComponent( nullptr )
770     Объявляет — TSet<FKey> PressedButtons;
771     Объявляет — FPointerEvent PointerEvent( 1 + (uint8)VREditorInteractor->GetControllerSide(), LastLocalHitLocation, LastLocalHitLocation, FVector2D::ZeroVector, PressedButtons, FModifierKeysState() );
780     Вызывает FSlateApplication::Get().RoutePointerMoveEvent( FWidgetPath(), PointerEvent, false )
```

<a id="sym-1145062"></a>

## UVREditorUISystem::Tick

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 787 · function

```
void UVREditorUISystem::Tick(FEditorViewportClient * ViewportClient,const float DeltaTime)
```

AST · строки 787–869

```
789 Если ( bRefocusViewport )
791   Записывает в bRefocusViewport значение false
792   Вызывает FSlateApplication::Get().SetUserFocus(0, ViewportClient->GetEditorViewportWidget())
795 Объявляет — const FTimespan CompareTime = FMath::Max(UIInteractor->GetLastActiveTrackpadUpdateTime(), RadialMenuModifierSpawnTime);
796 Если (!bRadialMenuIsNumpad && FTimespan::FromSeconds(FPlatformTime::Seconds()) - CompareTime > FTimespan::FromSeconds(1.5f))
799   Если (IsShowingRadialMenu( UIInteractor ))
801     Вызывает HideRadialMenu()
806 Если (bDragPanelFromOpen)
808   Обновляет DragPanelFromOpenTime операцией += с DeltaTime
809   Если (DragPanelFromOpenTime >= 1.0 && UIInteractor != nullptr && DraggingUI != nullptr && InteractorDraggingUI != nullptr && UIInteractor == InteractorDraggingUI)
811     Вызывает HideRadialMenu(false)
818 Перебор — for (FVRButton& VRButton : VRButtons)
820   Выбор ветви — switch (VRButton.AnimationDirection)
822     Ветка EVREditorAnimationState::Forward
824       Если (VRButton.CurrentScale < VRButton.MaxScale)
826         Обновляет VRButton.CurrentScale операцией += с DeltaTime*VRButton.ScaleRate
828       Иначе
830         Записывает в VRButton.CurrentScale значение VRButton.MaxScale
831         Записывает в VRButton.AnimationDirection значение EVREditorAnimationState::None
833       Выходит из ближайшего цикла или switch — break;
835     Ветка EVREditorAnimationState::Backward
837       Если (VRButton.CurrentScale > VRButton.MinScale)
839         Обновляет VRButton.CurrentScale операцией -= с DeltaTime*VRButton.ScaleRate
841       Иначе
843         Записывает в VRButton.CurrentScale значение VRButton.MinScale
844         Записывает в VRButton.AnimationDirection значение EVREditorAnimationState::None
846       Выходит из ближайшего цикла или switch — break;
848     Ветка EVREditorAnimationState::None
850       Выходит из ближайшего цикла или switch — break;
853   Если (VRButton.ButtonWidget != nullptr)
855     Вызывает VRButton.ButtonWidget->SetRelativeScale3D(VRButton.CurrentScale*VRButton.OriginalRelativeScale*(GetOwner().GetWorldScaleFactor()))
860 Перебор — for(auto CurrentUI : FloatingUIs)
862   Объявляет — AVREditorFloatingUI* UIPanel = CurrentUI.Value;
863   Если (UIPanel != nullptr)
865     Вызывает UIPanel->TickManually( DeltaTime )
868 Вызывает QuickRadialMenu->TickManually(DeltaTime)
```

<a id="sym-1145063"></a>

## UVREditorUISystem::Render

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 871 · function

```
void UVREditorUISystem::Render(const FSceneView * SceneView,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 871–874

```
872 Пустое тело функции.
```

<a id="sym-1145064"></a>

## UVREditorUISystem::CreateUIs

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 876 · function

```
void UVREditorUISystem::CreateUIs()
```

AST · строки 876–937

```
878 Объявляет — static const FName SteamVR(TEXT("SteamVR"));
879 Объявляет — static const FName OculusHMD(TEXT("OculusHMD"));
881 Объявляет — const FIntPoint DefaultResolution( VREd::DefaultEditorUIResolutionX->GetInt(), VREd::DefaultEditorUIResolutionY->GetInt() );
882 Объявляет — const bool bShowUI = UVREditorMode::IsDebugModeEnabled();
885 Объявляет — const bool bWithSceneComponent = false;
889 Записывает в InfoDisplayPanel значение GetOwner().SpawnTransientSceneActor<AVREditorFloatingUI>(TEXT("QuickMenu"), bWithSceneComponent)
890 Объявляет — const FIntPoint Resolution(512, 64);
891 Вызывает InfoDisplayPanel->SetSlateWidget(*this, InfoDisplayPanelID, SNullWidget::NullWidget, Resolution, 20.0f, AVREditorBaseActor::EDockedTo::Nothing)
892 Вызывает InfoDisplayPanel->ShowUI(bShowUI)
893 Объявляет — FVector RelativeOffset = VRMode->GetHMDDeviceType() == SteamVR ? FVector(5.0f, 0.0f, 0.0f) : FVector(5.0f, 0.0f, 10.0f);
894 Вызывает InfoDisplayPanel->SetRelativeOffset(RelativeOffset)
895 Вызывает InfoDisplayPanel->SetWindowMesh(VRMode->GetAssetContainer().WindowMesh)
896 Вызывает FloatingUIs.Add(InfoDisplayPanelID, InfoDisplayPanel)
901 Записывает в QuickRadialMenu значение GetOwner().SpawnTransientSceneActor<AVREditorRadialFloatingUI>(TEXT("QuickRadialmenu"), bWithSceneComponent)
902 Объявляет — FVector RelativeOffset = FVector::ZeroVector;
903 Если (VRMode->GetHMDDeviceType() == SteamVR)
905   Записывает в RelativeOffset значение FVector(-5.0f, 0.0f, 5.0f)
907 Иначе
907   Если (VRMode->GetHMDDeviceType() == OculusHMD)
909     Записывает в RelativeOffset значение FVector(0.0f, 0.0f, 3.0f)
912 Вызывает QuickRadialMenu->SetRelativeOffset(RelativeOffset)
913 Вызывает QuickRadialMenu->ShowUI(bShowUI, false, 0.0f, false)
919 Объявляет — const FName TabIdentifier = NAME_None;
920 Объявляет — const TSharedRef<SWidget> SequencerWidget = SNullWidget::NullWidget;
922 Объявляет — TSharedRef<SWidget> WidgetToDraw = SNew(SDPIScaler) .DPIScale(VREd::EditorUIScale->GetFloat()) [ SequencerWidget ] ;
930 Объявляет — const bool bWithSceneComponent = false;
931 Объявляет — AVREditorFloatingUI* SequencerUI = GetOwner().SpawnTransientSceneActor<AVREditorDockableWindow>(TEXT("SequencerUI"), bWithSceneComponent);
932 Вызывает SequencerUI->SetSlateWidget(*this, SequencerPanelID, WidgetToDraw, FIntPoint((int32)VREd::SequencerUIResolutionX->GetFloat(), (int32)VREd::SequencerUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
933 Вызывает SequencerUI->ShowUI(false)
934 Вызывает FloatingUIs.Add(SequencerPanelID, SequencerUI)
```

<a id="sym-1145065"></a>

## UVREditorUISystem::OnAssetEditorOpened

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 939 · function

```
void UVREditorUISystem::OnAssetEditorOpened(UObject * Asset)
```

AST · строки 939–958

```
944 Объявляет — TArray<IAssetEditorInstance*> Editors = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorsForAsset(Asset);
945 Перебор — for ( IAssetEditorInstance* Editor : Editors )
947   Если (Editor->GetAssociatedTabManager().IsValid())
949     Вызывает Editor->GetAssociatedTabManager()->SetCanDoDragOperation(false)
951   Иначе
953     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
954     Вызывает LevelEditorModule.GetLevelEditorTabManager().ToSharedRef()->SetCanDoDragOperation(false)
```

<a id="sym-1145066"></a>

## UVREditorUISystem::IsShowingEditorUIPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 960 · function

```
bool UVREditorUISystem::IsShowingEditorUIPanel(const VREditorPanelID & InPanelID) const
```

AST · строки 960–969

```
962 Объявляет — AVREditorFloatingUI* Panel = GetPanel(InPanelID);
963 Если ( Panel != nullptr )
965   Возвращает Panel->IsUIVisible()
968 Возвращает false
```

<a id="sym-1145067"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 971 · function

```
void UVREditorUISystem::ShowEditorUIPanel(const UWidgetComponent * WidgetComponent,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront,const bool bDragFromOpen,const bool bPlaySound)
```

AST · строки 971–985

```
973 Объявляет — AVREditorFloatingUI* ResultPanel = nullptr;
974 Перебор — for (auto& CurrentUI : FloatingUIs)
976   Объявляет — AVREditorFloatingUI* Panel = CurrentUI.Value;
977   Если (Panel != nullptr && Panel->GetWidgetComponent() == WidgetComponent)
979     Записывает в ResultPanel значение Panel
980     Выходит из ближайшего цикла или switch — break;
984 Вызывает ShowEditorUIPanel(ResultPanel, Interactor, bShouldShow, bSpawnInFront, bDragFromOpen, bPlaySound)
```

<a id="sym-1145068"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 987 · function

```
void UVREditorUISystem::ShowEditorUIPanel(const VREditorPanelID & InPanelID,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront,const bool bDragFromOpen,const bool bPlaySound)
```

AST · строки 987–991

```
989 Объявляет — AVREditorFloatingUI* Panel = GetPanel(InPanelID);
990 Вызывает ShowEditorUIPanel(Panel, Interactor, bShouldShow, bSpawnInFront, bDragFromOpen, bPlaySound)
```

<a id="sym-1145069"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 993 · function

```
void UVREditorUISystem::ShowEditorUIPanel(AVREditorFloatingUI * Panel,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront,const bool bDragFromOpen,const bool bPlaySound)
```

AST · строки 993–1131

```
995 Если (Panel != nullptr)
997   Объявляет — AVREditorFloatingUI::EDockedTo DockedTo = Panel->GetDockedTo();
998   Если (bShouldShow && (bSpawnInFront || DockedTo == AVREditorFloatingUI::EDockedTo::Nothing || bDragFromOpen))
1000     Вызывает Panel->SetScale(Panel->GetInitialScale(), false)
1003     Если (DockedTo == AVREditorFloatingUI::EDockedTo::Nothing && Panel->CreationContext.ParentActor == nullptr)
1005       Вызывает Panel->SetDockedTo(AVREditorBaseActor::EDockedTo::Room)
1008     Объявляет — const float OpenDistance = VREd::UIPanelOpenDistance->GetFloat() * GetOwner().GetWorldScaleFactor();
1009     Объявляет — FTransform WindowToWorldTransform;
1010     Объявляет — bool bOpenAtControllerPosition = Panel->CreationContext.PanelSpawnOffset.Equals(FTransform::Identity);
1012     Если (bOpenAtControllerPosition)
1015       Объявляет — FTransform HandTransform;
1016       Объявляет — FVector HandForward;
1017       Вызывает Interactor->GetTransformAndForwardVector(HandTransform, HandForward)
1019       Вызывает WindowToWorldTransform.SetLocation(HandTransform.GetLocation() + (HandForward.GetSafeNormal() * OpenDistance))
1020       Объявляет — const FQuat Rotation = (HandTransform.GetLocation() - WindowToWorldTransform.GetLocation()).ToOrientationQuat() * FRotator(VREd::UIPanelOpenRotationPitchOffset->GetFloat(), 0.f, 0.f).Quaternion();
1021       Вызывает WindowToWorldTransform.SetRotation(Rotation)
1023     Иначе
1025       Объявляет — FTransform EditorHeadTransform = VRMode->GetWorldInteraction().GetHeadTransform();
1026       Объявляет — FRotator EditorHeadRotationAxisAligned = EditorHeadTransform.GetRotation().Rotator();
1027       Записывает в EditorHeadRotationAxisAligned.Pitch значение 0
1028       Записывает в EditorHeadRotationAxisAligned.Roll значение 0
1029       Объявляет — FQuat FinishedHMDRotator(EditorHeadRotationAxisAligned);
1031       Объявляет — FVector NewLocation = EditorHeadTransform.GetLocation() + (FinishedHMDRotator.GetForwardVector().GetSafeNormal() * Panel->CreationContext.PanelSpawnOffset.GetLocation().X);
1032       Обновляет NewLocation операцией += с FinishedHMDRotator.GetRightVector().GetSafeNormal() * Panel->CreationContext.PanelSpawnOffset.GetLocation().Y
1033       Обновляет NewLocation операцией += с FinishedHMDRotator.GetUpVector().GetSafeNormal() * Panel->CreationContext.PanelSpawnOffset.GetLocation().Z
1034       Вызывает WindowToWorldTransform.SetLocation(NewLocation)
1035       Вызывает WindowToWorldTransform.SetRotation(FinishedHMDRotator)
1038     Если (bDragFromOpen)
1040       Объявляет — AVREditorDockableWindow* DockableWindow = Cast<AVREditorDockableWindow>(Panel);
1041       Если (DockableWindow != nullptr)
1043         Записывает в bDragPanelFromOpen значение true
1044         Записывает в DragPanelFromOpenTime значение 0.0f
1045         Записывает в bPanelCanScale значение false
1047         Вызывает DockableWindow->SetActorTransform(WindowToWorldTransform)
1048         Вызывает DockableWindow->SetDockSelectDistance(OpenDistance)
1050         Объявляет — const bool bPlayStartDragSound = false;
1051         Вызывает StartDraggingDockUI(DockableWindow, Interactor, OpenDistance, bPlayStartDragSound)
1052         Вызывает VRMode->GetWorldInteraction().SetDraggedInteractable(DockableWindow, Interactor)
1056     Иначе
1056       Если (Panel->CreationContext.ParentActor != nullptr)
1058         Объявляет — FVector TransformedOffset = Panel->CreationContext.ParentActor->GetTransform().TransformVector(Panel->CreationContext.PanelSpawnOffset.GetLocation());
1059         Объявляет — FVector NewLocation = Panel->CreationContext.ParentActor->GetActorLocation() + TransformedOffset;
1060         Объявляет — FQuat NewRotation = Panel->CreationContext.ParentActor->GetActorRotation().Quaternion() * Panel->CreationContext.PanelSpawnOffset.GetRotation();
1061         Вызывает Panel->SetActorLocationAndRotation(NewLocation, NewRotation)
1062         Вызывает Panel->AttachToActor(Panel->CreationContext.ParentActor, FAttachmentTransformRules::KeepWorldTransform)
1065       Иначе
1067         Если (DockedTo != AVREditorFloatingUI::EDockedTo::Room)
1069           Вызывает Panel->SetDockedTo(AVREditorBaseActor::EDockedTo::Room)
1072         Объявляет — const FTransform RoomToWorld = GetOwner().GetRoomTransform();
1073         Объявляет — const FTransform WorldToRoom = RoomToWorld.Inverse();
1074         Объявляет — const FTransform WindowToRoomTransform = WindowToWorldTransform * WorldToRoom;
1075         Объявляет — const FVector RoomSpaceWindowLocation = WindowToRoomTransform.GetLocation() / GetOwner().GetWorldScaleFactor();
1076         Объявляет — const FQuat RoomSpaceWindowRotation = WindowToRoomTransform.GetRotation();
1077         Вызывает Panel->SetRelativeOffset(RoomSpaceWindowLocation)
1078         Объявляет — FRotator Rotation;
1080         Если (bOpenAtControllerPosition)
1082           Записывает в Rotation значение RoomSpaceWindowRotation.Rotator()
1084         Иначе
1086           Записывает в Rotation значение WindowToRoomTransform.Rotator()
1087           Обновляет Rotation.Yaw операцией += с 180
1088           Обновляет Rotation.Yaw операцией += с Panel->CreationContext.PanelSpawnOffset.GetRotation().Rotator().Yaw
1091         Вызывает Panel->SetLocalRotation(Rotation)
1096   Если (!bShouldShow)
1099     Объявляет — const VREditorPanelID& PanelID = Panel->GetID();
1100     Если (PanelID == SequencerPanelID)
1102       Если (GetOwner().GetCurrentSequencer() != nullptr)
1104         Вызывает Panel->SetSlateWidget(*this, SequencerPanelID, SNullWidget::NullWidget, FIntPoint((int32)VREd::SequencerUIResolutionX->GetFloat(), (int32)VREd::SequencerUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
1105         Вызывает FVREditorActionCallbacks::CloseSequencer(GetOwner().GetCurrentSequencer()->GetRootMovieSceneSequence())
1108     Иначе
1108       Если (PanelID.ToString().Contains(ActorPreviewPrefix))
1111         Объявляет — TObjectPtr<AActor>* PreviewedActorPtr = PreviewWindowInfo.Find(PanelID);
1112         Если (PreviewedActorPtr != nullptr)
1114           Объявляет — AActor* PreviewedActor = *PreviewedActorPtr;
1115           Если (PreviewedActor && GetOwner().GetLevelViewportPossessedForVR().IsActorPreviewPinned(PreviewedActor))
1117             Вызывает GetOwner().GetLevelViewportPossessedForVR().ToggleActorPreviewIsPinned(PreviewedActor)
1123   Вызывает Panel->ShowUI(bShouldShow)
1125   Если (bPlaySound)
1127     Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
1128     Вызывает VRMode->PlaySound(bShouldShow ? AssetContainer.DockableWindowOpenSound : AssetContainer.DockableWindowCloseSound, Panel->GetActorLocation())
```

<a id="sym-1145070"></a>

## UVREditorUISystem::IsShowingRadialMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1134 · function

```
bool UVREditorUISystem::IsShowingRadialMenu(const UVREditorInteractor * Interactor) const
```

AST · строки 1134–1146

```
1136 Если (QuickRadialMenu != nullptr)
1138   Объявляет — const EControllerHand DockedToHand = QuickRadialMenu->GetDockedTo() == AVREditorFloatingUI::EDockedTo::LeftArm ? EControllerHand::Left : EControllerHand::Right;
1139   Объявляет — const UVREditorInteractor* DockedToInteractor = GetOwner().GetHandInteractor(DockedToHand);
1140   Возвращает DockedToInteractor == Interactor && !QuickRadialMenu->IsHidden()
1142 Иначе
1144   Возвращает false
```

<a id="sym-1145071"></a>

## UVREditorUISystem::TryToSpawnRadialMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1149 · function

```
void UVREditorUISystem::TryToSpawnRadialMenu(UVREditorInteractor * Interactor,const bool bForceRefresh,const bool bPlaySound)
```

AST · строки 1149–1185

```
1151 Если ( Interactor != nullptr && Interactor->GetControllerType() == EControllerType::UI)
1153   Объявляет — UVREditorInteractor* MotionControllerInteractor = Cast<UVREditorInteractor>( Interactor );
1154   Если ( MotionControllerInteractor != nullptr )
1157     Объявляет — EViewportInteractionDraggingMode DraggingMode = Interactor->GetDraggingMode();
1159     Объявляет — bool bNeedsSpawn = (bForceRefresh || !QuickRadialMenu->IsUIVisible()) && MotionControllerInteractor == UIInteractor && DraggingMode != EViewportInteractionDraggingMode::TransformablesAtLaserImpact && // Don't show radial menu if the hand is busy dragging something around DraggingMode != EViewportInteractionDraggingMode::TransformablesFreely && DraggingMode != EViewportInteractionDraggingMode::World && DraggingMode != EViewportInteractionDraggingMode::AssistingDrag && bDragPanelFromOpen == false;
1167     Если (bNeedsSpawn)
1169       Записывает в RadialMenuModifierSpawnTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
1170       Если (bRadialMenuIsNumpad)
1172         Вызывает BuildNumPadWidget()
1174       Иначе
1176         Вызывает BuildRadialMenuWidget()
1178       Объявляет — const AVREditorFloatingUI::EDockedTo DockedTo = UIInteractor->GetControllerSide() == EControllerHand::Left ? AVREditorFloatingUI::EDockedTo::LeftArm : AVREditorFloatingUI::EDockedTo::RightArm;
1179       Вызывает QuickRadialMenu->SetDockedTo(DockedTo)
1180       Вызывает QuickRadialMenu->ShowUI(true)
1181       Вызывает Interactor->TryOverrideControllerType(EControllerType::UI)
```

<a id="sym-1145072"></a>

## UVREditorUISystem::HideRadialMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1188 · function

```
void UVREditorUISystem::HideRadialMenu(const bool bPlaySound,const bool bAllowFading)
```

AST · строки 1188–1196

```
1191 Если ( IsShowingRadialMenu( UIInteractor ))
1193   Вызывает QuickRadialMenu->ShowUI( false, bAllowFading, VREd::RadialMenuFadeDelay->GetFloat(), bPlaySound )
1195 Вызывает UIInteractor->TryOverrideControllerType(EControllerType::Unknown)
```

<a id="sym-1145073"></a>

## UVREditorUISystem::MakeDockableUITransformOnLaser

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1199 · function

```
FTransform UVREditorUISystem::MakeDockableUITransformOnLaser(AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance) const
```

AST · строки 1199–1216

```
1201 Объявляет — FTransform HandTransform;
1202 Объявляет — FVector HandForward;
1203 Вызывает Interactor->GetTransformAndForwardVector( HandTransform, HandForward )
1204 Объявляет — FTransform InteractorTransform = Interactor->GetTransform();
1207 Объявляет — FVector LaserPointerStart, LaserPointerEnd;
1208 Объявляет — const bool bEvenIfBlocked = true;
1209 Вызывает Interactor->GetLaserPointer( /* Out */ LaserPointerStart, /* Out */ LaserPointerEnd, bEvenIfBlocked )
1211 Объявляет — const FVector LaserPointerDirection = ( LaserPointerEnd - LaserPointerStart ).GetSafeNormal();
1212 Объявляет — const FVector NewLocation = InteractorTransform.GetLocation() + ( LaserPointerDirection * DockSelectDistance );
1214 Объявляет — const FTransform LaserImpactToWorld( InteractorTransform.GetRotation(), NewLocation );
1215 Возвращает LaserImpactToWorld
```

<a id="sym-1145074"></a>

## UVREditorUISystem::MakeDockableUITransform

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1219 · function

```
FTransform UVREditorUISystem::MakeDockableUITransform(AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance)
```

AST · строки 1219–1239

```
1221 Объявляет — const FTransform LaserImpactToWorld = MakeDockableUITransformOnLaser( DraggingUI, Interactor, DockSelectDistance );
1222 Объявляет — const FTransform UIToLaserImpact = DraggingUIOffsetTransform;
1223 Объявляет — const FTransform UIToWorld = UIToLaserImpact * LaserImpactToWorld;
1226 Если (!bPanelCanScale && bDragPanelFromOpen && UIInteractor != nullptr && DraggingUI != nullptr && InteractorDraggingUI != nullptr && UIInteractor == InteractorDraggingUI)
1228   Объявляет — UVREditorInteractor* MotionController = Cast<UVREditorInteractor>(InteractorDraggingUI);
1229   Если (MotionController != nullptr)
1231     Если (MotionController->GetTrackpadPosition().IsNearlyZero(0.1f))
1233       Записывает в bPanelCanScale значение true
1238 Возвращает UIToWorld
```

<a id="sym-1145075"></a>

## UVREditorUISystem::StartDraggingDockUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1242 · function

```
void UVREditorUISystem::StartDraggingDockUI(AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance,const bool bPlaySound)
```

AST · строки 1242–1261

```
1244 Записывает в InteractorDraggingUI значение Interactor
1245 Объявляет — FTransform UIToWorld = InitDraggingDockUI->GetActorTransform();
1246 Вызывает UIToWorld.SetScale3D( FVector( 1.0f ) )
1247 Объявляет — const FTransform WorldToUI = UIToWorld.Inverse();
1249 Объявляет — const FTransform LaserImpactToWorld = MakeDockableUITransformOnLaser( InitDraggingDockUI, Interactor, DockSelectDistance );
1250 Объявляет — const FTransform LaserImpactToUI = LaserImpactToWorld * WorldToUI;
1251 Объявляет — const FTransform UIToLaserImpact = LaserImpactToUI.Inverse();
1252 Записывает в DraggingUIOffsetTransform значение UIToLaserImpact
1254 Записывает в DraggingUI значение InitDraggingDockUI
1255 Вызывает DraggingUI->SetDockedTo( AVREditorFloatingUI::EDockedTo::Dragging )
1257 Если (bPlaySound)
1259   Вызывает VRMode->PlaySound(VRMode->GetAssetContainer().DockableWindowDragSound, LaserImpactToWorld.GetLocation())
```

<a id="sym-1145076"></a>

## UVREditorUISystem::GetDraggingDockUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1263 · function

```
AVREditorDockableWindow * UVREditorUISystem::GetDraggingDockUI() const
```

AST · строки 1263–1266

```
1265 Возвращает DraggingUI
```

<a id="sym-1145077"></a>

## UVREditorUISystem::StopDraggingDockUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1268 · function

```
void UVREditorUISystem::StopDraggingDockUI(UVREditorInteractor * VREditorInteractor,const bool bPlaySound)
```

AST · строки 1268–1295

```
1270 Если ( IsInteractorDraggingDockUI( VREditorInteractor ) )
1273   Объявляет — UViewportInteractor* OtherInteractor = VREditorInteractor->GetOtherInteractor();
1274   Если ( OtherInteractor )
1276     Объявляет — UVREditorInteractor* MotionControllerOtherInteractor = Cast<UVREditorInteractor>( OtherInteractor );
1277     Если ( MotionControllerOtherInteractor )
1280       Вызывает DraggingUI->SetDockedTo( AVREditorFloatingUI::EDockedTo::Room )
1283       Если (bPlaySound)
1285         Вызывает VRMode->PlaySound(VRMode->GetAssetContainer().DockableWindowDropSound, DraggingUI->GetActorLocation())
1289       Записывает в DraggingUI значение nullptr
1290       Вызывает InteractorDraggingUI->SetDraggingMode( EViewportInteractionDraggingMode::Nothing )
1291       Записывает в InteractorDraggingUI значение nullptr
```

<a id="sym-1145078"></a>

## UVREditorUISystem::IsDraggingDockUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1297 · function

```
bool UVREditorUISystem::IsDraggingDockUI()
```

AST · строки 1297–1300

```
1299 Возвращает DraggingUI != nullptr && DraggingUI->GetDockedTo() == AVREditorFloatingUI::EDockedTo::Dragging
```

<a id="sym-1145079"></a>

## UVREditorUISystem::IsInteractorDraggingDockUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1302 · function

```
bool UVREditorUISystem::IsInteractorDraggingDockUI(const UVREditorInteractor * Interactor) const
```

AST · строки 1302–1305

```
1304 Возвращает InteractorDraggingUI && InteractorDraggingUI == Interactor
```

<a id="sym-1145080"></a>

## UVREditorUISystem::IsDraggingPanelFromOpen

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1307 · function

```
bool UVREditorUISystem::IsDraggingPanelFromOpen() const
```

AST · строки 1307–1310

```
1309 Возвращает bDragPanelFromOpen
```

<a id="sym-1145081"></a>

## UVREditorUISystem::TogglePanelsVisibility

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1312 · function

```
void UVREditorUISystem::TogglePanelsVisibility()
```

AST · строки 1312–1345

```
1314 Объявляет — bool bAnyPanelsVisible = false;
1317 Перебор — for (auto& CurrentUI : FloatingUIs)
1319   Объявляет — AVREditorFloatingUI* Panel = CurrentUI.Value;
1320   Если (Panel && Panel->IsUIVisible())
1322     Записывает в bAnyPanelsVisible значение true
1323     Выходит из ближайшего цикла или switch — break;
1328 Объявляет — const bool bShowUI = !bAnyPanelsVisible;
1330 Перебор — for (auto& CurrentUI : FloatingUIs)
1332   Объявляет — AVREditorFloatingUI* Panel = CurrentUI.Value;
1333   Если (Panel != nullptr && Panel->IsUIVisible() != bShowUI)
1335     Вызывает Panel->ShowUI(bShowUI)
1339 Если (UIInteractor)
1342   Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
1343   Вызывает VRMode->PlaySound(bShowUI ? AssetContainer.DockableWindowOpenSound : AssetContainer.DockableWindowCloseSound, UIInteractor->GetTransform().GetLocation())
```

<a id="sym-1145082"></a>

## UVREditorUISystem::GetMaxDockWindowSize

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1347 · function

```
float UVREditorUISystem::GetMaxDockWindowSize() const
```

Возвращает результат VREd::MaxDockWindowSize->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1347–1350

```
1349 Возвращает VREd::MaxDockWindowSize->GetFloat()
```

<a id="sym-1145083"></a>

## UVREditorUISystem::GetMinDockWindowSize

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1352 · function

```
float UVREditorUISystem::GetMinDockWindowSize() const
```

Возвращает результат VREd::MinDockWindowSize->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает VREd::MinDockWindowSize->GetFloat()
```

<a id="sym-1145084"></a>

## UVREditorUISystem::IsProxyTabSupported

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1357 · function

```
void UVREditorUISystem::IsProxyTabSupported(FTabId TabId,bool & bOutIsTabSupported)
```

AST · строки 1357–1365

```
1360 Объявляет — static FName VisualizerSpawnPointTabId( "VisualizerSpawnPoint" );
1361 Если ( TabId.TabType == VisualizerSpawnPointTabId )
1363   Записывает в bOutIsTabSupported значение false
```

<a id="sym-1145085"></a>

## UVREditorUISystem::OnProxyTabLaunched

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1367 · function

```
void UVREditorUISystem::OnProxyTabLaunched(TSharedPtr<SDockTab> NewTab)
```

Передаёт управление ShowAssetEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1367–1370

```
1369 Вызывает ShowAssetEditor()
```

<a id="sym-1145086"></a>

## UVREditorUISystem::OnAttentionDrawnToTab

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1372 · function

```
void UVREditorUISystem::OnAttentionDrawnToTab(TSharedPtr<SDockTab> NewTab)
```

AST · строки 1372–1380

```
1375 Объявляет — static FName LevelEditorTabID( "LevelEditor" );
1376 Если ( NewTab->GetLayoutIdentifier().TabType != LevelEditorTabID )
1378   Вызывает ShowAssetEditor()
```

<a id="sym-1145087"></a>

## UVREditorUISystem::ShowAssetEditor

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1382 · function

```
void UVREditorUISystem::ShowAssetEditor()
```

AST · строки 1382–1398

```
1384 Записывает в bRefocusViewport значение true
1388 Объявляет — AVREditorFloatingUI* AssetEditorPanel = GetPanel(TabManagerPanelID);
1389 Если (AssetEditorPanel != nullptr && !AssetEditorPanel->IsUIVisible())
1391   Объявляет — const bool bShouldShow = true;
1392   Объявляет — const bool bSpawnInFront = true;
1393   Вызывает ShowEditorUIPanel(AssetEditorPanel, UIInteractor, bShouldShow, bSpawnInFront)
1396   Вызывает UIInteractor->PlayHapticEffect( VREd::UIAssetEditorSummonedOnHandHapticFeedbackStrength->GetFloat() )
```

<a id="sym-1145088"></a>

## UVREditorUISystem::TogglePanelVisibility

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1400 · function

```
void UVREditorUISystem::TogglePanelVisibility(const VREditorPanelID & InPanelID)
```

AST · строки 1400–1418

```
1402 Объявляет — AVREditorFloatingUI* Panel = GetPanel(InPanelID);
1403 Если (Panel != nullptr)
1405   Объявляет — const bool bIsShowing = Panel->IsUIVisible();
1406   Если (bIsShowing)
1408     Вызывает Panel->ShowUI(false)
1410   Иначе
1412     Объявляет — const bool bDragFromOpen = ShouldPreviewPanel();
1413     Объявляет — const bool bSpawnInFront = true;
1414     Объявляет — const bool bPlaySound = false;
1415     Вызывает ShowEditorUIPanel(Panel, UIInteractor, !bIsShowing, bSpawnInFront, bDragFromOpen, bPlaySound)
```

<a id="sym-1145089"></a>

## UVREditorUISystem::DockableAreaRestored

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1420 · function

```
void UVREditorUISystem::DockableAreaRestored()
```

AST · строки 1420–1422

```
1421 Пустое тело функции.
```

<a id="sym-1145090"></a>

## UVREditorUISystem::MakeUniformGridMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1426 · function

```
void UVREditorUISystem::MakeUniformGridMenu(const TSharedRef<FMultiBox> & MultiBox,const TSharedRef<SMultiBoxWidget> & MultiBoxWidget,int32 Columns)
```

AST · строки 1426–1474

```
1429 Объявляет — const TArray< TSharedRef<const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
1430 Объявляет — const uint32 NumItems = Blocks.Num();
1431 Если ( NumItems == 0 )
1433   Завершает вызов без значения
1436 Объявляет — TSharedRef<SUniformGridPanel> GridPanel = SNew( SUniformGridPanel ) .SlotPadding(3.0f);
1438 Вызывает MultiBox.Get().SetStyle(&FVREditorStyle::Get(), FVREditorStyle::GetStyleSetName())
1439 Объявляет — int32 Index = 0;
1440 Объявляет — int32 Row = 0;
1441 Перебор — for( const TSharedRef<const FMultiBlock>& MultiBlock : Blocks )
1443   Объявляет — const TSharedRef<const FMultiBlock>& Block = MultiBlock;
1444   Если (Block->GetType() == EMultiBlockType::MenuEntry)
1446     Объявляет — TSharedRef<SWidget> BlockWidget = Block->MakeWidget(MultiBoxWidget, EMultiBlockLocation::Middle, true, nullptr)->AsWidget();
1448     Объявляет — int32 Column = (int32) FMath::Fmod(static_cast<float>(Index), static_cast<float>(Columns));
1449     Записывает в Row значение FMath::DivideAndRoundDown(Index, Columns)
1450     Объявляет — TSharedRef<SOverlay> TestOverlay = SNew(SOverlay);
1451     Операция — GridPanel->AddSlot(Column, Row) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(TestOverlay, SOverlay) ]
1460     Операция — Index++
1464 Вызывает MultiBoxWidget->SetContent( SNew(SScrollBox) + SScrollBox::Slot() .Padding(0, 0, 0, 0) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ GridPanel ] )
```

<a id="sym-1145091"></a>

## UVREditorUISystem::AddHoverableButton

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1476 · function

```
TSharedRef<SWidget> UVREditorUISystem::AddHoverableButton(TSharedRef<SWidget> & BlockWidget,FName ButtonType,TSharedRef<SOverlay> & TestOverlay)
```

AST · строки 1476–1491

```
1479 Объявляет — TSharedRef<SWidget> TestWidget = FindWidgetOfType(BlockWidget, ButtonType);
1480 Если (TestWidget != SNullWidget::NullWidget)
1482   Объявляет — TSharedRef<SButton> Button = StaticCastSharedRef<SButton>(TestWidget);
1483   Вызывает Button->SetRenderTransformPivot(FVector2D(0.5, 0.5))
1484   Объявляет — FSlateSound SlateButtonPressSound = FSlateSound();
1486   Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
1487   Вызывает SlateButtonPressSound.SetResourceObject(AssetContainer.ButtonPressSound)
1488   Вызывает Button->SetPressedSound(SlateButtonPressSound)
1490 Возвращает BlockWidget
```

<a id="sym-1145092"></a>

## UVREditorUISystem::SetButtonFormatting

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1493 · function

```
TSharedRef<SWidget> UVREditorUISystem::SetButtonFormatting(TSharedRef<SWidget> & BlockWidget,float WrapSize)
```

AST · строки 1493–1537

```
1495 Объявляет — TSharedRef<SWidget> TestWidget = FindWidgetOfType(BlockWidget, FName(TEXT("SImage")));
1496 Если (TestWidget != SNullWidget::NullWidget)
1498   Объявляет — TSharedRef<SImage> Image = StaticCastSharedRef<SImage>(TestWidget);
1499   Вызывает Image->SetRenderTransformPivot(FVector2D(0.5f, 0.5f))
1500   Вызывает Image->SetRenderTransform(FTransform2D(4.0f))
1504 Записывает в TestWidget значение FindWidgetOfType(BlockWidget, FName(TEXT("STextBlock")))
1505 Если (TestWidget != SNullWidget::NullWidget)
1507   Объявляет — TSharedRef<STextBlock> TextBlock = StaticCastSharedRef<STextBlock>(TestWidget);
1508   Вызывает TextBlock->SetWrapTextAt(WrapSize)
1509   Вызывает TextBlock->SetJustification(ETextJustify::Center)
1512   Объявляет — TSharedRef<SWidget> TestCheckbox = FindWidgetOfType(BlockWidget, FName(TEXT("SCheckBox")));
1513   Если (TestCheckbox != SNullWidget::NullWidget)
1515     Объявляет — TSharedRef<SCheckBox> CheckBox = StaticCastSharedRef<SCheckBox>(TestCheckbox);
1516     Объявляет — TAttribute<FSlateColor> DynamicSelectedTextColor = TAttribute<FSlateColor>::Create( TAttribute<FSlateColor>::FGetter::CreateLambda([this, CheckBox]() -> FSlateColor { return CheckBox->IsChecked() ? this->GetOwner().GetColor(UVREditorMode::EColors::UIColor) : FSlateColor(FLinearColor::White); } ) );
1523     Объявляет — TAttribute<FSlateFontInfo> DynamicSelectedTextFont = TAttribute<FSlateFontInfo>::Create( TAttribute<FSlateFontInfo>::FGetter::CreateLambda([CheckBox]() -> FSlateFontInfo { return CheckBox->IsChecked() ? FVREditorStyle::Get().GetFontStyle("VRRadialStyle.ActiveFont") : FVREditorStyle::Get().GetFontStyle("VRRadialStyle.InactiveFont"); } ) );
1530     Вызывает TextBlock->SetColorAndOpacity(DynamicSelectedTextColor)
1531     Вызывает TextBlock->SetFont(DynamicSelectedTextFont)
1536 Возвращает BlockWidget
```

<a id="sym-1145093"></a>

## UVREditorUISystem::SetButtonFormatting::__anonc8f38d930102

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1518 · function

```
FSlateColor UVREditorUISystem::SetButtonFormatting::__anonc8f38d930102()
```

Лямбда AST · строки 1518–1520

```
1517 Захват лямбды — [this, CheckBox]
1519 Возвращает CheckBox->IsChecked() ? this->GetOwner().GetColor(UVREditorMode::EColors::UIColor) : FSlateColor(FLinearColor::White)
```

<a id="sym-1145094"></a>

## UVREditorUISystem::SetButtonFormatting::__anonc8f38d930202

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1525 · function

```
FSlateFontInfo UVREditorUISystem::SetButtonFormatting::__anonc8f38d930202()
```

Лямбда AST · строки 1525–1527

```
1524 Захват лямбды — [CheckBox]
1526 Возвращает CheckBox->IsChecked() ? FVREditorStyle::Get().GetFontStyle("VRRadialStyle.ActiveFont") : FVREditorStyle::Get().GetFontStyle("VRRadialStyle.InactiveFont")
```

<a id="sym-1145095"></a>

## UVREditorUISystem::MakeRadialBoxMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1539 · function

```
void UVREditorUISystem::MakeRadialBoxMenu(const TSharedRef<FMultiBox> & MultiBox,const TSharedRef<SMultiBoxWidget> & MultiBoxWidget,float RadiusRatioOverride,FName ButtonTypeOverride)
```

AST · строки 1539–1604

```
1542 Объявляет — const TArray< TSharedRef< const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
1543 Объявляет — const uint32 NumItems = Blocks.Num();
1544 Если (NumItems == 0)
1546   Завершает вызов без значения
1549 Объявляет — FName StyleName = NAME_None;
1550 Если (!QuickRadialMenu->GetCurrentMenuWidget().IsValid() || MultiBoxWidget != QuickRadialMenu->GetCurrentMenuWidget())
1552   Если (bRadialMenuIsNumpad)
1554     Объявляет — const FName NumPadOverride = TEXT("SButton");
1555     Вызывает QuickRadialMenu->SetButtonTypeOverride(NumPadOverride)
1556     Записывает в StyleName значение FVREditorStyle::GetNumpadStyleSetName()
1558   Иначе
1560     Объявляет — const FName RadialMenuOverride = TEXT("SMenuEntryButton");
1561     Вызывает QuickRadialMenu->SetButtonTypeOverride(RadialMenuOverride)
1562     Записывает в StyleName значение FVREditorStyle::GetSecondaryStyleSetName()
1564   Вызывает QuickRadialMenu->Reset()
1565   Вызывает QuickRadialMenu->SetCurrentMenuWidget(MultiBoxWidget)
1567 Вызывает MultiBox.Get().SetStyle(&FVREditorStyle::Get(), StyleName)
1569 Вызывает QuickRadialMenu->SetNumberOfEntries((float)NumItems)
1571 Перебор — for (const TSharedRef<const FMultiBlock>& MultiBlock : Blocks)
1573   Объявляет — const TSharedRef<const FMultiBlock>& Block = MultiBlock;
1574   Если (Block->GetType() == EMultiBlockType::MenuEntry)
1576     Объявляет — TSharedRef<SWidget> BlockWidget = Block->MakeWidget(MultiBoxWidget, EMultiBlockLocation::Middle, true, nullptr)->AsWidget();
1577     Объявляет — TSharedRef<SOverlay> TestOverlay = SNew(SOverlay);
1579     Записывает в BlockWidget значение AddHoverableButton(BlockWidget, ButtonTypeOverride, TestOverlay)
1580     Записывает в BlockWidget значение SetButtonFormatting(BlockWidget, 50.0f)
1581     Объявляет — TSharedRef<SBox> RadialMenuElement = SNew(SBox);
1582     Вызывает RadialMenuElement->SetContent( SNew(SDPIScaler) .DPIScale(3) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5, 5, 5, 5) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ BlockWidget ] ] )
1597     Объявляет — AVREditorFloatingUI::EDockedTo RadialMenuInteractor = AVREditorFloatingUI::EDockedTo::LeftArm;
1598     Объявляет — const FIntPoint DefaultResolution(VREd::DefaultRadialElementResolutionX->GetInt(), VREd::DefaultRadialElementResolutionY->GetInt());
1599     Вызывает QuickRadialMenu->SetSlateWidget(*this, RadialMenuElement, DefaultResolution, 40.0f, RadialMenuInteractor)
1600     Объявляет — FVRButton ButtonToAdd = FVRButton(QuickRadialMenu->GetWidgetComponents().Last(), FVector(1.0f/25.0f));
1601     Вызывает VRButtons.Add(ButtonToAdd)
```

<a id="sym-1145096"></a>

## UVREditorUISystem::BuildRadialMenuWidget

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1606 · function

```
void UVREditorUISystem::BuildRadialMenuWidget()
```

AST · строки 1606–1622

```
1609 Объявляет — FMultiBox::FOnMakeMultiBoxBuilderOverride VREditorMenuBuilderOverride;
1611 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList());
1612 Объявляет — FMenuBuilder MenuBuilder(false, CommandList, IVREditorModule::Get().GetRadialMenuExtender());
1613 Объявляет — float RadiusOverride = 1.0f;
1614 Если (RadialMenuHandler != nullptr)
1616   Вызывает RadialMenuHandler->BuildRadialMenuCommands(MenuBuilder, CommandList, VRMode, RadiusOverride)
1618 Вызывает VREditorMenuBuilderOverride.BindUObject(this, &UVREditorUISystem::MakeRadialBoxMenu, RadiusOverride, FName(TEXT("SMenuEntryButton")))
1621 Вызывает MenuBuilder.MakeWidget(&VREditorMenuBuilderOverride)
```

<a id="sym-1145097"></a>

## UVREditorUISystem::BuildNumPadWidget

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1624 · function

```
void UVREditorUISystem::BuildNumPadWidget()
```

AST · строки 1624–1747

```
1627 Объявляет — FMultiBox::FOnMakeMultiBoxBuilderOverride VREditorMenuBuilderOverride;
1628 Вызывает VREditorMenuBuilderOverride.BindUObject(this, &UVREditorUISystem::MakeRadialBoxMenu, 0.5f, FName(TEXT("SButton")))
1629 Объявляет — const TSharedRef<FExtender> MenuExtender = MakeShareable(new FExtender());
1630 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList());
1631 Объявляет — FMenuBarBuilder MenuBuilder(CommandList, MenuExtender);
1635 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumThree", "3"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(3)) ) )
1644 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumFour", "4"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(4)) ) )
1653 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumFive", "5"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(5)) ) )
1662 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumSix", "6"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(6)) ) )
1671 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumSeven", "7"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(7)) ) )
1680 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumEight", "8"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(8)) ) )
1689 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NumNine", "9"), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt(9)) ) )
1698 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "Hyphen", "-" ), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic( &FVREditorActionCallbacks::SimulateCharacterEntry, FString( TEXT( "-" ) ) ) ) )
1707 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "Decimal", "." ), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic( &FVREditorActionCallbacks::SimulateCharacterEntry, FString( TEXT( "." ) ) ) ) )
1716 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "NumZero", "0" ), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic( &FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt( 0 ) ) ) )
1725 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "NumOne", "1" ), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic( &FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt( 1 ) ) ) )
1734 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "NumTwo", "2" ), FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateStatic( &FVREditorActionCallbacks::SimulateCharacterEntry, FString::FromInt( 2 ) ) ) )
1745 Вызывает MenuBuilder.MakeWidget(&VREditorMenuBuilderOverride)
```

<a id="sym-1145098"></a>

## UVREditorUISystem::FindWidgetOfType

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1749 · function

```
const TSharedRef<SWidget> & UVREditorUISystem::FindWidgetOfType(const TSharedRef<SWidget> & Content,FName WidgetType)
```

Границы Ctags · строки 1749–1768

```
1751 Если (Content->GetType() == WidgetType)
1753   Возвращает Content
1756 Объявляет — FChildren* Children = Content->GetChildren();
1757 Объявляет — int32 NumChildren = Children->Num();
1759 Цикл — for (int32 Index = 0; Index < NumChildren; ++Index)
1761   Объявляет — const TSharedRef<SWidget>& Found = FindWidgetOfType((Children->GetChildAt(Index)), WidgetType);
1762   Если (Found != SNullWidget::NullWidget)
1764     Возвращает Found
1767 Возвращает SNullWidget::NullWidget
```

<a id="sym-1145099"></a>

## UVREditorUISystem::FindAllWidgetsOfType

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1770 · function

```
const bool UVREditorUISystem::FindAllWidgetsOfType(TArray<TSharedRef<SWidget>> & FoundWidgets,const TSharedRef<SWidget> & Content,FName WidgetType)
```

AST · строки 1770–1788

```
1772 Объявляет — bool bFoundMatch = false;
1773 Если (Content->GetType() == WidgetType)
1775   Вызывает FoundWidgets.Add(Content)
1776   Записывает в bFoundMatch значение true
1779 Объявляет — FChildren* Children = Content->GetChildren();
1780 Объявляет — int32 NumChildren = Children->Num();
1782 Цикл — for (int32 Index = 0; Index < NumChildren; ++Index)
1784   Записывает в bFoundMatch значение FindAllWidgetsOfType(FoundWidgets, (Children->GetChildAt(Index)), WidgetType)
1787 Возвращает bFoundMatch
```

<a id="sym-1145100"></a>

## UVREditorUISystem::OnHoverBeginEffect

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1792 · function

```
void UVREditorUISystem::OnHoverBeginEffect(UVREditorWidgetComponent * Button)
```

AST · строки 1792–1804

```
1794 Объявляет — FVRButton* ButtonToAnimate = VRButtons.FindByPredicate([&Button](const FVRButton& ButtonData) { return Button == ButtonData.ButtonWidget; });
1799 Если (ButtonToAnimate)
1802   Записывает в ButtonToAnimate->AnimationDirection значение EVREditorAnimationState::Forward
```

<a id="sym-1145101"></a>

## UVREditorUISystem::OnHoverBeginEffect::__anonc8f38d930302

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1795 · function

```
UVREditorUISystem::OnHoverBeginEffect::__anonc8f38d930302(const FVRButton& ButtonData)
```

Лямбда AST · строки 1795–1797

```
1794 Захват лямбды — [&Button]
1796 Возвращает Button == ButtonData.ButtonWidget
```

<a id="sym-1145102"></a>

## UVREditorUISystem::OnHoverEndEffect

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1806 · function

```
void UVREditorUISystem::OnHoverEndEffect(UVREditorWidgetComponent * Button)
```

AST · строки 1806–1819

```
1808 Объявляет — FVRButton* ButtonToAnimate = VRButtons.FindByPredicate([&Button](const FVRButton& ButtonData) { return Button == ButtonData.ButtonWidget; });
1813 Если (ButtonToAnimate)
1816   Записывает в ButtonToAnimate->AnimationDirection значение EVREditorAnimationState::Backward
```

<a id="sym-1145103"></a>

## UVREditorUISystem::OnHoverEndEffect::__anonc8f38d930402

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1809 · function

```
UVREditorUISystem::OnHoverEndEffect::__anonc8f38d930402(const FVRButton& ButtonData)
```

Лямбда AST · строки 1809–1811

```
1808 Захват лямбды — [&Button]
1810 Возвращает Button == ButtonData.ButtonWidget
```

<a id="sym-1145104"></a>

## UVREditorUISystem::SequencerOpenendFromRadialMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1821 · function

```
void UVREditorUISystem::SequencerOpenendFromRadialMenu(const bool bInOpenedFromRadialMenu)
```

Выполняет присваивание bSequencerOpenedFromRadialMenu из bInOpenedFromRadialMenu. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1821–1824

```
1823 Записывает в bSequencerOpenedFromRadialMenu значение bInOpenedFromRadialMenu
```

<a id="sym-1145105"></a>

## UVREditorUISystem::CanScalePanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1826 · function

```
bool UVREditorUISystem::CanScalePanel() const
```

AST · строки 1826–1829

```
1828 Возвращает bPanelCanScale || (DraggingUI != nullptr && LaserInteractor != nullptr && InteractorDraggingUI != nullptr && LaserInteractor == InteractorDraggingUI)
```

<a id="sym-1145106"></a>

## UVREditorUISystem::GetUIInteractor

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1831 · function

```
UVREditorInteractor * UVREditorUISystem::GetUIInteractor()
```

AST · строки 1831–1834

```
1833 Возвращает UIInteractor
```

<a id="sym-1145107"></a>

## UVREditorUISystem::GetPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1836 · function

```
AVREditorFloatingUI * UVREditorUISystem::GetPanel(const VREditorPanelID & InPanelID) const
```

AST · строки 1836–1848

```
1838 Объявляет — AVREditorFloatingUI* Result = nullptr;
1839 Если (FloatingUIs.Num() > 0)
1841   Объявляет — TObjectPtr<AVREditorFloatingUI> const * FoundPanel = FloatingUIs.Find(InPanelID);
1842   Если (FoundPanel != nullptr)
1844     Записывает в Result значение *FoundPanel
1847 Возвращает Result
```

<a id="sym-1145108"></a>

## UVREditorUISystem::ResetAll

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1850 · function

```
void UVREditorUISystem::ResetAll()
```

AST · строки 1850–1889

```
1852 Вызывает RadialMenuHandler->Home()
1853 Вызывает HideRadialMenu(false)
1855 Вызывает FVREditorActionCallbacks::DeselectAll()
1858 Объявляет — const bool bShouldShow = false;
1859 Объявляет — const bool bSpawnInFront = false;
1860 Объявляет — const bool bDragFromOpen = false;
1861 Объявляет — const bool bPlaySound = false;
1862 Перебор — for (auto& CurrentUI : FloatingUIs)
1864   Объявляет — AVREditorFloatingUI* FloatingUI = CurrentUI.Value;
1865   Если (FloatingUI != nullptr)
1867     Вызывает ShowEditorUIPanel(FloatingUI, UIInteractor, bShouldShow, bSpawnInFront, bDragFromOpen, bPlaySound)
1870 Вызывает FVREditorActionCallbacks::ChangeEditorModes(FBuiltinEditorModes::EM_Default)
1873 Если (FVREditorActionCallbacks::GetTranslationSnapState() == ECheckBoxState::Checked)
1875   Вызывает FLevelEditorActionCallbacks::LocationGridSnap_Clicked()
1877 Если (FVREditorActionCallbacks::GetRotationSnapState() == ECheckBoxState::Checked)
1879   Вызывает FLevelEditorActionCallbacks::RotationGridSnap_Clicked()
1881 Если (FVREditorActionCallbacks::GetScaleSnapState() == ECheckBoxState::Checked)
1883   Вызывает FLevelEditorActionCallbacks::ScaleGridSnap_Clicked()
1885 Если (FVREditorActionCallbacks::AreAligningToActors(VRMode) == ECheckBoxState::Checked)
1887   Вызывает FVREditorActionCallbacks::ToggleAligningToActors(VRMode)
```

<a id="sym-1145109"></a>

## UVREditorUISystem::CheckForVRDragDrop

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1891 · function

```
bool UVREditorUISystem::CheckForVRDragDrop()
```

AST · строки 1891–1901

```
1893 Если (LaserInteractor != nullptr)
1895   Возвращает LaserInteractor->IsClickingOnUI()
1897 Иначе
1899   Возвращает false
```

<a id="sym-1145110"></a>

## UVREditorUISystem::ShouldPreviewPanel

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1903 · function

```
bool UVREditorUISystem::ShouldPreviewPanel()
```

AST · строки 1903–1919

```
1905 Объявляет — bool bDragFromOpen = true;
1906 Если (LaserInteractor != nullptr)
1909   Объявляет — FHitResult HitResult = LaserInteractor->GetHitResultFromLaserPointer();
1910   Если (HitResult.HitObjectHandle.IsValid())
1912     Если (HitResult.HitObjectHandle == QuickRadialMenu)
1914       Записывает в bDragFromOpen значение !LaserInteractor->IsClickingOnUI()
1918 Возвращает bDragFromOpen
```

<a id="sym-1145111"></a>

## UVREditorUISystem::GetRadialMenuFloatingUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1921 · function

```
AVREditorRadialFloatingUI * UVREditorUISystem::GetRadialMenuFloatingUI() const
```

AST · строки 1921–1924

```
1923 Возвращает QuickRadialMenu
```

<a id="sym-1145112"></a>

## UVREditorUISystem::SwapRadialMenu

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1926 · function

```
void UVREditorUISystem::SwapRadialMenu()
```

AST · строки 1926–1938

```
1928 Если (bRadialMenuIsNumpad)
1930   Записывает в bRadialMenuIsNumpad значение false
1932 Иначе
1934   Записывает в bRadialMenuIsNumpad значение true
1936 Объявляет — const bool bForceRefresh = true;
1937 Вызывает TryToSpawnRadialMenu(UIInteractor, bForceRefresh)
```

<a id="sym-1145113"></a>

## UVREditorUISystem::UpdateSequencerUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 1940 · function

```
void UVREditorUISystem::UpdateSequencerUI()
```

AST · строки 1940–2000

```
1942 Объявляет — AVREditorFloatingUI* SequencerPanel = GetPanel(SequencerPanelID);
1943 Если (SequencerPanel != nullptr)
1945   Объявляет — ISequencer* Sequencer = GetOwner().GetCurrentSequencer();
1946   Если (Sequencer != nullptr)
1948     Объявляет — const TSharedRef<SWidget> SequencerWidget = Sequencer->GetSequencerWidget();
1950     Объявляет — TSharedRef<SWidget> WidgetToDraw = SNew(SDPIScaler) .DPIScale(1.0f) [ SequencerWidget ];
1956     Объявляет — const bool bWithSceneComponent = false;
1957     Вызывает SequencerPanel->SetSlateWidget(*this, SequencerPanelID, WidgetToDraw, FIntPoint((int32)VREd::SequencerUIResolutionX->GetFloat(), (int32)VREd::SequencerUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
1959     Если (bSequencerOpenedFromRadialMenu == true)
1961       Объявляет — const bool bDragFromOpen = ShouldPreviewPanel();
1962       Объявляет — const bool bShouldShow = true;
1963       Объявляет — const bool bSpawnInFront = true;
1964       Вызывает ShowEditorUIPanel(SequencerPanel, UIInteractor, bShouldShow, bSpawnInFront, bDragFromOpen)
1965       Записывает в bSequencerOpenedFromRadialMenu значение false
1968     Если (InfoDisplayPanel != nullptr)
1970       Объявляет — const TSharedRef<SWidget> SequencerTimer = Sequencer->GetTopTimeSliderWidget().ToSharedRef();
1971       Объявляет — TSharedRef<SWidget> SequencerTimerToDraw = SNew(SDPIScaler) .DPIScale(3.0f) [ SequencerTimer ];
1976       Записывает в CurrentWidgetOnInfoDisplay значение SequencerTimerToDraw
1978       Вызывает InfoDisplayPanel->SetSlateWidget(SequencerTimerToDraw)
1980       Объявляет — const AVREditorFloatingUI::EDockedTo DockTo = LaserInteractor == nullptr ? AVREditorFloatingUI::EDockedTo::Nothing : LaserInteractor->GetControllerSide() == EControllerHand::Left ? AVREditorFloatingUI::EDockedTo::LeftHand : AVREditorFloatingUI::EDockedTo::RightHand;
1982       Вызывает InfoDisplayPanel->SetDockedTo(DockTo)
1983       Вызывает InfoDisplayPanel->ShowUI(true)
1986   Иначе
1989     Если (InfoDisplayPanel != nullptr)
1991       Объявляет — const TSharedPtr<SWidget> Widget = InfoDisplayPanel->GetSlateWidget();
1992       Если (Widget.Get() != nullptr && Widget != SNullWidget::NullWidget && Widget == CurrentWidgetOnInfoDisplay)
1994         Вызывает InfoDisplayPanel->ShowUI(false, true, 0.0f, true)
1995         Вызывает CurrentWidgetOnInfoDisplay.Reset()
```

<a id="sym-1145114"></a>

## UVREditorUISystem::UpdateActorPreviewUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2002 · function

```
void UVREditorUISystem::UpdateActorPreviewUI(TSharedRef<SWidget> InWidget,int32 Index,AActor * Actor)
```

AST · строки 2002–2084

```
2005 Объявляет — FString PanelString = ActorPreviewPrefix;
2006 Если (Actor)
2008   Обновляет PanelString операцией += с FString::FromInt(Actor->GetUniqueID())
2010 Объявляет — VREditorPanelID PreviewPanelID = FName(*PanelString);
2011 Объявляет — AVREditorFloatingUI* PreviewPanel = GetPanel(PreviewPanelID);
2014 Если (PreviewPanel && InWidget == SNullWidget::NullWidget)
2016   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActorPreviewUI", "Remove ActorPreviewUI"));
2017   Вызывает FloatingUIs.Remove(PreviewPanelID)
2018   Вызывает PreviewWindowInfo.Remove(PreviewPanelID)
2019   Вызывает GetOwner().GetWorld()->DestroyActor( PreviewPanel )
2020   Вызывает GetOwner().GetLevelViewportPossessedForVR().GetLevelViewportClient().EngineShowFlags.SetSelectionOutline( true )
2021   Завершает вызов без значения
2024 Объявляет — const FIntPoint ViewfinderSize = FIntPoint((int32)VREd::DefaultCameraUIResolutionX->GetFloat(), (int32)VREd::DefaultCameraUIResolutionY->GetFloat());
2027 Если (Actor && PreviewPanel == nullptr)
2029   Объявляет — const FName TabIdentifier = NAME_None;
2031   Объявляет — UWorld* World = GetOwner().GetWorld();
2032   Вызывает check( World != nullptr )
2035   Если (!GEditor->bIsSimulatingInEditor && GEditor->PlayWorld != nullptr && GEditor->PlayWorld == World)
2037     Объявляет — UWorld* LastEditorWorld = GetOwner().GetLastEditorWorld();
2038     Если (LastEditorWorld != nullptr)
2040       Записывает в World значение LastEditorWorld
2044   Объявляет — FActorSpawnParameters ActorSpawnParameters;
2045   Записывает в ActorSpawnParameters.Name значение MakeUniqueObjectName(World->GetCurrentLevel(), AVREditorFloatingCameraUI::StaticClass(), TEXT( "ActorPreviewUI" ) )
2046   Записывает в ActorSpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
2047   Записывает в ActorSpawnParameters.bHideFromSceneOutliner значение true
2048   Записывает в ActorSpawnParameters.ObjectFlags значение RF_Transactional
2050   Записывает в PreviewPanel значение World->SpawnActor<AVREditorFloatingCameraUI>( ActorSpawnParameters )
2051   Вызывает PreviewPanel->SetActorLabel( "ActorPreviewUI" )
2053   Вызывает FloatingUIs.Add(PreviewPanelID, PreviewPanel)
2054   Вызывает PreviewWindowInfo.Add( PreviewPanelID, Actor )
2055   Вызывает Cast<AVREditorFloatingCameraUI>( PreviewPanel )->SetLinkedActor( Actor )
2057   Вызывает PreviewPanel->SetSlateWidget( *this, PreviewPanelID, SNullWidget::NullWidget, ViewfinderSize, VREd::CameraPreviewUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing )
2058   Вызывает PreviewPanel->ShowUI( true )
2062 Если (PreviewPanel != nullptr)
2064   Объявляет — TSharedRef<SWidget> WidgetToDraw = SNew( SDPIScaler ) .DPIScale( VREd::EditorUIScale->GetFloat() ) [ InWidget ] ;
2072   Вызывает PreviewPanel->SetSlateWidget( *this, PreviewPanelID, WidgetToDraw, ViewfinderSize, VREd::CameraPreviewUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing )
2075   Объявляет — const bool bDragFromOpen = false;
2076   Объявляет — const bool bShouldShow = true;
2077   Объявляет — const bool bSpawnInFront = true;
2078   Вызывает ShowEditorUIPanel( PreviewPanel, LaserInteractor, bShouldShow, bSpawnInFront, bDragFromOpen )
2080   Вызывает PreviewPanel->SetDockedTo( AVREditorFloatingUI::EDockedTo::Custom )
2082   Вызывает GetOwner().GetLevelViewportPossessedForVR().GetLevelViewportClient().EngineShowFlags.SetSelectionOutline( false )
```

<a id="sym-1145115"></a>

## UVREditorUISystem::UpdateDetachedActorPreviewUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2086 · function

```
void UVREditorUISystem::UpdateDetachedActorPreviewUI(TSharedRef<SWidget> InWidget,int32 Index)
```

AST · строки 2086–2155

```
2088 Объявляет — FString PanelString = ActorPreviewPrefix + FString::FromInt(Index);
2089 Объявляет — const VREditorPanelID PreviewPanelID = FName(*PanelString);
2090 Объявляет — AVREditorFloatingUI* PreviewPanel = GetPanel(PreviewPanelID);
2093 Если (PreviewPanel && InWidget == SNullWidget::NullWidget)
2095   Вызывает FloatingUIs.Remove(PreviewPanelID)
2096   Вызывает PreviewWindowInfo.Remove(PreviewPanelID)
2097   Вызывает VRMode->DestroyTransientActor(PreviewPanel)
2098   Завершает вызов без значения
2100 Объявляет — FIntPoint ViewfinderSize = FIntPoint((int32)VREd::DefaultCameraUIResolutionX->GetFloat(), (int32)VREd::DefaultCameraUIResolutionY->GetFloat());
2103 Если (PreviewPanel == nullptr)
2105   Объявляет — const FName TabIdentifier = NAME_None;
2106   Объявляет — const bool bWithSceneComponent = false;
2107   Записывает в PreviewPanel значение GetOwner().SpawnTransientSceneActor<AVREditorDockableCameraWindow>(TEXT("ActorDetachablePreviewUI"), bWithSceneComponent)
2108   Записывает в PreviewPanel->CreationContext.bNoCloseButton значение true
2109   Вызывает FloatingUIs.Add(PreviewPanelID, PreviewPanel)
2110   Объявляет — AActor* Actor = GEditor->GetSelectedActors()->GetBottom<AActor>();
2111   Если (Actor)
2113     Вызывает PreviewWindowInfo.Add(PreviewPanelID, Actor)
2115   Вызывает PreviewPanel->SetSlateWidget(*this, PreviewPanelID, SNullWidget::NullWidget, ViewfinderSize, VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
2116   Вызывает PreviewPanel->ShowUI(true)
2120 Если (PreviewPanel != nullptr)
2122   Объявляет — TSharedRef<SWidget> WidgetToDraw = SNew(SDPIScaler) .DPIScale(3.0f) [ InWidget ] ;
2130   Вызывает PreviewPanel->SetSlateWidget(*this, PreviewPanelID, WidgetToDraw, ViewfinderSize, VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
2131   Объявляет — const bool bDragFromOpen = false;
2132   Объявляет — const bool bShouldShow = true;
2133   Объявляет — const bool bSpawnInFront = true;
2134   Вызывает ShowEditorUIPanel(PreviewPanel, UIInteractor, bShouldShow, bSpawnInFront, bDragFromOpen)
2136   Объявляет — const FVector RoomSpaceHeadLocation = VRMode->GetRoomSpaceHeadTransform().GetLocation() / VRMode->GetWorldScaleFactor();
2137   Объявляет — FRotator RoomSpaceHeadYawRotator = VRMode->GetRoomSpaceHeadTransform().GetRotation().Rotator();
2138   Записывает в RoomSpaceHeadYawRotator.Pitch значение 0.0f
2139   Записывает в RoomSpaceHeadYawRotator.Roll значение 0.0f
2141   Объявляет — FTransform NewTransform = VREd::DefaultActorPreviewTransform;
2143   Объявляет — FVector Translation = NewTransform.GetTranslation();
2144   Обновляет Translation.X операцией -= с Index
2145   Обновляет Translation.Y операцией += с Index
2146   Вызывает NewTransform.SetTranslation(Translation)
2147   Если (GetDefault<UVRModeSettings>()->InteractorHand == EInteractorHand::Left)
2149     Вызывает NewTransform.Mirror(EAxis::Y, EAxis::Y)
2151   Обновляет NewTransform операцией *= с FTransform(RoomSpaceHeadYawRotator.Quaternion(), FVector::ZeroVector)
2152   Вызывает PreviewPanel->SetLocalRotation(NewTransform.GetRotation().Rotator())
2153   Вызывает PreviewPanel->SetRelativeOffset(RoomSpaceHeadLocation + NewTransform.GetTranslation())
```

<a id="sym-1145116"></a>

## UVREditorUISystem::UpdateExternalUMGUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2157 · function

```
void UVREditorUISystem::UpdateExternalUMGUI(const FVREditorFloatingUICreationContext & CreationContext)
```

AST · строки 2157–2215

```
2159 Объявляет — const VREditorPanelID PreviewPanelID = CreationContext.PanelID;
2160 Объявляет — AVREditorFloatingUI* ExternalPanel = GetPanel(PreviewPanelID);
2163 Если (ExternalPanel && CreationContext.WidgetClass == nullptr)
2165   Вызывает FloatingUIs.Remove(PreviewPanelID)
2166   Вызывает VRMode->DestroyTransientActor(ExternalPanel)
2167   Завершает вызов без значения
2171 Если (ExternalPanel == nullptr)
2173   Объявляет — const FName TabIdentifier = NAME_None;
2174   Объявляет — const bool bWithSceneComponent = false;
2175   Записывает в ExternalPanel значение GetOwner().SpawnTransientSceneActor<AVREditorDockableWindow>(TEXT("ActorPreviewUMGUI"), bWithSceneComponent)
2179   Записывает в ExternalPanel->CreationContext значение CreationContext
2180   Если (CreationContext.PanelMesh != nullptr)
2182     Вызывает ExternalPanel->SetWindowMesh(CreationContext.PanelMesh)
2185   Вызывает FloatingUIs.Add(PreviewPanelID, ExternalPanel)
2186   Вызывает ExternalPanel->SetUMGWidget(*this, PreviewPanelID, nullptr, FIntPoint((int32)VREd::DefaultEditorUIResolutionX->GetFloat(), (int32)VREd::DefaultEditorUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
2187   Вызывает ExternalPanel->ShowUI(true)
2191 Если (ExternalPanel != nullptr)
2193   Объявляет — UWorld* World = GetOwner().GetWorld();
2194   Если (World != NULL)
2196     Объявляет — FIntPoint UISize = FIntPoint((int32)VREd::DefaultEditorUIResolutionX->GetFloat(), (int32)VREd::DefaultEditorUIResolutionY->GetFloat());
2197     Если (CreationContext.PanelSize != FVector2D::ZeroVector)
2199       Записывает в UISize значение FIntPoint((int32)CreationContext.PanelSize.X, (int32)CreationContext.PanelSize.Y)
2203     Объявляет — const float InEditorUISize = CreationContext.EditorUISize == 0 ? VREd::EditorUISize->GetFloat() : CreationContext.EditorUISize;
2204     Вызывает ExternalPanel->SetUMGWidget(*this, CreationContext.PanelID, CreationContext.WidgetClass, UISize, InEditorUISize, AVREditorFloatingUI::EDockedTo::Nothing)
2207     Объявляет — const bool bOpenAtControllerPosition = CreationContext.PanelSpawnOffset.Equals(FTransform::Identity);
2208     Объявляет — const bool bDragFromOpen = bOpenAtControllerPosition ? ShouldPreviewPanel() : false;
2210     Объявляет — const bool bShouldShow = true;
2211     Объявляет — const bool bSpawnInFront = true;
2212     Вызывает ShowEditorUIPanel(ExternalPanel, UIInteractor, bShouldShow, bSpawnInFront, bDragFromOpen)
```

<a id="sym-1145117"></a>

## UVREditorUISystem::UpdateExternalSlateUI

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2217 · function

```
void UVREditorUISystem::UpdateExternalSlateUI(TSharedRef<SWidget> InWidget,FName Name,FVector2D InSize)
```

AST · строки 2217–2259

```
2219 Объявляет — const VREditorPanelID PreviewPanelID = Name;
2220 Объявляет — AVREditorFloatingUI* ExternalPanel = GetPanel(PreviewPanelID);
2223 Если (ExternalPanel && InWidget == SNullWidget::NullWidget)
2225   Вызывает FloatingUIs.Remove(PreviewPanelID)
2226   Вызывает VRMode->DestroyTransientActor(ExternalPanel)
2227   Завершает вызов без значения
2231 Если (ExternalPanel == nullptr)
2233   Объявляет — const FName TabIdentifier = NAME_None;
2234   Объявляет — const bool bWithSceneComponent = false;
2235   Записывает в ExternalPanel значение GetOwner().SpawnTransientSceneActor<AVREditorDockableWindow>(TEXT("ActorPreviewUI"), bWithSceneComponent)
2236   Вызывает FloatingUIs.Add(PreviewPanelID, ExternalPanel)
2237   Вызывает ExternalPanel->SetSlateWidget(*this, PreviewPanelID, SNullWidget::NullWidget, FIntPoint((int32)VREd::DefaultEditorUIResolutionX->GetFloat(), (int32)VREd::DefaultEditorUIResolutionY->GetFloat()), VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
2238   Вызывает ExternalPanel->ShowUI(true)
2242 Если (ExternalPanel != nullptr)
2244   Объявляет — UWorld* World = GetOwner().GetWorld();
2245   Если (World != NULL)
2247     Объявляет — FIntPoint UISize = FIntPoint((int32)VREd::DefaultEditorUIResolutionX->GetFloat(), (int32)VREd::DefaultEditorUIResolutionY->GetFloat());
2248     Если (InSize != FVector2D::ZeroVector)
2250       Записывает в UISize значение FIntPoint((int32)InSize.X, (int32)InSize.Y)
2252     Вызывает ExternalPanel->SetSlateWidget(*this, PreviewPanelID, InWidget, UISize, VREd::EditorUISize->GetFloat(), AVREditorFloatingUI::EDockedTo::Nothing)
2253     Объявляет — const bool bDragFromOpen = ShouldPreviewPanel();
2254     Объявляет — const bool bShouldShow = true;
2255     Объявляет — const bool bSpawnInFront = true;
2256     Вызывает ShowEditorUIPanel(ExternalPanel, UIInteractor, bShouldShow, bSpawnInFront, bDragFromOpen)
```

<a id="sym-1145118"></a>

## UVREditorUISystem::TransitionWorld

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2261 · function

```
void UVREditorUISystem::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 2261–2296

```
2263 Вызывает check(NewWorld != nullptr)
2265 Если (TransitionState == EEditorWorldExtensionTransitionState::TransitionAll || TransitionState == EEditorWorldExtensionTransitionState::TransitionNonPIEOnly)
2268   Перебор — for (auto& CurrentUI : FloatingUIs)
2270     Объявляет — AVREditorFloatingUI* FloatingUI = CurrentUI.Value;
2271     Если (FloatingUI != nullptr)
2273       Объявляет — UUserWidget* UserWidget = FloatingUI->GetUserWidget();
2274       Если (UserWidget != nullptr)
2278         Объявляет — ULevel* ExistingWidgetOuterLevel = Cast<ULevel>(UserWidget->GetOuter());
2279         Если (ExistingWidgetOuterLevel != nullptr && ExistingWidgetOuterLevel != NewWorld->PersistentLevel)
2281           Вызывает UserWidget->Rename(nullptr, NewWorld->PersistentLevel)
2287   Объявляет — AVREditorFloatingUI* TabManagerUI = GetPanel(TabManagerPanelID);
2288   Если (TabManagerUI != nullptr)
2290     Вызывает TabManagerUI->GetWidgetComponent()->UpdateWidget()
2291     Вызывает ProxyTabManager->SetParentWindow(TabManagerUI->GetWidgetComponent()->GetSlateWindow().ToSharedRef())
2294   Вызывает TryToSpawnRadialMenu(GetUIInteractor(), true, false)
```

<a id="sym-1145119"></a>

## UVREditorUISystem::ToggledDebugMode

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2298 · function

```
void UVREditorUISystem::ToggledDebugMode(bool bDebugModeEnabled)
```

AST · строки 2298–2311

```
2300 Объявляет — const bool bShowAllFloatingUIs = bDebugModeEnabled;
2302 Перебор — for (auto& CurrentUI : FloatingUIs)
2304   Вызывает CurrentUI.Value->ShowUI(bShowAllFloatingUIs, false)
2307 Если (QuickRadialMenu != nullptr)
2309   Вызывает QuickRadialMenu->ShowUI(bShowAllFloatingUIs, false)
```

<a id="sym-1145120"></a>

## UVREditorUISystem::OnCloseAssetEditor

Source/Editor/VREditor/Private/UI/VREditorUISystem.cpp, строка 2313 · function

```
void UVREditorUISystem::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

AST · строки 2313–2321

```
2315 Объявляет — AVREditorFloatingUI* AssetEditorPanel = GetPanel(TabManagerPanelID);
2316 Если (AssetEditorPanel)
2318   Вызывает AssetEditorPanel->SetSlateWidget(SNullWidget::NullWidget)
2319   Вызывает AssetEditorPanel->ShowUI(false)
```

<a id="sym-1145121"></a>

## UVRRadialMenuHandler::UVRRadialMenuHandler

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 97 · function

```
UVRRadialMenuHandler::UVRRadialMenuHandler()
```

AST · строки 97–102

```
97 Инициализирует — : Super(), UIOwner(nullptr)
100 Пустое тело функции.
```

<a id="sym-1145122"></a>

## UVRRadialMenuHandler::BackOutMenu

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 104 · function

```
void UVRRadialMenuHandler::BackOutMenu()
```

AST · строки 104–112

```
106 Если (MenuStack.Num() > 0)
108   Объявляет — FOnRadialMenuGenerated PreviousMenu = MenuStack.Pop();
109   Объявляет — const bool bShouldAddToStack = false;
110   Вызывает RegisterMenuGenerator(PreviousMenu, bShouldAddToStack)
```

<a id="sym-1145123"></a>

## UVRRadialMenuHandler::Home

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 114 · function

```
void UVRRadialMenuHandler::Home()
```

AST · строки 114–119

```
116 Вызывает MenuStack.Empty()
117 Объявляет — const bool bShouldAddToStack = false;
118 Вызывает RegisterMenuGenerator(HomeMenu, bShouldAddToStack)
```

<a id="sym-1145124"></a>

## UVRRadialMenuHandler::Init

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 121 · function

```
void UVRRadialMenuHandler::Init(UVREditorUISystem * InUISystem)
```

AST · строки 121–131

```
123 Записывает в UIOwner значение InUISystem
124 Вызывает HomeMenu.BindUObject(this, &UVRRadialMenuHandler::HomeMenuGenerator)
125 Вызывает SnapMenu.BindUObject(this, &UVRRadialMenuHandler::SnapMenuGenerator)
126 Вызывает GizmoMenu.BindUObject(this, &UVRRadialMenuHandler::GizmoMenuGenerator)
127 Вызывает EditMenu.BindUObject(this, &UVRRadialMenuHandler::EditMenuGenerator)
128 Вызывает SystemMenu.BindUObject(this, &UVRRadialMenuHandler::SystemMenuGenerator)
130 Вызывает Home()
```

<a id="sym-1145125"></a>

## UVRRadialMenuHandler::BuildRadialMenuCommands

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 133 · function

```
void UVRRadialMenuHandler::BuildRadialMenuCommands(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 133–172

```
135 Вызывает UVRRadialMenuHandler::OnRadialMenuGenerated.ExecuteIfBound(MenuBuilder, CommandList, VRMode, RadiusOverride)
139 Если (UIOwner != nullptr && UIOwner->GetRadialMenuFloatingUI() != nullptr)
141   Объявляет — TSharedPtr<SWidget> HomeWidget = SNullWidget::NullWidget;
142   Выбор ветви — switch (MenuStack.Num())
144     Ветка 0
146       Записывает в HomeWidget значение SNew(SImage) .Image(FVREditorStyle::GetBrush("VREditorStyle.Home"))
148       Выходит из ближайшего цикла или switch — break;
150     Ветка 1
152       Записывает в HomeWidget значение SNew(SImage) .Image(FVREditorStyle::GetBrush("VREditorStyle.OneLevel"))
154       Выходит из ближайшего цикла или switch — break;
156     Ветка 2
158       Записывает в HomeWidget значение SNew(SImage) .Image(FVREditorStyle::GetBrush("VREditorStyle.TwoLevel"))
160       Выходит из ближайшего цикла или switch — break;
162     Ветка default
164       Выходит из ближайшего цикла или switch — break;
167   Если (HomeWidget != SNullWidget::NullWidget)
169     Вызывает UIOwner->GetRadialMenuFloatingUI()->UpdateCentralWidgetComponent(HomeWidget)
```

<a id="sym-1145126"></a>

## UVRRadialMenuHandler::HomeMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 174 · function

```
void UVRRadialMenuHandler::HomeMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 174–229

```
176 Вызывает MenuBuilder.BeginSection("Home")
179 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SnapSettings", "Snapping"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.SnapMenu"), FUIAction ( FExecuteAction::CreateUObject(this, &UVRRadialMenuHandler::RegisterMenuGenerator, SnapMenu, true), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
191 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GizmoModes", "Gizmo"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.GizmoMenu"), FUIAction ( FExecuteAction::CreateUObject(this, &UVRRadialMenuHandler::RegisterMenuGenerator, GizmoMenu, true), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
203 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Edit", "Edit"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.EditMenu"), FUIAction ( FExecuteAction::CreateUObject(this, &UVRRadialMenuHandler::RegisterMenuGenerator, EditMenu, true), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
215 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("System", "System"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.SystemMenu"), FUIAction ( FExecuteAction::CreateUObject(this, &UVRRadialMenuHandler::RegisterMenuGenerator, SystemMenu, true), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
228 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1145127"></a>

## UVRRadialMenuHandler::SnapMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 231 · function

```
void UVRRadialMenuHandler::SnapMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 231–347

```
233 Вызывает MenuBuilder.BeginSection("Snap")
235 Вызывает FVREditorActionCallbacks::UpdateSelectingCandidateActorsText(VRMode)
236 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleTranslationSnap", "Translate Snap"), LOCTEXT("ToggleTranslationSnapTooltip", "Toggle Translation Snap"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.TranslateSnap"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::LocationGridSnap_Clicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::GetTranslationSnapState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
249 Объявляет — TAttribute<FText> DynamicTranslationSizeLabel;
250 Вызывает DynamicTranslationSizeLabel.BindStatic(&FVREditorActionCallbacks::GetTranslationSnapSizeText)
251 Вызывает MenuBuilder.AddMenuEntry( DynamicTranslationSizeLabel, LOCTEXT("ToggleTranslationSnapSizeTooltip", "Toggle Translation Snap Size"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.GridNum"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::OnTranslationSnapSizeButtonClicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::ToggleButton )
263 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleRotationSnap", "Rotate Snap"), LOCTEXT("ToggleRotationSnapTooltip", "Toggle Rotation Snap"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.RotateSnap"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::RotationGridSnap_Clicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::GetRotationSnapState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
276 Объявляет — TAttribute<FText> DynamicRotationSizeLabel;
277 Вызывает DynamicRotationSizeLabel.BindStatic(&FVREditorActionCallbacks::GetRotationSnapSizeText)
278 Вызывает MenuBuilder.AddMenuEntry( DynamicRotationSizeLabel, LOCTEXT("ToggleRotationSnapSizeTooltip", "Toggle Rotation Snap Size"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.AngleNum"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::OnRotationSnapSizeButtonClicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
290 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleScaleSnap", "Scale Snap"), LOCTEXT("ToggleScaleSnapTooltip", "Toggle Scale Snap"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.ScaleSnap"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ScaleGridSnap_Clicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::GetScaleSnapState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
303 Объявляет — TAttribute<FText> DynamicScaleSizeLabel;
304 Вызывает DynamicScaleSizeLabel.BindStatic(&FVREditorActionCallbacks::GetScaleSnapSizeText)
305 Вызывает MenuBuilder.AddMenuEntry( DynamicScaleSizeLabel, LOCTEXT("ToggleScaleSnapSizeTooltip", "Toggle Scale Snap Size"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.ScaleNum"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::OnScaleSnapSizeButtonClicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
317 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SmartSnapping", "Smart Snapping"), LOCTEXT("AlignToActorsTooltip", "Align to Actors as you transform an object"), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.AlignActors"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::ToggleAligningToActors, VRMode), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::AreAligningToActors, VRMode) ), NAME_None, EUserInterfaceActionType::ToggleButton )
331 Объявляет — TAttribute<FText> DynamicAlignSelectionLabel;
332 Вызывает DynamicAlignSelectionLabel.BindStatic(&FVREditorActionCallbacks::GetSelectingCandidateActorsText)
333 Вызывает MenuBuilder.AddMenuEntry( DynamicAlignSelectionLabel, FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.SetTargets"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::ToggleSelectingCandidateActors, VRMode), FCanExecuteAction::CreateStatic(&FVREditorActionCallbacks::CanSelectCandidateActors, VRMode) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
346 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1145128"></a>

## UVRRadialMenuHandler::GizmoMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 349 · function

```
void UVRRadialMenuHandler::GizmoMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 349–433

```
351 Вызывает MenuBuilder.BeginSection("Gizmo")
353 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LocalSpace", "Local Space"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.LocalSpace"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetCoordinateSystem, VRMode, ECoordSystem::COORD_Local), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveCoordinateSystem, VRMode, ECoordSystem::COORD_Local) ), NAME_None, EUserInterfaceActionType::ToggleButton )
366 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("WorldSpace", "World Space"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.WorldSpace"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetCoordinateSystem, VRMode, ECoordSystem::COORD_World), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveCoordinateSystem, VRMode, ECoordSystem::COORD_World) ), NAME_None, EUserInterfaceActionType::ToggleButton )
379 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Universal", "Universal"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Universal"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetGizmoMode, VRMode, EGizmoHandleTypes::All), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveGizmoMode, VRMode, EGizmoHandleTypes::All) ), NAME_None, EUserInterfaceActionType::ToggleButton )
392 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Translate", "Translate"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Translate"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetGizmoMode, VRMode, EGizmoHandleTypes::Translate), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveGizmoMode, VRMode, EGizmoHandleTypes::Translate) ), NAME_None, EUserInterfaceActionType::ToggleButton )
405 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Rotate", "Rotate"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Rotate"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetGizmoMode, VRMode, EGizmoHandleTypes::Rotate), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveGizmoMode, VRMode, EGizmoHandleTypes::Rotate) ), NAME_None, EUserInterfaceActionType::ToggleButton )
418 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Scale", "Scale"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Scale"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::SetGizmoMode, VRMode, EGizmoHandleTypes::Scale), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction), FGetActionCheckState::CreateStatic(&FVREditorActionCallbacks::IsActiveGizmoMode, VRMode, EGizmoHandleTypes::Scale) ), NAME_None, EUserInterfaceActionType::ToggleButton )
432 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1145129"></a>

## UVRRadialMenuHandler::EditMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 435 · function

```
void UVRRadialMenuHandler::EditMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 435–513

```
437 Вызывает MenuBuilder.BeginSection("Edit")
440 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeselectAll", "Deselect All"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.DeselectAll"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::DeselectAll), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ) )
450 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Delete", "Delete"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Delete"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("DELETE"))), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Delete_CanExecute) ) )
460 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Cut", "Cut"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Cut"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("EDIT CUT"))), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Cut_CanExecute) ) )
470 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Copy", "Copy"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Copy"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("EDIT COPY"))), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Copy_CanExecute) ) )
480 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Duplicate", "Duplicate Selected"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Duplicate"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("DUPLICATE"))), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Duplicate_CanExecute) ) )
490 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Paste", "Paste"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.Paste"), FUIAction ( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("EDIT PASTE"))), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Paste_CanExecute) ) )
501 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SnapToFloor", "Snap To Floor"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.SnapToFloor"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::OnSnapActorsToGroundClicked, VRMode), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Copy_CanExecute) ) )
512 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1145130"></a>

## UVRRadialMenuHandler::SystemMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 514 · function

```
void UVRRadialMenuHandler::SystemMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

AST · строки 514–532

```
516 Вызывает MenuBuilder.BeginSection("System")
518 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Exit", "Exit"), FText(), FSlateIcon(FVREditorStyle::GetStyleSetName(), "VREditorStyle.ExitVRMode"), FUIAction ( FExecuteAction::CreateStatic(&FVREditorActionCallbacks::ExitVRMode, VRMode), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::DefaultCanExecuteAction) ), NAME_None, EUserInterfaceActionType::Button )
531 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1145131"></a>

## UVRRadialMenuHandler::RegisterMenuGenerator

Source/Editor/VREditor/Private/UI/VRRadialMenuHandler.cpp, строка 534 · function

```
void UVRRadialMenuHandler::RegisterMenuGenerator(const FOnRadialMenuGenerated NewMenuGenerator,const bool bShouldAddToStack)
```

AST · строки 534–561

```
536 Если (bShouldAddToStack)
538   Объявляет — FOnRadialMenuGenerated LastMenuGenerated = GetCurrentMenuGenerator();
539   Если (LastMenuGenerated.IsBound())
541     Вызывает MenuStack.Push(LastMenuGenerated)
545 Записывает в OnRadialMenuGenerated значение NewMenuGenerator
546 Объявляет — UVREditorInteractor* RadialMenuInteractor = UIOwner->GetOwner().GetHandInteractor(EControllerHand::Right);
547 Если (UIOwner->IsShowingRadialMenu(RadialMenuInteractor) && NewMenuGenerator.IsBound())
549   Объявляет — const bool bForceRefresh = true;
550   Вызывает UIOwner->TryToSpawnRadialMenu(RadialMenuInteractor, bForceRefresh)
552 Иначе
554   Записывает в RadialMenuInteractor значение UIOwner->GetOwner().GetHandInteractor(EControllerHand::Left)
555   Если (UIOwner->IsShowingRadialMenu(RadialMenuInteractor) && NewMenuGenerator.IsBound())
557     Объявляет — const bool bForceRefresh = true;
558     Вызывает UIOwner->TryToSpawnRadialMenu(RadialMenuInteractor, bForceRefresh)
```

<a id="sym-1145132"></a>

## FVREditorActionCallbacks::GetTranslationSnapState

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 51 · function

```
ECheckBoxState FVREditorActionCallbacks::GetTranslationSnapState()
```

AST · строки 51–54

```
53 Возвращает GetDefault<ULevelEditorViewportSettings>()->GridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145133"></a>

## FVREditorActionCallbacks::OnTranslationSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 56 · function

```
void FVREditorActionCallbacks::OnTranslationSnapSizeButtonClicked()
```

AST · строки 56–71

```
58 Объявляет — const TArray<float>& GridSizes = GEditor->GetCurrentPositionGridArray();
59 Объявляет — const int32 CurrentGridSize = GetDefault<ULevelEditorViewportSettings>()->CurrentPosGridSize;
61 Объявляет — int32 NewGridSize = CurrentGridSize + 1;
62 Если (NewGridSize >= GridSizes.Num())
64   Записывает в NewGridSize значение 0
67 Вызывает GEditor->SetGridSize(NewGridSize)
69 Вызывает GetTranslationSnapSizeText()
```

<a id="sym-1145134"></a>

## FVREditorActionCallbacks::GetTranslationSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 73 · function

```
FText FVREditorActionCallbacks::GetTranslationSnapSizeText()
```

AST · строки 73–77

```
75 Возвращает FText::AsNumber(GEditor->GetGridSize())
```

<a id="sym-1145135"></a>

## FVREditorActionCallbacks::GetRotationSnapState

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 79 · function

```
ECheckBoxState FVREditorActionCallbacks::GetRotationSnapState()
```

AST · строки 79–82

```
81 Возвращает GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145136"></a>

## FVREditorActionCallbacks::OnRotationSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 84 · function

```
void FVREditorActionCallbacks::OnRotationSnapSizeButtonClicked()
```

AST · строки 84–98

```
86 Объявляет — const TArray<float>& GridSizes = GEditor->GetCurrentRotationGridArray();
87 Объявляет — const int32 CurrentGridSize = GetDefault<ULevelEditorViewportSettings>()->CurrentRotGridSize;
88 Объявляет — const ERotationGridMode CurrentGridMode = GetDefault<ULevelEditorViewportSettings>()->CurrentRotGridMode;
90 Объявляет — int32 NewGridSize = CurrentGridSize + 1;
91 Если (NewGridSize >= GridSizes.Num())
93   Записывает в NewGridSize значение 0
96 Вызывает GEditor->SetRotGridSize(NewGridSize, CurrentGridMode)
```

<a id="sym-1145137"></a>

## FVREditorActionCallbacks::GetRotationSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 100 · function

```
FText FVREditorActionCallbacks::GetRotationSnapSizeText()
```

AST · строки 100–103

```
102 Возвращает FText::AsNumber(GEditor->GetRotGridSize().Yaw)
```

<a id="sym-1145138"></a>

## FVREditorActionCallbacks::GetScaleSnapState

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 105 · function

```
ECheckBoxState FVREditorActionCallbacks::GetScaleSnapState()
```

AST · строки 105–108

```
107 Возвращает GetDefault<ULevelEditorViewportSettings>()->SnapScaleEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145139"></a>

## FVREditorActionCallbacks::OnScaleSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 110 · function

```
void FVREditorActionCallbacks::OnScaleSnapSizeButtonClicked()
```

AST · строки 110–126

```
112 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
113 Объявляет — const int32 NumGridSizes = ViewportSettings->ScalingGridSizes.Num();
115 Объявляет — const int32 CurrentGridSize = GetDefault<ULevelEditorViewportSettings>()->CurrentScalingGridSize;
117 Объявляет — int32 NewGridSize = CurrentGridSize + 1;
118 Если (NewGridSize >= NumGridSizes)
120   Записывает в NewGridSize значение 0
123 Вызывает GEditor->SetScaleGridSize(NewGridSize)
```

<a id="sym-1145140"></a>

## FVREditorActionCallbacks::GetScaleSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 128 · function

```
FText FVREditorActionCallbacks::GetScaleSnapSizeText()
```

AST · строки 128–131

```
130 Возвращает FText::AsNumber(GEditor->GetScaleGridSize())
```

<a id="sym-1145141"></a>

## FVREditorActionCallbacks::OnGizmoCoordinateSystemButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 133 · function

```
void FVREditorActionCallbacks::OnGizmoCoordinateSystemButtonClicked(UVREditorMode * InVRMode)
```

AST · строки 133–139

```
135 Вызывает InVRMode->GetWorldInteraction().CycleTransformGizmoCoordinateSpace()
136 Вызывает UpdateGizmoModeText(InVRMode)
137 Вызывает UpdateGizmoCoordinateSystemText(InVRMode)
```

<a id="sym-1145142"></a>

## FVREditorActionCallbacks::SetCoordinateSystem

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 141 · function

```
void FVREditorActionCallbacks::SetCoordinateSystem(UVREditorMode * InVRMode,ECoordSystem InCoordSystem)
```

AST · строки 141–148

```
143 Если (!(InVRMode->GetWorldInteraction().GetTransformGizmoCoordinateSpace() == InCoordSystem))
145   Вызывает InVRMode->GetWorldInteraction().SetTransformGizmoCoordinateSpace(InCoordSystem)
146   Вызывает UpdateGizmoCoordinateSystemText(InVRMode)
```

<a id="sym-1145143"></a>

## FVREditorActionCallbacks::IsActiveCoordinateSystem

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 150 · function

```
ECheckBoxState FVREditorActionCallbacks::IsActiveCoordinateSystem(UVREditorMode * InVRMode,ECoordSystem InCoordSystem)
```

AST · строки 150–153

```
152 Возвращает (InVRMode->GetWorldInteraction().GetTransformGizmoCoordinateSpace() == InCoordSystem) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145144"></a>

## FVREditorActionCallbacks::SetGizmoMode

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 156 · function

```
void FVREditorActionCallbacks::SetGizmoMode(UVREditorMode * InVRMode,EGizmoHandleTypes InGizmoMode)
```

AST · строки 156–163

```
158 Если (!(InVRMode->GetWorldInteraction().GetCurrentGizmoType() == InGizmoMode))
160   Вызывает InVRMode->GetWorldInteraction().SetGizmoHandleType(InGizmoMode)
161   Вызывает UpdateGizmoCoordinateSystemText(InVRMode)
```

<a id="sym-1145145"></a>

## FVREditorActionCallbacks::GetGizmoMode

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 165 · function

```
EGizmoHandleTypes FVREditorActionCallbacks::GetGizmoMode(const UVREditorMode * InVRMode)
```

AST · строки 165–168

```
167 Возвращает InVRMode->GetWorldInteraction().GetCurrentGizmoType()
```

<a id="sym-1145146"></a>

## FVREditorActionCallbacks::IsActiveGizmoMode

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 170 · function

```
ECheckBoxState FVREditorActionCallbacks::IsActiveGizmoMode(UVREditorMode * InVRMode,EGizmoHandleTypes InGizmoMode)
```

AST · строки 170–173

```
172 Возвращает (InVRMode->GetWorldInteraction().GetCurrentGizmoType() == InGizmoMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145147"></a>

## FVREditorActionCallbacks::GetGizmoCoordinateSystemText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 175 · function

```
FText FVREditorActionCallbacks::GetGizmoCoordinateSystemText()
```

AST · строки 175–178

```
177 Возвращает FVREditorActionCallbacks::GizmoCoordinateSystemText
```

<a id="sym-1145148"></a>

## FVREditorActionCallbacks::UpdateGizmoCoordinateSystemText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 180 · function

```
void FVREditorActionCallbacks::UpdateGizmoCoordinateSystemText(UVREditorMode * InVRMode)
```

AST · строки 180–184

```
182 Объявляет — const ECoordSystem CurrentCoordSystem = InVRMode->GetWorldInteraction().GetTransformGizmoCoordinateSpace();
183 Записывает в FVREditorActionCallbacks::GizmoCoordinateSystemText значение (CurrentCoordSystem == COORD_World ? LOCTEXT("WorldCoordinateSystem", "World") : LOCTEXT("LocalCoordinateSystem", "Local"))
```

<a id="sym-1145149"></a>

## FVREditorActionCallbacks::OnGizmoModeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 186 · function

```
void FVREditorActionCallbacks::OnGizmoModeButtonClicked(UVREditorMode * InVRMode)
```

AST · строки 186–193

```
188 Объявляет — const EGizmoHandleTypes CurrentGizmoMode = InVRMode->GetWorldInteraction().GetCurrentGizmoType();
189 Вызывает InVRMode->CycleTransformGizmoHandleType()
190 Вызывает UpdateGizmoModeText(InVRMode)
191 Вызывает UpdateGizmoCoordinateSystemText(InVRMode)
```

<a id="sym-1145150"></a>

## FVREditorActionCallbacks::GetGizmoModeText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 195 · function

```
FText FVREditorActionCallbacks::GetGizmoModeText()
```

AST · строки 195–198

```
197 Возвращает FVREditorActionCallbacks::GizmoModeText
```

<a id="sym-1145151"></a>

## FVREditorActionCallbacks::UpdateGizmoModeText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 200 · function

```
void FVREditorActionCallbacks::UpdateGizmoModeText(UVREditorMode * InVRMode)
```

AST · строки 200–228

```
202 Объявляет — const EGizmoHandleTypes CurrentGizmoType = InVRMode->GetWorldInteraction().GetCurrentGizmoType();
203 Объявляет — FText GizmoTypeText;
204 Выбор ветви — switch (CurrentGizmoType)
206   Ветка EGizmoHandleTypes::All
207     Записывает в GizmoTypeText значение LOCTEXT("AllGizmoType", "Universal")
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EGizmoHandleTypes::Translate
211     Записывает в GizmoTypeText значение LOCTEXT("TranslateGizmoType", "Translate")
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EGizmoHandleTypes::Rotate
215     Записывает в GizmoTypeText значение LOCTEXT("RotationGizmoType", "Rotate")
216     Выходит из ближайшего цикла или switch — break;
218   Ветка EGizmoHandleTypes::Scale
219     Записывает в GizmoTypeText значение LOCTEXT("ScaleGizmoType", "Scale")
220     Выходит из ближайшего цикла или switch — break;
222   Ветка default
223     Вызывает check(0)
224     Выходит из ближайшего цикла или switch — break;
227 Записывает в FVREditorActionCallbacks::GizmoModeText значение GizmoTypeText
```

<a id="sym-1145152"></a>

## FVREditorActionCallbacks::OnUIToggleButtonClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 230 · function

```
void FVREditorActionCallbacks::OnUIToggleButtonClicked(UVREditorMode * InVRMode,VREditorPanelID PanelToToggle)
```

AST · строки 230–233

```
232 Вызывает InVRMode->GetUISystem().TogglePanelVisibility(PanelToToggle)
```

<a id="sym-1145153"></a>

## FVREditorActionCallbacks::GetUIToggledState

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 235 · function

```
ECheckBoxState FVREditorActionCallbacks::GetUIToggledState(UVREditorMode * InVRMode,VREditorPanelID PanelToCheck)
```

AST · строки 235–238

```
237 Возвращает InVRMode->GetUISystem().IsShowingEditorUIPanel(PanelToCheck) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145154"></a>

## FVREditorActionCallbacks::OnSnapActorsToGroundClicked

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 240 · function

```
void FVREditorActionCallbacks::OnSnapActorsToGroundClicked(UVREditorMode * InVRMode)
```

Передаёт управление InVRMode->SnapSelectedActorsToGround без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает InVRMode->SnapSelectedActorsToGround()
```

<a id="sym-1145155"></a>

## FVREditorActionCallbacks::SimulateCharacterEntry

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 245 · function

```
void FVREditorActionCallbacks::SimulateCharacterEntry(const FString InChar)
```

AST · строки 245–256

```
248 Цикл — for (int32 CharIndex = 0; CharIndex < InChar.Len(); CharIndex++)
250   Объявляет — TCHAR CharKey = InChar[CharIndex];
251   Объявляет — const bool bRepeat = false;
252   Объявляет — FCharacterEvent CharacterEvent(CharKey, FModifierKeysState(), 0, bRepeat);
253   Вызывает FSlateApplication::Get().ProcessKeyCharEvent(CharacterEvent)
```

<a id="sym-1145156"></a>

## FVREditorActionCallbacks::SimulateBackspace

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 258 · function

```
void FVREditorActionCallbacks::SimulateBackspace()
```

AST · строки 258–264

```
261 Объявляет — FString BackspaceString = FString(TEXT("\b"));
262 Объявляет — bool bRepeat = false;
263 Вызывает SimulateCharacterEntry(BackspaceString)
```

<a id="sym-1145157"></a>

## FVREditorActionCallbacks::SimulateKeyDown

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 266 · function

```
void FVREditorActionCallbacks::SimulateKeyDown(const FKey Key,const bool bRepeat)
```

AST · строки 266–283

```
268 Объявляет — const uint32* KeyCodePtr;
269 Объявляет — const uint32* CharCodePtr;
270 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
272 Объявляет — uint32 KeyCode = KeyCodePtr ? *KeyCodePtr : 0;
273 Объявляет — uint32 CharCode = CharCodePtr ? *CharCodePtr : 0;
275 Объявляет — FKeyEvent KeyEvent( Key, FModifierKeysState(), 0, bRepeat, KeyCode, CharCode );
276 Объявляет — bool DownResult = FSlateApplication::Get().ProcessKeyDownEvent( KeyEvent );
278 Если (CharCodePtr)
280   Объявляет — FCharacterEvent CharacterEvent( (TCHAR)CharCode, FModifierKeysState(), 0, bRepeat );
281   Вызывает FSlateApplication::Get().ProcessKeyCharEvent( CharacterEvent )
```

<a id="sym-1145158"></a>

## FVREditorActionCallbacks::SimulateKeyUp

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 285 · function

```
void FVREditorActionCallbacks::SimulateKeyUp(const FKey Key)
```

AST · строки 285–296

```
287 Объявляет — const uint32* KeyCodePtr;
288 Объявляет — const uint32* CharCodePtr;
289 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
291 Объявляет — uint32 KeyCode = KeyCodePtr ? *KeyCodePtr : 0;
292 Объявляет — uint32 CharCode = CharCodePtr ? *CharCodePtr : 0;
294 Объявляет — FKeyEvent KeyEvent( Key, FModifierKeysState(), 0, false, KeyCode, CharCode );
295 Вызывает FSlateApplication::Get().ProcessKeyUpEvent( KeyEvent )
```

<a id="sym-1145159"></a>

## FVREditorActionCallbacks::CreateNewSequence

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 298 · function

```
void FVREditorActionCallbacks::CreateNewSequence(UVREditorMode * InVRMode)
```

AST · строки 298–342

```
301 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
303 Объявляет — UObject* NewAsset = nullptr;
306 Цикл — for (TObjectIterator<UClass> It; It; ++It)
308   Объявляет — UClass* CurrentClass = *It;
309   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
311     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
312     Если (Factory->CanCreateNew() && Factory->ImportPriority >= 0 && Factory->SupportedClass == ULevelSequence::StaticClass())
314       Объявляет — FString NewPackageName;
315       Объявляет — FString NewAssetName;
317       Вызывает AssetTools.CreateUniqueAssetName(TEXT("/Game/Cinematics/Sequences/VRSequence"), TEXT("001"), NewPackageName, NewAssetName)
318       Записывает в NewAsset значение AssetTools.CreateAsset(NewAssetName, TEXT("/Game/Cinematics/Sequences"), ULevelSequence::StaticClass(), Factory)
319       Выходит из ближайшего цикла или switch — break;
324 Если (!NewAsset)
326   Завершает вызов без значения
330 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(ALevelSequenceActor::StaticClass());
331 Если (!ensure(ActorFactory))
333   Завершает вызов без значения
336 Объявляет — ALevelSequenceActor* NewActor = CastChecked<ALevelSequenceActor>(GEditor->UseActorFactory(ActorFactory, FAssetData(NewAsset), &FTransform::Identity));
338 Вызывает InVRMode->GetUISystem().SequencerOpenendFromRadialMenu(true)
341 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
```

<a id="sym-1145160"></a>

## FVREditorActionCallbacks::CloseSequencer

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 344 · function

```
void FVREditorActionCallbacks::CloseSequencer(UMovieSceneSequence * OpenSequence)
```

AST · строки 344–351

```
346 Объявляет — IAssetEditorInstance* SequencerEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(OpenSequence, false);
347 Если (SequencerEditor != nullptr)
349   Вызывает SequencerEditor->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-1145161"></a>

## FVREditorActionCallbacks::PlaySequenceAtRate

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 353 · function

```
void FVREditorActionCallbacks::PlaySequenceAtRate(UVREditorMode * InVRMode,float Rate)
```

AST · строки 353–361

```
355 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
356 Если (CurrentSequencer != nullptr)
358   Вызывает CurrentSequencer->SetPlaybackSpeed(Rate)
359   Вызывает CurrentSequencer->OnPlay(false)
```

<a id="sym-1145162"></a>

## FVREditorActionCallbacks::PauseSequencePlayback

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 363 · function

```
void FVREditorActionCallbacks::PauseSequencePlayback(UVREditorMode * InVRMode)
```

AST · строки 363–371

```
365 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
366 Если (CurrentSequencer != nullptr)
368   Вызывает CurrentSequencer->SetPlaybackSpeed(1.0f)
369   Вызывает CurrentSequencer->Pause()
```

<a id="sym-1145163"></a>

## FVREditorActionCallbacks::PlayFromBeginning

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 373 · function

```
void FVREditorActionCallbacks::PlayFromBeginning(UVREditorMode * InVRMode)
```

AST · строки 373–382

```
375 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
376 Если (CurrentSequencer != nullptr)
378   Вызывает CurrentSequencer->SetLocalTime(0)
379   Вызывает CurrentSequencer->SetPlaybackSpeed(1.f)
380   Вызывает CurrentSequencer->OnPlay(false)
```

<a id="sym-1145164"></a>

## FVREditorActionCallbacks::ToggleLooping

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 384 · function

```
void FVREditorActionCallbacks::ToggleLooping(UVREditorMode * InVRMode)
```

AST · строки 384–404

```
386 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
388 Если (CurrentSequencer != nullptr)
390   Объявляет — ESequencerLoopMode LoopMode = CurrentSequencer->GetSequencerSettings()->GetLoopMode();
391   Если (LoopMode == ESequencerLoopMode::SLM_NoLoop)
393     Вызывает CurrentSequencer->GetSequencerSettings()->SetLoopMode(ESequencerLoopMode::SLM_Loop)
395   Иначе
395     Если (LoopMode == ESequencerLoopMode::SLM_Loop && !CurrentSequencer->GetSelectionRange().IsEmpty())
397       Вызывает CurrentSequencer->GetSequencerSettings()->SetLoopMode(ESequencerLoopMode::SLM_LoopSelectionRange)
399     Иначе
399       Если (LoopMode == ESequencerLoopMode::SLM_LoopSelectionRange || CurrentSequencer->GetSelectionRange().IsEmpty())
401         Вызывает CurrentSequencer->GetSequencerSettings()->SetLoopMode(ESequencerLoopMode::SLM_NoLoop)
```

<a id="sym-1145165"></a>

## FVREditorActionCallbacks::GetSequencerLoopingText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 406 · function

```
FText FVREditorActionCallbacks::GetSequencerLoopingText()
```

AST · строки 406–409

```
408 Возвращает FVREditorActionCallbacks::SequencerLoopText
```

<a id="sym-1145166"></a>

## FVREditorActionCallbacks::UpdateSequencerLoopingText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 411 · function

```
void FVREditorActionCallbacks::UpdateSequencerLoopingText(UVREditorMode * InVRMode)
```

AST · строки 411–439

```
413 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
414 Если (CurrentSequencer != nullptr)
416   Объявляет — const ESequencerLoopMode CurrentLoopingType = CurrentSequencer->GetSequencerSettings()->GetLoopMode();
417   Объявляет — FText LoopText;
418   Выбор ветви — switch (CurrentLoopingType)
420     Ветка ESequencerLoopMode::SLM_NoLoop
421       Записывает в LoopText значение LOCTEXT("NoLooping", "No Looping")
422       Выходит из ближайшего цикла или switch — break;
424     Ветка ESequencerLoopMode::SLM_Loop
425       Записывает в LoopText значение LOCTEXT("LoopAll", "Loop All")
426       Выходит из ближайшего цикла или switch — break;
428     Ветка ESequencerLoopMode::SLM_LoopSelectionRange
429       Записывает в LoopText значение LOCTEXT("LoopRange", "Loop Range")
430       Выходит из ближайшего цикла или switch — break;
432     Ветка default
433       Вызывает check(0)
434       Выходит из ближайшего цикла или switch — break;
437   Записывает в FVREditorActionCallbacks::SequencerLoopText значение LoopText
```

<a id="sym-1145167"></a>

## FVREditorActionCallbacks::SetSelectionRangeStart

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 441 · function

```
void FVREditorActionCallbacks::SetSelectionRangeStart(UVREditorMode * InVRMode)
```

AST · строки 441–448

```
443 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
444 Если (CurrentSequencer != nullptr)
446   Вызывает CurrentSequencer->SetSelectionRangeStart(CurrentSequencer->GetLocalTime().Time)
```

<a id="sym-1145168"></a>

## FVREditorActionCallbacks::SetSelectionRangeEnd

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 450 · function

```
void FVREditorActionCallbacks::SetSelectionRangeEnd(UVREditorMode * InVRMode)
```

AST · строки 450–457

```
452 Объявляет — ISequencer* CurrentSequencer = InVRMode->GetCurrentSequencer();
453 Если (CurrentSequencer != nullptr)
455   Вызывает CurrentSequencer->SetSelectionRangeEnd(CurrentSequencer->GetLocalTime().Time)
```

<a id="sym-1145169"></a>

## FVREditorActionCallbacks::ToggleSequencerScrubbing

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 459 · function

```
void FVREditorActionCallbacks::ToggleSequencerScrubbing(UVREditorMode * InVRMode,UVREditorInteractor * InController)
```

AST · строки 459–466

```
461 Вызывает InController->ToggleSequencerScrubbingMode()
462 Если (!InController->IsScrubbingSequencer())
464   Вызывает PauseSequencePlayback(InVRMode)
```

<a id="sym-1145170"></a>

## FVREditorActionCallbacks::GetSequencerScrubState

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 468 · function

```
ECheckBoxState FVREditorActionCallbacks::GetSequencerScrubState(UVREditorInteractor * InController)
```

AST · строки 468–471

```
470 Возвращает InController->IsScrubbingSequencer() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145171"></a>

## FVREditorActionCallbacks::ToggleAligningToActors

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 473 · function

```
void FVREditorActionCallbacks::ToggleAligningToActors(UVREditorMode * InVRMode)
```

AST · строки 473–488

```
475 Если (InVRMode->GetWorldInteraction().AreAligningToActors())
478   Если (InVRMode->GetWorldInteraction().HasCandidatesSelected())
480     Вызывает ToggleSelectingCandidateActors(InVRMode)
482   Вызывает GUnrealEd->Exec(InVRMode->GetWorld(), TEXT("VI.ActorSnap 0"))
484 Иначе
486   Вызывает GUnrealEd->Exec(InVRMode->GetWorld(), TEXT("VI.ActorSnap 1"))
```

<a id="sym-1145172"></a>

## FVREditorActionCallbacks::AreAligningToActors

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 490 · function

```
ECheckBoxState FVREditorActionCallbacks::AreAligningToActors(UVREditorMode * InVRMode)
```

AST · строки 490–493

```
492 Возвращает InVRMode->GetWorldInteraction().AreAligningToActors() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145173"></a>

## FVREditorActionCallbacks::ToggleSelectingCandidateActors

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 495 · function

```
void FVREditorActionCallbacks::ToggleSelectingCandidateActors(UVREditorMode * InVRMode)
```

AST · строки 495–499

```
497 Вызывает InVRMode->GetWorldInteraction().SetSelectionAsCandidates()
498 Вызывает UpdateSelectingCandidateActorsText(InVRMode)
```

<a id="sym-1145174"></a>

## FVREditorActionCallbacks::CanSelectCandidateActors

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 501 · function

```
bool FVREditorActionCallbacks::CanSelectCandidateActors(UVREditorMode * InVRMode)
```

AST · строки 501–504

```
503 Возвращает InVRMode->GetWorldInteraction().AreAligningToActors()
```

<a id="sym-1145175"></a>

## FVREditorActionCallbacks::GetSelectingCandidateActorsText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 506 · function

```
FText FVREditorActionCallbacks::GetSelectingCandidateActorsText()
```

AST · строки 506–509

```
508 Возвращает FVREditorActionCallbacks::SelectingCandidateActorsText
```

<a id="sym-1145176"></a>

## FVREditorActionCallbacks::UpdateSelectingCandidateActorsText

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 511 · function

```
void FVREditorActionCallbacks::UpdateSelectingCandidateActorsText(UVREditorMode * InVRMode)
```

AST · строки 511–521

```
513 Если (InVRMode->GetWorldInteraction().HasCandidatesSelected())
515   Записывает в FVREditorActionCallbacks::SelectingCandidateActorsText значение LOCTEXT("ResetCandidates", "Reset Targets")
517 Иначе
519   Записывает в FVREditorActionCallbacks::SelectingCandidateActorsText значение LOCTEXT("SetCandidates", "Set Targets")
```

<a id="sym-1145177"></a>

## FVREditorActionCallbacks::ChangeEditorModes

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 523 · function

```
void FVREditorActionCallbacks::ChangeEditorModes(FEditorModeID InMode)
```

AST · строки 523–528

```
527 Вызывает GLevelEditorModeTools().ActivateMode(InMode)
```

<a id="sym-1145178"></a>

## FVREditorActionCallbacks::EditorModeActive

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 530 · function

```
ECheckBoxState FVREditorActionCallbacks::EditorModeActive(FEditorModeID InMode)
```

AST · строки 530–533

```
532 Возвращает GLevelEditorModeTools().IsModeActive(InMode) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145179"></a>

## FVREditorActionCallbacks::DeselectAll

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 535 · function

```
void FVREditorActionCallbacks::DeselectAll()
```

AST · строки 535–540

```
537 Вызывает GEditor->SelectNone(true, true, false)
538 Вызывает GEditor->GetSelectedActors()->DeselectAll()
539 Вызывает GEditor->GetSelectedObjects()->DeselectAll()
```

<a id="sym-1145180"></a>

## FVREditorActionCallbacks::ExitVRMode

Source/Editor/VREditor/Private/VREditorActions.cpp, строка 542 · function

```
void FVREditorActionCallbacks::ExitVRMode(UVREditorMode * InVRMode)
```

Передаёт управление InVRMode->StartExitingVRMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает InVRMode->StartExitingVRMode()
```

<a id="sym-1145181"></a>

## FVREditorActionCallbacks::GetTranslationSnapState

Source/Editor/VREditor/Private/VREditorActions.h, строка 26 · prototype

```
ECheckBoxState FVREditorActionCallbacks::GetTranslationSnapState()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145132)

Комментарий исходника

```
Returns the checked state of the translation snap enable/disable button
```

<a id="sym-1145182"></a>

## FVREditorActionCallbacks::OnTranslationSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 29 · prototype

```
void FVREditorActionCallbacks::OnTranslationSnapSizeButtonClicked()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145133)

Комментарий исходника

```
Rotates through the available translation snap sizes
```

<a id="sym-1145183"></a>

## FVREditorActionCallbacks::GetTranslationSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.h, строка 32 · prototype

```
FText FVREditorActionCallbacks::GetTranslationSnapSizeText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145134)

Комментарий исходника

```
Returns the translation snap size as text to use as the button display text
```

<a id="sym-1145184"></a>

## FVREditorActionCallbacks::GetRotationSnapState

Source/Editor/VREditor/Private/VREditorActions.h, строка 35 · prototype

```
ECheckBoxState FVREditorActionCallbacks::GetRotationSnapState()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145135)

Комментарий исходника

```
Returns the checked state of the rotation snap enable/disable button
```

<a id="sym-1145185"></a>

## FVREditorActionCallbacks::OnRotationSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 38 · prototype

```
void FVREditorActionCallbacks::OnRotationSnapSizeButtonClicked()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145136)

Комментарий исходника

```
Rotates through the available rotation snap sizes
```

<a id="sym-1145186"></a>

## FVREditorActionCallbacks::GetRotationSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.h, строка 41 · prototype

```
FText FVREditorActionCallbacks::GetRotationSnapSizeText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145137)

Комментарий исходника

```
Returns the rotation snap size as text to use as the button display text
```

<a id="sym-1145187"></a>

## FVREditorActionCallbacks::GetScaleSnapState

Source/Editor/VREditor/Private/VREditorActions.h, строка 44 · prototype

```
ECheckBoxState FVREditorActionCallbacks::GetScaleSnapState()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145138)

Комментарий исходника

```
Returns the checked state of the scale snap enable/disable button
```

<a id="sym-1145188"></a>

## FVREditorActionCallbacks::OnScaleSnapSizeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 47 · prototype

```
void FVREditorActionCallbacks::OnScaleSnapSizeButtonClicked()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145139)

Комментарий исходника

```
Rotates through the available scale snap sizes
```

<a id="sym-1145189"></a>

## FVREditorActionCallbacks::GetScaleSnapSizeText

Source/Editor/VREditor/Private/VREditorActions.h, строка 50 · prototype

```
FText FVREditorActionCallbacks::GetScaleSnapSizeText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145140)

Комментарий исходника

```
Returns the scale snap size as text to use as the button display text
```

<a id="sym-1145190"></a>

## FVREditorActionCallbacks::OnGizmoCoordinateSystemButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 56 · prototype

```
void FVREditorActionCallbacks::OnGizmoCoordinateSystemButtonClicked(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145141)

Комментарий исходника

```
Toggles the gizmo coordinate system between local and world space
@param InVRMode Currently active VRMode
```

<a id="sym-1145191"></a>

## FVREditorActionCallbacks::SetCoordinateSystem

Source/Editor/VREditor/Private/VREditorActions.h, строка 58 · prototype

```
void FVREditorActionCallbacks::SetCoordinateSystem(UVREditorMode * InVRMode,ECoordSystem InCoordSystem)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145142)

<a id="sym-1145192"></a>

## FVREditorActionCallbacks::IsActiveCoordinateSystem

Source/Editor/VREditor/Private/VREditorActions.h, строка 60 · prototype

```
ECheckBoxState FVREditorActionCallbacks::IsActiveCoordinateSystem(UVREditorMode * InVRMode,ECoordSystem InCoordSystem)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145143)

<a id="sym-1145193"></a>

## FVREditorActionCallbacks::GetGizmoCoordinateSystemText

Source/Editor/VREditor/Private/VREditorActions.h, строка 63 · prototype

```
FText FVREditorActionCallbacks::GetGizmoCoordinateSystemText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145147)

Комментарий исходника

```
Returns the gizmo coordinate system as text to use as the button display text
```

<a id="sym-1145194"></a>

## FVREditorActionCallbacks::UpdateGizmoCoordinateSystemText

Source/Editor/VREditor/Private/VREditorActions.h, строка 69 · prototype

```
void FVREditorActionCallbacks::UpdateGizmoCoordinateSystemText(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145148)

Комментарий исходника

```
Updates the gizmo coordinate system text if the coordinate system or gizmo type is changed
@param InVRMode Currently active VRMode
```

<a id="sym-1145195"></a>

## FVREditorActionCallbacks::OnGizmoModeButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 75 · prototype

```
void FVREditorActionCallbacks::OnGizmoModeButtonClicked(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145149)

Комментарий исходника

```
Rotates the gizmo type through universal, translate, rotate, and scale
@param InVRMode Currently active VRMode
```

<a id="sym-1145196"></a>

## FVREditorActionCallbacks::SetGizmoMode

Source/Editor/VREditor/Private/VREditorActions.h, строка 77 · prototype

```
void FVREditorActionCallbacks::SetGizmoMode(UVREditorMode * InVRMode,EGizmoHandleTypes InGizmoMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145144)

<a id="sym-1145197"></a>

## FVREditorActionCallbacks::GetGizmoMode

Source/Editor/VREditor/Private/VREditorActions.h, строка 79 · prototype

```
EGizmoHandleTypes FVREditorActionCallbacks::GetGizmoMode(const UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145145)

<a id="sym-1145198"></a>

## FVREditorActionCallbacks::IsActiveGizmoMode

Source/Editor/VREditor/Private/VREditorActions.h, строка 81 · prototype

```
ECheckBoxState FVREditorActionCallbacks::IsActiveGizmoMode(UVREditorMode * InVRMode,EGizmoHandleTypes InGizmoMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145146)

<a id="sym-1145199"></a>

## FVREditorActionCallbacks::GetGizmoModeText

Source/Editor/VREditor/Private/VREditorActions.h, строка 84 · prototype

```
FText FVREditorActionCallbacks::GetGizmoModeText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145150)

Комментарий исходника

```
Returns the gizmo type as text to use as the button display text
```

<a id="sym-1145200"></a>

## FVREditorActionCallbacks::UpdateGizmoModeText

Source/Editor/VREditor/Private/VREditorActions.h, строка 90 · prototype

```
void FVREditorActionCallbacks::UpdateGizmoModeText(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145151)

Комментарий исходника

```
Updates the gizmo coordinate type text if the coordinate system or gizmo type is changed
@param InVRMode Currently active VRMode
```

<a id="sym-1145201"></a>

## FVREditorActionCallbacks::OnUIToggleButtonClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 97 · prototype

```
void FVREditorActionCallbacks::OnUIToggleButtonClicked(UVREditorMode * InVRMode,VREditorPanelID PanelToToggle)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145152)

Комментарий исходника

```
Toggles a VR UI panel's state between visible and invisible
@param InVRMode Currently active VRMode
@param PanelToToggle UI panel to change the state of
```

<a id="sym-1145202"></a>

## FVREditorActionCallbacks::GetUIToggledState

Source/Editor/VREditor/Private/VREditorActions.h, строка 104 · prototype

```
ECheckBoxState FVREditorActionCallbacks::GetUIToggledState(UVREditorMode * InVRMode,VREditorPanelID PanelToCheck)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145153)

Комментарий исходника

```
Returns a VR UI panel's visibility - used for check boxes on the menu button
@param InVRMode Currently active VRMode
@param PanelToToggle UI panel to read the state of
```

<a id="sym-1145203"></a>

## FVREditorActionCallbacks::OnSnapActorsToGroundClicked

Source/Editor/VREditor/Private/VREditorActions.h, строка 110 · prototype

```
void FVREditorActionCallbacks::OnSnapActorsToGroundClicked(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145154)

Комментарий исходника

```
Snaps currently selected Actors to the ground
@param InVRMode Currently active VRMode
```

<a id="sym-1145204"></a>

## FVREditorActionCallbacks::SimulateCharacterEntry

Source/Editor/VREditor/Private/VREditorActions.h, строка 116 · prototype

```
void FVREditorActionCallbacks::SimulateCharacterEntry(const FString InChar)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145155)

Комментарий исходника

```
Simulates the user entering characters with a keyboard for data entry
@param InChar String of characters to enter
```

<a id="sym-1145205"></a>

## FVREditorActionCallbacks::SimulateBackspace

Source/Editor/VREditor/Private/VREditorActions.h, строка 119 · prototype

```
void FVREditorActionCallbacks::SimulateBackspace()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145156)

Комментарий исходника

```
Send a backspace event. Slate editable text fields handle backspace as a TCHAR(8) character entry
```

<a id="sym-1145206"></a>

## FVREditorActionCallbacks::SimulateKeyDown

Source/Editor/VREditor/Private/VREditorActions.h, строка 126 · prototype

```
void FVREditorActionCallbacks::SimulateKeyDown(const FKey Key,const bool bRepeat)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145157)

Комментарий исходника

```
Simulates the user pressing a key down
@param Key Key to press
@param bRepeat Whether or not to repeat
```

<a id="sym-1145207"></a>

## FVREditorActionCallbacks::SimulateKeyUp

Source/Editor/VREditor/Private/VREditorActions.h, строка 132 · prototype

```
void FVREditorActionCallbacks::SimulateKeyUp(const FKey Key)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145158)

Комментарий исходника

```
Simulates the user releasing a key
@param Key Key to release
```

<a id="sym-1145208"></a>

## FVREditorActionCallbacks::CreateNewSequence

Source/Editor/VREditor/Private/VREditorActions.h, строка 135 · prototype

```
void FVREditorActionCallbacks::CreateNewSequence(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145159)

Комментарий исходника

```
Create a new level sequence with an auto-generated name
```

<a id="sym-1145209"></a>

## FVREditorActionCallbacks::CloseSequencer

Source/Editor/VREditor/Private/VREditorActions.h, строка 138 · prototype

```
void FVREditorActionCallbacks::CloseSequencer(class UMovieSceneSequence * OpenSequence)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145160)

Комментарий исходника

```
Close the sequencer instance
```

<a id="sym-1145210"></a>

## FVREditorActionCallbacks::PlaySequenceAtRate

Source/Editor/VREditor/Private/VREditorActions.h, строка 141 · prototype

```
void FVREditorActionCallbacks::PlaySequenceAtRate(UVREditorMode * InVRMode,float Rate)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145161)

Комментарий исходника

```
Plays the current sequence at a specified rate
```

<a id="sym-1145211"></a>

## FVREditorActionCallbacks::PauseSequencePlayback

Source/Editor/VREditor/Private/VREditorActions.h, строка 144 · prototype

```
void FVREditorActionCallbacks::PauseSequencePlayback(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145162)

Комментарий исходника

```
Pauses sequence playback
```

<a id="sym-1145212"></a>

## FVREditorActionCallbacks::PlayFromBeginning

Source/Editor/VREditor/Private/VREditorActions.h, строка 147 · prototype

```
void FVREditorActionCallbacks::PlayFromBeginning(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145163)

Комментарий исходника

```
Plays at a rate of 1.0 from the local start of the sequence
```

<a id="sym-1145213"></a>

## FVREditorActionCallbacks::ToggleLooping

Source/Editor/VREditor/Private/VREditorActions.h, строка 150 · prototype

```
void FVREditorActionCallbacks::ToggleLooping(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145164)

Комментарий исходника

```
Toggles looping the sequence
```

<a id="sym-1145214"></a>

## FVREditorActionCallbacks::GetSequencerLoopingText

Source/Editor/VREditor/Private/VREditorActions.h, строка 153 · prototype

```
FText FVREditorActionCallbacks::GetSequencerLoopingText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145165)

Комментарий исходника

```
The type of looping for the current sequence
```

<a id="sym-1145215"></a>

## FVREditorActionCallbacks::UpdateSequencerLoopingText

Source/Editor/VREditor/Private/VREditorActions.h, строка 156 · prototype

```
void FVREditorActionCallbacks::UpdateSequencerLoopingText(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145166)

Комментарий исходника

```
Updates the sequencer toggling display
```

<a id="sym-1145216"></a>

## FVREditorActionCallbacks::SetSelectionRangeStart

Source/Editor/VREditor/Private/VREditorActions.h, строка 159 · prototype

```
void FVREditorActionCallbacks::SetSelectionRangeStart(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145167)

Комментарий исходника

```
Sets the current sequence's selection range start to the current time
```

<a id="sym-1145217"></a>

## FVREditorActionCallbacks::SetSelectionRangeEnd

Source/Editor/VREditor/Private/VREditorActions.h, строка 162 · prototype

```
void FVREditorActionCallbacks::SetSelectionRangeEnd(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145168)

Комментарий исходника

```
Sets the current sequence's selection range end to the current time
```

<a id="sym-1145218"></a>

## FVREditorActionCallbacks::ToggleSequencerScrubbing

Source/Editor/VREditor/Private/VREditorActions.h, строка 164 · prototype

```
void FVREditorActionCallbacks::ToggleSequencerScrubbing(UVREditorMode * InVRMode,UVREditorInteractor * InController)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145169)

<a id="sym-1145219"></a>

## FVREditorActionCallbacks::GetSequencerScrubState

Source/Editor/VREditor/Private/VREditorActions.h, строка 166 · prototype

```
ECheckBoxState FVREditorActionCallbacks::GetSequencerScrubState(UVREditorInteractor * InController)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145170)

<a id="sym-1145220"></a>

## FVREditorActionCallbacks::ToggleAligningToActors

Source/Editor/VREditor/Private/VREditorActions.h, строка 169 · prototype

```
void FVREditorActionCallbacks::ToggleAligningToActors(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145171)

Комментарий исходника

```
Toggles whether or not the world interaction method should align transformables to actors in the scene
```

<a id="sym-1145221"></a>

## FVREditorActionCallbacks::AreAligningToActors

Source/Editor/VREditor/Private/VREditorActions.h, строка 172 · prototype

```
ECheckBoxState FVREditorActionCallbacks::AreAligningToActors(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145172)

Комментарий исходника

```
True if the world interaction method is currently aligning transformables to actors in the scene
```

<a id="sym-1145222"></a>

## FVREditorActionCallbacks::ToggleSelectingCandidateActors

Source/Editor/VREditor/Private/VREditorActions.h, строка 175 · prototype

```
void FVREditorActionCallbacks::ToggleSelectingCandidateActors(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145173)

Комментарий исходника

```
Either selects or deselects alignment candidates
```

<a id="sym-1145223"></a>

## FVREditorActionCallbacks::CanSelectCandidateActors

Source/Editor/VREditor/Private/VREditorActions.h, строка 178 · prototype

```
bool FVREditorActionCallbacks::CanSelectCandidateActors(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145174)

Комментарий исходника

```
Can only select candidate actors if actor alignment is active
```

<a id="sym-1145224"></a>

## FVREditorActionCallbacks::GetSelectingCandidateActorsText

Source/Editor/VREditor/Private/VREditorActions.h, строка 181 · prototype

```
FText FVREditorActionCallbacks::GetSelectingCandidateActorsText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145175)

Комментарий исходника

```
Dynamic label for the alignment candidate button
```

<a id="sym-1145225"></a>

## FVREditorActionCallbacks::UpdateSelectingCandidateActorsText

Source/Editor/VREditor/Private/VREditorActions.h, строка 184 · prototype

```
void FVREditorActionCallbacks::UpdateSelectingCandidateActorsText(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145176)

Комментарий исходника

```
Updates the alignment candidate label based on the current aligning state
```

<a id="sym-1145226"></a>

## FVREditorActionCallbacks::ChangeEditorModes

Source/Editor/VREditor/Private/VREditorActions.h, строка 187 · prototype

```
void FVREditorActionCallbacks::ChangeEditorModes(FEditorModeID InMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145177)

Комментарий исходника

```
Changes the editor mode to the given ID
```

<a id="sym-1145227"></a>

## FVREditorActionCallbacks::EditorModeActive

Source/Editor/VREditor/Private/VREditorActions.h, строка 190 · prototype

```
ECheckBoxState FVREditorActionCallbacks::EditorModeActive(FEditorModeID InMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145178)

Комментарий исходника

```
Checks whether the editor mode for the given ID is active
```

<a id="sym-1145228"></a>

## FVREditorActionCallbacks::DeselectAll

Source/Editor/VREditor/Private/VREditorActions.h, строка 193 · prototype

```
void FVREditorActionCallbacks::DeselectAll()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145179)

Комментарий исходника

```
Deselects everything currently selected
```

<a id="sym-1145229"></a>

## FVREditorActionCallbacks::ExitVRMode

Source/Editor/VREditor/Private/VREditorActions.h, строка 196 · prototype

```
void FVREditorActionCallbacks::ExitVRMode(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145180)

Комментарий исходника

```
Exit the VR mode
```

<a id="sym-1145230"></a>

## AVREditorAvatarActor::AVREditorAvatarActor

Source/Editor/VREditor/Private/VREditorAvatarActor.cpp, строка 50 · function

```
AVREditorAvatarActor::AVREditorAvatarActor()
```

AST · строки 50–79

```
50 Инициализирует — : Super(), HeadMeshComponent(nullptr), WorldMovementGridMeshComponent(nullptr), WorldMovementGridMID(nullptr), WorldMovementGridOpacity( 0.0f ), bIsDrawingWorldMovementPostProcess( false ), WorldMovementPostProcessMaterial(nullptr), ScaleProgressMeshComponent(nullptr), CurrentScaleProgressMeshComponent(nullptr), UserScaleIndicatorText(nullptr), FixedUserScaleMID(nullptr), TranslucentFixedUserScaleMID(nullptr), CurrentUserScaleMID(nullptr), TranslucentCurrentUserScaleMID(nullptr), PostProcessComponent(nullptr), VRMode( nullptr )
68 Если (UNLIKELY(IsRunningDedicatedServer()) || HasAnyFlags(RF_ClassDefaultObject))
70   Завершает вызов без значения
75 Объявляет — USceneComponent* SceneRootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
76 Вызывает AddOwnedComponent(SceneRootComponent)
77 Вызывает SetRootComponent(SceneRootComponent)
```

<a id="sym-1145231"></a>

## AVREditorAvatarActor::Init

Source/Editor/VREditor/Private/VREditorAvatarActor.cpp, строка 81 · function

```
void AVREditorAvatarActor::Init(UVREditorMode * InVRMode)
```

AST · строки 81–261

```
83 Записывает в VRMode значение InVRMode
86 Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
90 Записывает в HeadMeshComponent значение NewObject<UStaticMeshComponent>(this)
91 Вызывает AddOwnedComponent( HeadMeshComponent )
92 Вызывает HeadMeshComponent->SetupAttachment( RootComponent )
93 Вызывает HeadMeshComponent->RegisterComponent()
96 Объявляет — UStaticMesh* HeadMesh = AssetContainer.GenericHMDMesh;
97 Вызывает check( HeadMesh != nullptr )
99 Вызывает HeadMeshComponent->SetStaticMesh( HeadMesh )
100 Вызывает HeadMeshComponent->SetMobility( EComponentMobility::Movable )
101 Вызывает HeadMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
102 Записывает в HeadMeshComponent->bSelectable значение false
107 Записывает в WorldMovementGridMeshComponent значение NewObject<UStaticMeshComponent>(this)
108 Вызывает AddOwnedComponent( WorldMovementGridMeshComponent )
109 Вызывает WorldMovementGridMeshComponent->SetupAttachment( RootComponent )
110 Вызывает WorldMovementGridMeshComponent->RegisterComponent()
112 Объявляет — UStaticMesh* GridMesh = AssetContainer.PlaneMesh;
113 Вызывает check( GridMesh != nullptr )
114 Вызывает WorldMovementGridMeshComponent->SetStaticMesh( GridMesh )
115 Вызывает WorldMovementGridMeshComponent->SetMobility( EComponentMobility::Movable )
116 Вызывает WorldMovementGridMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
117 Записывает в WorldMovementGridMeshComponent->bSelectable значение false
119 Объявляет — UMaterialInterface* GridMaterial = AssetContainer.GridMaterial;
120 Вызывает check( GridMaterial != nullptr )
122 Записывает в WorldMovementGridMID значение UMaterialInstanceDynamic::Create( GridMaterial, GetTransientPackage( ) )
123 Вызывает check( WorldMovementGridMID != nullptr )
124 Вызывает WorldMovementGridMeshComponent->SetMaterial( 0, WorldMovementGridMID )
127 Вызывает WorldMovementGridMeshComponent->SetVisibility( false )
131 Объявляет — UMaterialInterface* UserScaleIndicatorMaterial = AssetContainer.LaserPointerMaterial;
132 Вызывает check( UserScaleIndicatorMaterial != nullptr )
134 Объявляет — UMaterialInterface* TranslucentUserScaleIndicatorMaterial = AssetContainer.LaserPointerTranslucentMaterial;
135 Вызывает check( TranslucentUserScaleIndicatorMaterial != nullptr )
137 Записывает в FixedUserScaleMID значение UMaterialInstanceDynamic::Create( UserScaleIndicatorMaterial, GetTransientPackage() )
138 Вызывает check( FixedUserScaleMID != nullptr )
140 Записывает в TranslucentFixedUserScaleMID значение UMaterialInstanceDynamic::Create( TranslucentUserScaleIndicatorMaterial, GetTransientPackage() )
141 Вызывает check( TranslucentFixedUserScaleMID != nullptr )
143 Записывает в CurrentUserScaleMID значение UMaterialInstanceDynamic::Create( UserScaleIndicatorMaterial, GetTransientPackage() )
144 Вызывает check( CurrentUserScaleMID != nullptr )
146 Записывает в TranslucentCurrentUserScaleMID значение UMaterialInstanceDynamic::Create( TranslucentUserScaleIndicatorMaterial, GetTransientPackage() )
147 Вызывает check( TranslucentCurrentUserScaleMID != nullptr )
149 Объявляет — UStaticMesh* ScaleLineMesh = AssetContainer.LaserPointerMesh;
150 Вызывает check( ScaleLineMesh != nullptr )
154 Записывает в ScaleProgressMeshComponent значение NewObject<UStaticMeshComponent>(this)
155 Вызывает AddOwnedComponent( ScaleProgressMeshComponent )
156 Вызывает ScaleProgressMeshComponent->SetupAttachment( RootComponent )
157 Вызывает ScaleProgressMeshComponent->RegisterComponent()
159 Вызывает ScaleProgressMeshComponent->SetStaticMesh( ScaleLineMesh )
160 Вызывает ScaleProgressMeshComponent->SetMobility( EComponentMobility::Movable )
161 Вызывает ScaleProgressMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
162 Вызывает ScaleProgressMeshComponent->SetMaterial( 0, FixedUserScaleMID )
163 Вызывает ScaleProgressMeshComponent->SetMaterial( 1, TranslucentFixedUserScaleMID )
164 Записывает в ScaleProgressMeshComponent->bSelectable значение false
167 Вызывает ScaleProgressMeshComponent->SetVisibility( false )
172 Записывает в CurrentScaleProgressMeshComponent значение NewObject<UStaticMeshComponent>(this)
173 Вызывает AddOwnedComponent( CurrentScaleProgressMeshComponent )
174 Вызывает CurrentScaleProgressMeshComponent->SetupAttachment( RootComponent )
175 Вызывает CurrentScaleProgressMeshComponent->RegisterComponent()
177 Вызывает CurrentScaleProgressMeshComponent->SetStaticMesh( ScaleLineMesh )
178 Вызывает CurrentScaleProgressMeshComponent->SetMobility( EComponentMobility::Movable )
179 Вызывает CurrentScaleProgressMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
180 Вызывает CurrentScaleProgressMeshComponent->SetMaterial( 0, CurrentUserScaleMID )
181 Вызывает CurrentScaleProgressMeshComponent->SetMaterial( 1, TranslucentCurrentUserScaleMID )
182 Записывает в CurrentScaleProgressMeshComponent->bSelectable значение false
185 Вызывает CurrentScaleProgressMeshComponent->SetVisibility( false )
191 Объявляет — UFont* TextFont = AssetContainer.TextFont;
192 Вызывает check( TextFont != nullptr )
194 Объявляет — UMaterialInterface* UserScaleIndicatorMaterial = AssetContainer.TextMaterial;
195 Вызывает check( UserScaleIndicatorMaterial != nullptr )
197 Записывает в UserScaleIndicatorText значение NewObject<UTextRenderComponent>(this)
198 Вызывает AddOwnedComponent( UserScaleIndicatorText )
199 Вызывает UserScaleIndicatorText->SetupAttachment( RootComponent )
200 Вызывает UserScaleIndicatorText->RegisterComponent()
202 Вызывает UserScaleIndicatorText->SetMobility( EComponentMobility::Movable )
203 Вызывает UserScaleIndicatorText->SetCollisionEnabled( ECollisionEnabled::NoCollision )
204 Вызывает UserScaleIndicatorText->SetCollisionProfileName( UCollisionProfile::NoCollision_ProfileName )
205 Записывает в UserScaleIndicatorText->bSelectable значение false
207 Вызывает UserScaleIndicatorText->SetGenerateOverlapEvents(false)
208 Вызывает UserScaleIndicatorText->SetCanEverAffectNavigation( false )
209 Записывает в UserScaleIndicatorText->bCastDynamicShadow значение false
210 Записывает в UserScaleIndicatorText->bCastStaticShadow значение false
211 Записывает в UserScaleIndicatorText->bAffectDistanceFieldLighting значение false
212 Записывает в UserScaleIndicatorText->bAffectDynamicIndirectLighting значение false
215 Вызывает UserScaleIndicatorText->SetFont( TextFont )
216 Вызывает UserScaleIndicatorText->SetWorldSize( 8.0f )
217 Вызывает UserScaleIndicatorText->SetTextMaterial( UserScaleIndicatorMaterial )
220 Вызывает UserScaleIndicatorText->SetHorizontalAlignment( EHTA_Center )
221 Вызывает UserScaleIndicatorText->SetVisibility( false )
226 Объявляет — UMaterial* Material = AssetContainer.WorldMovementPostProcessMaterial;
227 Вызывает check( Material != nullptr )
228 Записывает в WorldMovementPostProcessMaterial значение UMaterialInstanceDynamic::Create( Material, GetTransientPackage() )
229 Вызывает check( WorldMovementPostProcessMaterial != nullptr )
234 Записывает в PostProcessComponent значение NewObject<UPostProcessComponent>(this)
235 Вызывает AddOwnedComponent( PostProcessComponent )
236 Вызывает PostProcessComponent->SetupAttachment( this->GetRootComponent( ) )
237 Вызывает PostProcessComponent->RegisterComponent()
240 Записывает в PostProcessComponent->bEnabled значение GetDefault<UVRModeSettings>()->bShowWorldMovementPostProcess
241 Записывает в PostProcessComponent->bUnbound значение true
246 Объявляет — static FName StaticLaserColorName( "LaserColor" );
247 Объявляет — const FLinearColor FixedProgressbarColor = VRMode->GetColor( UVREditorMode::EColors::WorldDraggingColor );
248 Вызывает FixedUserScaleMID->SetVectorParameterValue( StaticLaserColorName, FixedProgressbarColor )
249 Вызывает TranslucentFixedUserScaleMID->SetVectorParameterValue( StaticLaserColorName, FixedProgressbarColor )
251 Объявляет — const FLinearColor CurrentProgressbarColor = VRMode->GetColor( UVREditorMode::EColors::DefaultColor );
252 Вызывает CurrentUserScaleMID->SetVectorParameterValue( StaticLaserColorName, CurrentProgressbarColor )
253 Вызывает TranslucentCurrentUserScaleMID->SetVectorParameterValue( StaticLaserColorName, CurrentProgressbarColor )
256 Вызывает UserScaleIndicatorText->SetTextRenderColor( VRMode->GetColor( UVREditorMode::EColors::WorldDraggingColor ).ToFColor( false ) )
259 Объявляет — const FAttachmentTransformRules AttachmentTransformRules = FAttachmentTransformRules( EAttachmentRule::KeepRelative, true );
260 Вызывает WorldMovementGridMeshComponent->AttachToComponent( RootComponent, AttachmentTransformRules )
```

<a id="sym-1145232"></a>

## AVREditorAvatarActor::TickManually

Source/Editor/VREditor/Private/VREditorAvatarActor.cpp, строка 263 · function

```
void AVREditorAvatarActor::TickManually(const float DeltaTime)
```

AST · строки 263–489

```
265 Вызывает SetActorTransform( VRMode->GetRoomTransform() )
266 Объявляет — const float WorldScaleFactor = VRMode->GetWorldScaleFactor();
267 Объявляет — const FVector WorldScaleFactorVector = FVector( WorldScaleFactor );
271 Объявляет — FTransform RoomSpaceTransformWithWorldToMetersScaling = VRMode->GetRoomSpaceHeadTransform( );
272 Вызывает RoomSpaceTransformWithWorldToMetersScaling.SetScale3D( RoomSpaceTransformWithWorldToMetersScaling.GetScale3D( ) * WorldScaleFactorVector )
275 Вызывает check( HeadMeshComponent != nullptr )
276 Ветка препроцессора — #if 0 // && VRMode->IsActuallyUsingVR() && GEngine->XRSystem.IsValid() && GEngine->XRSystem->IsHeadTrackingAllowed() )
278   Вызывает HeadMeshComponent->SetVisibility( true )
281   Вызывает HeadMeshComponent->ResetRelativeTransform( )
282   Объявляет — const FTransform ParentToWorld = HeadMeshComponent->GetComponentToWorld( );
283   Объявляет — auto XRCamera = GEngine->XRSystem->GetXRCamera();
284   Если (XRCamera.IsValid())
286     Вызывает XRCamera->SetupLateUpdate(ParentToWorld, HeadMeshComponent, false)
288   Вызывает HeadMeshComponent->SetRelativeTransform( RoomSpaceTransformWithWorldToMetersScaling )
290   Ветка препроцессора — #else
292     Вызывает HeadMeshComponent->SetVisibility( false )
298 Вызывает check( WorldMovementGridMeshComponent != nullptr )
299 Вызывает WorldMovementGridMeshComponent->SetRelativeScale3D( WorldScaleFactorVector * VREd::GridScaleMultiplier->GetFloat() )
300 Вызывает WorldMovementGridMeshComponent->SetRelativeLocation( WorldScaleFactorVector * FVector( 0.0f, 0.0f, VREd::GridHeightOffset->GetFloat() ) )
304 Объявляет — UVREditorInteractor* LeftHandInteractor = VRMode->GetHandInteractor( EControllerHand::Left );
305 Объявляет — UVREditorInteractor* RightHandInteractor = VRMode->GetHandInteractor( EControllerHand::Right );
307 Если (GetDefault<UVRModeSettings>()->bShowWorldScaleProgressBar && LeftHandInteractor != nullptr && RightHandInteractor != nullptr && ( ( LeftHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World && RightHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::AssistingDrag ) || ( LeftHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::AssistingDrag && RightHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World ) ) )
313   Вызывает CurrentScaleProgressMeshComponent->SetVisibility( true )
314   Вызывает ScaleProgressMeshComponent->SetVisibility( true )
315   Вызывает UserScaleIndicatorText->SetVisibility( true )
318   Объявляет — const FVector ScaleIndicatorStartPosition = LeftHandInteractor->GetTransform( ).GetLocation( );
319   Объявляет — const FVector ScaleIndicatorEndPosition = RightHandInteractor->GetTransform( ).GetLocation( );
320   Объявляет — const FVector ScaleIndicatorDirection = ( ScaleIndicatorEndPosition - ScaleIndicatorStartPosition ).GetSafeNormal( );
322   Объявляет — const float ScaleIndicatorLength = FMath::Max( 0.000001f, (float)( ScaleIndicatorEndPosition - ScaleIndicatorStartPosition ).Size() );
323   Объявляет — const float Radius = ( VREd::ScaleProgressBarRadius->GetFloat( ) * WorldScaleFactor );
324   Объявляет — const float ProgressbarLength = VREd::ScaleProgressBarLength->GetFloat( );
325   Объявляет — const float Scale = WorldScaleFactor;
328   Объявляет — FVector MiddleLocation = ScaleIndicatorEndPosition - ( ScaleIndicatorLength * 0.5f ) * ScaleIndicatorDirection;
329   Обновляет MiddleLocation.Z операцией += с Scale * 5.f
333   Объявляет — const FVector ProgressbarStart = MiddleLocation - ( ( ProgressbarLength * 0.5f ) * Scale ) * ScaleIndicatorDirection;
335   Вызывает ScaleProgressMeshComponent->SetWorldTransform( FTransform( ScaleIndicatorDirection.ToOrientationRotator( ), ProgressbarStart, FVector( ProgressbarLength * Scale, Radius, Radius ) ) )
343   Объявляет — const float CurrentProgressScale = ( Scale * Scale ) * ( ProgressbarLength / ( VRMode->GetWorldInteraction().GetMaxScale( ) / 100 ) );
344   Объявляет — const FVector CurrentProgressStart = MiddleLocation - ( CurrentProgressScale * 0.5f ) * ScaleIndicatorDirection;
346   Вызывает CurrentScaleProgressMeshComponent->SetWorldTransform( FTransform( ScaleIndicatorDirection.ToOrientationRotator( ), CurrentProgressStart, FVector( CurrentProgressScale, Radius * 2, Radius * 2 ) ) )
354   Обновляет MiddleLocation.Z операцией += с Scale * 5.0f
355   Вызывает UserScaleIndicatorText->SetWorldTransform( FTransform( ( VRMode->GetHeadTransform().GetLocation( ) - MiddleLocation ).ToOrientationRotator( ), MiddleLocation, VRMode->GetRoomSpaceHeadTransform().GetScale3D() * Scale ) )
360   Объявляет — FNumberFormattingOptions NumberFormat;
361   Записывает в NumberFormat.MinimumIntegralDigits значение 1
362   Записывает в NumberFormat.MaximumIntegralDigits значение 10000
363   Записывает в NumberFormat.MinimumFractionalDigits значение 1
364   Записывает в NumberFormat.MaximumFractionalDigits значение 1
365   Вызывает UserScaleIndicatorText->SetText( FText::AsNumber( Scale, &NumberFormat ) )
368 Иначе
371   Вызывает CurrentScaleProgressMeshComponent->SetVisibility( false )
372   Вызывает ScaleProgressMeshComponent->SetVisibility( false )
373   Вызывает UserScaleIndicatorText->SetVisibility( false )
379 Если (GetDefault<UVRModeSettings>()->bShowWorldMovementGrid)
381   Объявляет — UVREditorInteractor* LeftHandInteractor = VRMode->GetHandInteractor( EControllerHand::Left );
382   Объявляет — UVREditorInteractor* RightHandInteractor = VRMode->GetHandInteractor( EControllerHand::Right );
384   Если ( LeftHandInteractor != nullptr && RightHandInteractor )
387     Объявляет — float GoalOpacity = 0.f;
388     Если ( LeftHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World || RightHandInteractor->GetDraggingMode() == EViewportInteractionDraggingMode::World )
390       Записывает в GoalOpacity значение 1.0f
392     Иначе
392       Если ( ( LeftHandInteractor->GetLastDraggingMode() == EViewportInteractionDraggingMode::World && !LeftHandInteractor->GetDragTranslationVelocity().IsNearlyZero( VREd::GridMovementTolerance->GetFloat() ) ) )
394         Записывает в GoalOpacity значение FMath::Clamp( (float)LeftHandInteractor->GetDragTranslationVelocity().Size() / VREd::GridFadeStartVelocity->GetFloat(), 0.0f, 1.0f )
396       Иначе
396         Если ( ( RightHandInteractor->GetLastDraggingMode() == EViewportInteractionDraggingMode::World && !RightHandInteractor->GetDragTranslationVelocity().IsNearlyZero( VREd::GridMovementTolerance->GetFloat() ) ) )
398           Записывает в GoalOpacity значение FMath::Clamp( (float)RightHandInteractor->GetDragTranslationVelocity().Size() / VREd::GridFadeStartVelocity->GetFloat(), 0.0f, 1.0f )
402     Объявляет — float NewOpacity = WorldMovementGridOpacity;
403     Если ( NewOpacity < GoalOpacity )
405       Записывает в NewOpacity значение FMath::Min( GoalOpacity, NewOpacity + DeltaTime * VREd::GridFadeMultiplier->GetFloat() )
407     Иначе
407       Если ( NewOpacity > GoalOpacity )
409         Записывает в NewOpacity значение FMath::Max( GoalOpacity, NewOpacity - DeltaTime * VREd::GridFadeMultiplier->GetFloat() )
413     Если ( !FMath::IsNearlyEqual( WorldMovementGridOpacity, GoalOpacity ) )
415       Записывает в WorldMovementGridOpacity значение NewOpacity
418       Если ( WorldMovementGridOpacity < SMALL_NUMBER )
420         Записывает в WorldMovementGridOpacity значение 0.f
421         Вызывает WorldMovementGridMeshComponent->SetVisibility( false )
423       Иначе
425         Вызывает WorldMovementGridMeshComponent->SetVisibility( true )
428       Объявляет — static const FName OpacityName( "OpacityParam" );
429       Вызывает WorldMovementGridMID->SetScalarParameterValue( OpacityName, WorldMovementGridOpacity * VREd::GridMaxOpacity->GetFloat() )
433 Иначе
435   Вызывает WorldMovementGridMeshComponent->SetVisibility( false )
443 Записывает в PostProcessComponent->bEnabled значение GetDefault<UVRModeSettings>()->bShowWorldMovementPostProcess
446 Объявляет — static FName WorldScaleFactorParameterName( "WorldScaleFactor" );
447 Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( WorldScaleFactorParameterName, WorldScaleFactor )
449 Объявляет — static FName RoomOriginParameterName( "RoomOrigin" );
450 Вызывает WorldMovementPostProcessMaterial->SetVectorParameterValue( RoomOriginParameterName, VRMode->GetRoomTransform( ).GetLocation( ) )
452 Объявляет — static FName FogColorParameterName( "FogColor" );
455 Объявляет — static FName StartDistanceParameterName( "StartDistance" );
456 Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( StartDistanceParameterName, VREd::WorldMovementFogStartDistance->GetFloat( ) )
458 Объявляет — static FName EndDistanceParameterName( "EndDistance" );
459 Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( EndDistanceParameterName, VREd::WorldMovementFogEndDistance->GetFloat( ) )
461 Объявляет — static FName FogOpacityParameterName( "FogOpacity" );
462 Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( FogOpacityParameterName, VREd::WorldMovementFogOpacity->GetFloat( ) )
464 Объявляет — static FName SkyboxDistanceParameterName( "SkyboxDistance" );
465 Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( SkyboxDistanceParameterName, VREd::WorldMovementFogSkyboxDistance->GetFloat( ) )
467 Объявляет — const bool bShouldDrawWorldMovementPostProcess = WorldMovementGridOpacity > KINDA_SMALL_NUMBER;
468 Если ( bShouldDrawWorldMovementPostProcess != bIsDrawingWorldMovementPostProcess )
470   Объявляет — UPostProcessComponent* PostProcess = PostProcessComponent;
471   Если ( bShouldDrawWorldMovementPostProcess )
473     Вызывает PostProcess->AddOrUpdateBlendable( ToRawPtr(WorldMovementPostProcessMaterial) )
474     Записывает в bIsDrawingWorldMovementPostProcess значение true
476   Иначе
478     Записывает в bIsDrawingWorldMovementPostProcess значение false
479     Вызывает PostProcess->Settings.RemoveBlendable( ToRawPtr(WorldMovementPostProcessMaterial) )
483 Если ( bIsDrawingWorldMovementPostProcess )
485   Объявляет — static FName OpacityParameterName( "Opacity" );
486   Вызывает WorldMovementPostProcessMaterial->SetScalarParameterValue( OpacityParameterName, FMath::Clamp( WorldMovementGridOpacity, 0.0f, 1.0f ) )
```

<a id="sym-1145233"></a>

## AVREditorAvatarActor::AVREditorAvatarActor

Source/Editor/VREditor/Private/VREditorAvatarActor.h, строка 27 · prototype

```
AVREditorAvatarActor::AVREditorAvatarActor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145230)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145234"></a>

## AVREditorAvatarActor::Init

Source/Editor/VREditor/Private/VREditorAvatarActor.h, строка 30 · prototype

```
void AVREditorAvatarActor::Init(class UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145231)

Комментарий исходника

```
Called by VREditorMode::Enter to initialize all post constructor components and to set the VRMode
```

<a id="sym-1145235"></a>

## AVREditorAvatarActor::TickManually

Source/Editor/VREditor/Private/VREditorAvatarActor.h, строка 33 · prototype

```
void AVREditorAvatarActor::TickManually(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145232)

Комментарий исходника

```
Called by VREditorMode to update us every frame
```

<a id="sym-1145236"></a>

## AVREditorAvatarActor::IsEditorOnly

Source/Editor/VREditor/Private/VREditorAvatarActor.h, строка 36 · function

```
bool AVREditorAvatarActor::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-1145237"></a>

## AVREditorAvatarActor::HasLocalNetOwner

Source/Editor/VREditor/Private/VREditorAvatarActor.h, строка 42 · function

```
bool AVREditorAvatarActor::HasLocalNetOwner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–46

```
45 Возвращает true
```

<a id="sym-1145238"></a>

## AVREditorBaseActor::AVREditorBaseActor

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 19 · function

```
AVREditorBaseActor::AVREditorBaseActor()
```

AST · строки 19–36

```
20 Инициализирует — : Super(), Scale( 1.0f ), VRMode(nullptr), LocalRotation( FRotator( 90.0f, 180.0f, 0.0f ) ), RelativeOffset( FVector::ZeroVector ), DockedTo( EDockedTo::Nothing ), PreviousDockedTo( EDockedTo::Nothing ), bIsMoving( false ), MoveToTransform( FTransform() ), StartMoveToTransform( FTransform() ), MoveToAlpha( 0.0f ), MoveToTime( 0.0f ), MoveToResultDock( EDockedTo::Nothing ), LastDockedUIToWorld()
35 Записывает в bIsEditorOnlyActor значение true
```

<a id="sym-1145239"></a>

## AVREditorBaseActor::SetVRMode

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 38 · function

```
void AVREditorBaseActor::SetVRMode(UVREditorMode * InVRMode)
```

Выполняет присваивание VRMode из InVRMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в VRMode значение InVRMode
```

<a id="sym-1145240"></a>

## AVREditorBaseActor::TickManually

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 43 · function

```
void AVREditorBaseActor::TickManually(float DeltaTime)
```

AST · строки 43–59

```
45 Вызывает Super::Tick( DeltaTime )
48 Вызывает UpdateFadingState( DeltaTime )
50 Если ( bIsMoving )
52   Вызывает TickMoveTo( DeltaTime )
54 Иначе
57   Вызывает UpdateTransformIfDocked()
```

<a id="sym-1145241"></a>

## AVREditorBaseActor::SetRelativeOffset

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 61 · function

```
void AVREditorBaseActor::SetRelativeOffset(const FVector & InRelativeOffset)
```

Выполняет присваивание RelativeOffset из InRelativeOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в RelativeOffset значение InRelativeOffset
```

<a id="sym-1145242"></a>

## AVREditorBaseActor::SetLocalRotation

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 66 · function

```
void AVREditorBaseActor::SetLocalRotation(const FRotator & InLocalRotation)
```

Выполняет присваивание LocalRotation из InLocalRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в LocalRotation значение InLocalRotation
```

<a id="sym-1145243"></a>

## AVREditorBaseActor::SetDockedTo

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 71 · function

```
void AVREditorBaseActor::SetDockedTo(const EDockedTo NewDockedTo)
```

AST · строки 71–76

```
73 Записывает в PreviousDockedTo значение DockedTo
74 Записывает в DockedTo значение NewDockedTo
75 Вызывает UpdateTransformIfDocked()
```

<a id="sym-1145244"></a>

## AVREditorBaseActor::MoveTo

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 78 · function

```
void AVREditorBaseActor::MoveTo(const FTransform & ResultTransform,const float TotalMoveToTime,const EDockedTo ResultDock)
```

AST · строки 78–86

```
80 Записывает в MoveToTime значение TotalMoveToTime
81 Записывает в bIsMoving значение true
82 Записывает в StartMoveToTransform значение GetActorTransform()
83 Записывает в MoveToTransform значение ResultTransform
84 Записывает в MoveToAlpha значение 0.0f
85 Записывает в MoveToResultDock значение ResultDock
```

<a id="sym-1145245"></a>

## AVREditorBaseActor::StopMoveTo

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 88 · function

```
void AVREditorBaseActor::StopMoveTo()
```

AST · строки 88–93

```
90 Записывает в bIsMoving значение false
91 Вызывает SetTransform( MoveToTransform )
92 Записывает в MoveToTransform значение FTransform()
```

<a id="sym-1145246"></a>

## AVREditorBaseActor::MakeUITransformLockedToHand

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 96 · function

```
FTransform AVREditorBaseActor::MakeUITransformLockedToHand(UViewportInteractor * Interactor,const bool bOnArm,const FVector & InRelativeOffset,const FRotator & InLocalRotation)
```

AST · строки 96–117

```
98 Объявляет — const float WorldScaleFactor = VRMode->GetWorldScaleFactor();
100 Объявляет — FTransform UIToHandTransform( InLocalRotation, InRelativeOffset * WorldScaleFactor );
102 Если ( !bOnArm )
104   Обновляет UIToHandTransform операцией *= с FTransform( FRotator( VREd::UIOnHandRotationOffset->GetFloat(), 0.0f, 0.0f ).Quaternion(), FVector::ZeroVector )
107 Иначе
109   Обновляет UIToHandTransform операцией *= с FTransform( FRotator( VREd::UIOnArmRotationOffset->GetFloat(), 0.0f, 0.0f ).Quaternion(), FVector::ZeroVector )
112 Объявляет — const FTransform HandToWorldTransform = Interactor->GetTransform();
113 Объявляет — FTransform UIToWorldTransform = UIToHandTransform * HandToWorldTransform;
114 Вызывает UIToWorldTransform.SetScale3D( FVector( Scale * WorldScaleFactor ) )
116 Возвращает UIToWorldTransform
```

<a id="sym-1145247"></a>

## AVREditorBaseActor::UpdateTransformIfDocked

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 119 · function

```
void AVREditorBaseActor::UpdateTransformIfDocked()
```

AST · строки 119–181

```
121 Если ( DockedTo != EDockedTo::Nothing && DockedTo != EDockedTo::Dragging )
123   Объявляет — FTransform NewTransform;
125   Если ( DockedTo == EDockedTo::LeftHand )
127     Объявляет — const bool bOnArm = false;
128     Записывает в NewTransform значение MakeUITransformLockedToHand( VRMode->GetHandInteractor( EControllerHand::Left ), bOnArm )
130   Иначе
130     Если ( DockedTo == EDockedTo::RightHand )
132       Объявляет — const bool bOnArm = false;
133       Записывает в NewTransform значение MakeUITransformLockedToHand( VRMode->GetHandInteractor( EControllerHand::Right ), bOnArm )
135     Иначе
135       Если ( DockedTo == EDockedTo::LeftArm )
137         Объявляет — const bool bOnArm = true;
138         Записывает в NewTransform значение MakeUITransformLockedToHand( VRMode->GetHandInteractor( EControllerHand::Left ), bOnArm )
140       Иначе
140         Если ( DockedTo == EDockedTo::RightArm )
142           Объявляет — const bool bOnArm = true;
143           Записывает в NewTransform значение MakeUITransformLockedToHand( VRMode->GetHandInteractor( EControllerHand::Right ), bOnArm )
145         Иначе
145           Если ( DockedTo == EDockedTo::Room )
147             Записывает в NewTransform значение MakeUITransformLockedToRoom()
149           Иначе
149             Если ( DockedTo == EDockedTo::Custom )
151               Записывает в NewTransform значение MakeCustomUITransform()
153             Иначе
155               Вызывает check( 0 )
159   Если ( DockedTo != EDockedTo::Custom && DockedTo != EDockedTo::Room )
161     Если ( LastDockedUIToWorld.IsSet() )
163       Объявляет — FTransform SmoothedDockedUIToWorld;
164       Вызывает SmoothedDockedUIToWorld.Blend( NewTransform, LastDockedUIToWorld.GetValue(), VREd::DockUISmoothingAmount->GetFloat() )
165       Записывает в NewTransform значение SmoothedDockedUIToWorld
168     Записывает в LastDockedUIToWorld значение NewTransform
170   Иначе
172     Вызывает LastDockedUIToWorld.Reset()
175   Вызывает SetTransform( NewTransform )
177 Иначе
179   Вызывает LastDockedUIToWorld.Reset()
```

<a id="sym-1145248"></a>

## AVREditorBaseActor::MakeUITransformLockedToHand

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 183 · function

```
FTransform AVREditorBaseActor::MakeUITransformLockedToHand(UViewportInteractor * Interactor,const bool bOnArm)
```

Возвращает результат MakeUITransformLockedToHand с аргументами  Interactor, bOnArm, RelativeOffset, LocalRotation . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает MakeUITransformLockedToHand( Interactor, bOnArm, RelativeOffset, LocalRotation )
```

<a id="sym-1145249"></a>

## AVREditorBaseActor::MakeUITransformLockedToRoom

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 188 · function

```
FTransform AVREditorBaseActor::MakeUITransformLockedToRoom()
```

AST · строки 188–200

```
190 Объявляет — const float WorldScaleFactor = VRMode->GetWorldScaleFactor();
192 Объявляет — const FTransform UIToRoomTransform( LocalRotation, RelativeOffset * WorldScaleFactor );
194 Объявляет — const FTransform RoomToWorldTransform = VRMode->GetRoomTransform();
196 Объявляет — FTransform UIToWorldTransform = UIToRoomTransform * RoomToWorldTransform;
197 Вызывает UIToWorldTransform.SetScale3D( FVector( Scale * WorldScaleFactor ) )
199 Возвращает UIToWorldTransform
```

<a id="sym-1145250"></a>

## AVREditorBaseActor::TickMoveTo

Source/Editor/VREditor/Private/VREditorBaseActor.cpp, строка 202 · function

```
void AVREditorBaseActor::TickMoveTo(const float DeltaTime)
```

AST · строки 202–221

```
204 Объявляет — const float WorldScaleFactor = VRMode->GetWorldScaleFactor();
206 Обновляет MoveToAlpha операцией += с DeltaTime
207 Объявляет — const float LerpTime = MoveToTime;
208 Если ( MoveToAlpha > MoveToTime )
210   Записывает в MoveToAlpha значение MoveToTime
211   Записывает в bIsMoving значение false
212   Вызывает SetDockedTo( MoveToResultDock )
215 Объявляет — const float CurrentALpha = MoveToAlpha / LerpTime;
216 Объявляет — const FVector NewLocation = FMath::Lerp( StartMoveToTransform.GetLocation(), MoveToTransform.GetLocation(), CurrentALpha );
217 Объявляет — const FQuat NewRotation = FMath::Lerp( StartMoveToTransform.GetRotation(), MoveToTransform.GetRotation(), CurrentALpha );
218 Объявляет — FTransform NewTransform( NewRotation, NewLocation, FVector( Scale * WorldScaleFactor ) );
220 Вызывает SetTransform( NewTransform )
```

<a id="sym-1145251"></a>

## UVREditorCameraWidgetComponent::UVREditorCameraWidgetComponent

Source/Editor/VREditor/Private/VREditorCameraWidgetComponent.cpp, строка 13 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorCameraWidgetComponent::UVREditorCameraWidgetComponent()
```

AST · строки 13–40

```
14 Инициализирует — : Super()
19 Если (UNLIKELY(IsRunningDedicatedServer()) || HasAnyFlags(RF_ClassDefaultObject))
21   Завершает вызов без значения
24 Если (!IsRunningCommandlet())
26   Если (IVREditorModule::IsAvailable())
28     Объявляет — IVREditorModule& VRModule = IVREditorModule::Get();
30     Если (UVREditorMode* VRMode = VRModule.GetVRMode())
32       Объявляет — const UVREditorAssetContainer& VRAssetContainer = VRMode->GetAssetContainer();
34       Записывает в OpaqueMaterial_OneSided значение VRAssetContainer.CameraWidgetMaterial
```

<a id="sym-1145252"></a>

## UVREditorCameraWidgetComponent::UVREditorCameraWidgetComponent

Source/Editor/VREditor/Private/VREditorCameraWidgetComponent.h, строка 17 · prototype

```
UVREditorCameraWidgetComponent::UVREditorCameraWidgetComponent()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145251)

<a id="sym-1145253"></a>

## AFloatingText::AFloatingText

Source/Editor/VREditor/Private/VREditorFloatingText.cpp, строка 23 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AFloatingText::AFloatingText()
```

AST · строки 23–32

```
27 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("SceneComponent"))
28 Вызывает check(SceneComponent != nullptr)
30 Записывает в RootComponent значение SceneComponent
```

<a id="sym-1145254"></a>

## AFloatingText::PostActorCreated

Source/Editor/VREditor/Private/VREditorFloatingText.cpp, строка 35 · function

```
void AFloatingText::PostActorCreated()
```

AST · строки 35–148

```
37 Вызывает Super::PostActorCreated()
40 Объявляет — const bool bAllowTextLighting = false;
41 Объявляет — const float TextSize = 1.5f;
43 Объявляет — const UVREditorAssetContainer& AssetContainer = UVREditorMode::LoadAssetContainer();
46 Записывает в FirstLineComponent значение NewObject<UStaticMeshComponent>(this, TEXT("FirstLine"))
47 Вызывает check(FirstLineComponent != nullptr)
49 Вызывает FirstLineComponent->SetStaticMesh(AssetContainer.LineSegmentCylinderMesh)
50 Вызывает FirstLineComponent->SetMobility(EComponentMobility::Movable)
51 Вызывает FirstLineComponent->SetupAttachment(SceneComponent)
52 Вызывает FirstLineComponent->RegisterComponent()
53 Вызывает FirstLineComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
55 Вызывает FirstLineComponent->SetGenerateOverlapEvents(false)
56 Вызывает FirstLineComponent->SetCanEverAffectNavigation(false)
57 Записывает в FirstLineComponent->bCastDynamicShadow значение bAllowTextLighting
58 Записывает в FirstLineComponent->bCastStaticShadow значение false
59 Записывает в FirstLineComponent->bAffectDistanceFieldLighting значение bAllowTextLighting
60 Записывает в FirstLineComponent->bAffectDynamicIndirectLighting значение bAllowTextLighting
64 Записывает в JointSphereComponent значение NewObject<UStaticMeshComponent>(this, TEXT("JointSphere"))
65 Вызывает check(JointSphereComponent != nullptr)
67 Вызывает JointSphereComponent->SetStaticMesh(AssetContainer.JointSphereMesh)
68 Вызывает JointSphereComponent->SetMobility(EComponentMobility::Movable)
69 Вызывает JointSphereComponent->SetupAttachment(SceneComponent)
70 Вызывает JointSphereComponent->RegisterComponent()
71 Вызывает JointSphereComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
73 Вызывает JointSphereComponent->SetGenerateOverlapEvents(false)
74 Вызывает JointSphereComponent->SetCanEverAffectNavigation(false)
75 Записывает в JointSphereComponent->bCastDynamicShadow значение bAllowTextLighting
76 Записывает в JointSphereComponent->bCastStaticShadow значение false
77 Записывает в JointSphereComponent->bAffectDistanceFieldLighting значение bAllowTextLighting
78 Записывает в JointSphereComponent->bAffectDynamicIndirectLighting значение bAllowTextLighting
83 Записывает в SecondLineComponent значение NewObject<UStaticMeshComponent>(this, TEXT("SecondLine"))
84 Вызывает check(SecondLineComponent != nullptr)
86 Вызывает SecondLineComponent->SetStaticMesh(AssetContainer.LineSegmentCylinderMesh)
87 Вызывает SecondLineComponent->SetMobility(EComponentMobility::Movable)
88 Вызывает SecondLineComponent->SetupAttachment(SceneComponent)
89 Вызывает SecondLineComponent->RegisterComponent()
90 Вызывает SecondLineComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
92 Вызывает SecondLineComponent->SetGenerateOverlapEvents(false)
93 Вызывает SecondLineComponent->SetCanEverAffectNavigation(false)
94 Записывает в SecondLineComponent->bCastDynamicShadow значение bAllowTextLighting
95 Записывает в SecondLineComponent->bCastStaticShadow значение false
96 Записывает в SecondLineComponent->bAffectDistanceFieldLighting значение bAllowTextLighting
97 Записывает в SecondLineComponent->bAffectDynamicIndirectLighting значение bAllowTextLighting
101 Записывает в LineMaterial значение AssetContainer.LineMaterial
102 Записывает в MaskedTextMaterial значение AssetContainer.TextMaterial
103 Записывает в TranslucentTextMaterial значение AssetContainer.TranslucentTextMaterial
106 Записывает в TextComponent значение NewObject<UTextRenderComponent>(this, TEXT("Text"))
107 Вызывает check(TextComponent != nullptr)
109 Вызывает TextComponent->SetMobility(EComponentMobility::Movable)
110 Вызывает TextComponent->SetupAttachment(SceneComponent)
111 Вызывает TextComponent->RegisterComponent()
112 Вызывает TextComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
114 Вызывает TextComponent->SetGenerateOverlapEvents(false)
115 Вызывает TextComponent->SetCanEverAffectNavigation(false)
116 Записывает в TextComponent->bCastDynamicShadow значение bAllowTextLighting
117 Записывает в TextComponent->bCastStaticShadow значение false
118 Записывает в TextComponent->bAffectDistanceFieldLighting значение bAllowTextLighting
119 Записывает в TextComponent->bAffectDynamicIndirectLighting значение bAllowTextLighting
122 Вызывает TextComponent->SetWorldSize(TextSize)
125 Вызывает TextComponent->SetFont(AssetContainer.TextFont)
127 Если (MaskedTextMaterial != nullptr)
130   Вызывает TextComponent->SetTextMaterial(MaskedTextMaterial)
132 Вызывает TextComponent->SetTextRenderColor(FLinearColor::White.ToFColor(false))
135 Вызывает TextComponent->SetHorizontalAlignment(EHTA_Left)
140 Если (LineMaterial != nullptr)
142   Записывает в this->LineMaterialMID значение UMaterialInstanceDynamic::Create(LineMaterial, this)
144   Вызывает FirstLineComponent->SetMaterial(0, LineMaterialMID)
145   Вызывает JointSphereComponent->SetMaterial(0, LineMaterialMID)
146   Вызывает SecondLineComponent->SetMaterial(0, LineMaterialMID)
```

<a id="sym-1145255"></a>

## AFloatingText::SetText

Source/Editor/VREditor/Private/VREditorFloatingText.cpp, строка 151 · function

```
void AFloatingText::SetText(const FText & NewText)
```

AST · строки 151–155

```
153 Вызывает check( TextComponent != nullptr )
154 Вызывает TextComponent->SetText( NewText )
```

<a id="sym-1145256"></a>

## AFloatingText::SetOpacity

Source/Editor/VREditor/Private/VREditorFloatingText.cpp, строка 158 · function

```
void AFloatingText::SetOpacity(const float NewOpacity)
```

AST · строки 158–187

```
160 Объявляет — const FLinearColor NewColor = FLinearColor( 0.6f, 0.6f, 0.6f ).CopyWithNewOpacity( NewOpacity );
161 Объявляет — const FColor NewFColor = NewColor.ToFColor( false );
163 Вызывает check( TextComponent != nullptr )
166 Если ( TextComponent->GetMaterial( 0 ) != MaskedTextMaterial )
168   Вызывает TextComponent->SetTextMaterial( MaskedTextMaterial )
179 Если ( NewFColor != TextComponent->TextRenderColor )
181   Вызывает TextComponent->SetTextRenderColor( NewFColor )
184 Вызывает check( LineMaterialMID != nullptr )
185 Объявляет — static FName ColorAndOpacityParameterName( "ColorAndOpacity" );
186 Вызывает LineMaterialMID->SetVectorParameterValue( ColorAndOpacityParameterName, NewColor )
```

<a id="sym-1145257"></a>

## AFloatingText::Update

Source/Editor/VREditor/Private/VREditorFloatingText.cpp, строка 190 · function

```
void AFloatingText::Update(const FVector OrientateToward)
```

AST · строки 190–225

```
193 Объявляет — const FVector DirectionToward = ( OrientateToward - GetActorLocation() ).GetSafeNormal();
195 Объявляет — const FQuat TowardRotation = DirectionToward.ToOrientationQuat();
198 Объявляет — const float LineRadius = 0.1f;
199 Объявляет — const float FirstLineLength = 4.0f;
200 Объявляет — const float SecondLineLength = (float) TextComponent->GetTextLocalSize().Y;
204 Объявляет — const FVector FirstLineLocation = FVector::ZeroVector;
205 Объявляет — const FQuat FirstLineRotation = FVector::ForwardVector.ToOrientationQuat();
206 Объявляет — const FVector FirstLineScale = FVector( FirstLineLength, LineRadius, LineRadius );
207 Вызывает FirstLineComponent->SetRelativeLocation( FirstLineLocation )
208 Вызывает FirstLineComponent->SetRelativeRotation( FirstLineRotation )
209 Вызывает FirstLineComponent->SetRelativeScale3D( FirstLineScale )
212 Объявляет — const FVector JointLocation = FirstLineLocation + FirstLineRotation * FVector::ForwardVector * FirstLineLength;
213 Объявляет — const FVector JointScale = FVector( LineRadius );
214 Вызывает JointSphereComponent->SetRelativeLocation( JointLocation )
215 Вызывает JointSphereComponent->SetRelativeScale3D( JointScale )
218 Вызывает SecondLineComponent->SetWorldLocation( JointSphereComponent->GetComponentLocation() )
219 Вызывает SecondLineComponent->SetWorldRotation( ( TowardRotation * -FVector::RightVector ).ToOrientationQuat() )
220 Вызывает SecondLineComponent->SetRelativeScale3D( FVector( ( SecondLineLength / GetActorScale().X ) * GetWorld()->GetWorldSettings()->WorldToMeters / 100.0f, LineRadius, LineRadius ) )
222 Вызывает TextComponent->SetWorldLocation( JointSphereComponent->GetComponentLocation() )
223 Вызывает TextComponent->SetWorldRotation( ( TowardRotation * FVector::ForwardVector ).ToOrientationQuat() )
```

<a id="sym-1145258"></a>

## AFloatingText::AFloatingText

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 21 · prototype

```
AFloatingText::AFloatingText()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145253)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1145259"></a>

## AFloatingText::PostActorCreated

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 24 · prototype

```
void AFloatingText::PostActorCreated()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145254)

Комментарий исходника

```
AActor overrides
```

<a id="sym-1145260"></a>

## AFloatingText::IsEditorOnly

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 25 · function

```
bool AFloatingText::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-1145261"></a>

## AFloatingText::SetText

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 31 · prototype

```
void AFloatingText::SetText(const FText & NewText)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145255)

Комментарий исходника

```
Sets the text to display
```

<a id="sym-1145262"></a>

## AFloatingText::SetOpacity

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 34 · prototype

```
void AFloatingText::SetOpacity(const float Opacity)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145256)

Комментарий исходника

```
Sets the opacity of the actor
```

<a id="sym-1145263"></a>

## AFloatingText::Update

Source/Editor/VREditor/Private/VREditorFloatingText.h, строка 37 · prototype

```
void AFloatingText::Update(const FVector OrientateToward)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145257)

Комментарий исходника

```
Call this every frame to orientate the text toward the specified transform
```

<a id="sym-1145264"></a>

## UVREditorInteractor::UVREditorInteractor

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 102 · function

```
UVREditorInteractor::UVREditorInteractor()
```

AST · строки 102–151

```
102 Инициализирует — : Super(), bIsUndoRedoSwipeEnabled( true ), MotionControllerComponent( nullptr ), LaserMotionControllerComponent( nullptr ), HandMeshComponent( nullptr ), HandMeshBaseScale( FVector3d::OneVector ), HandMeshGripTransform( FTransform::Identity ), LaserSplineComponent( nullptr ), LaserPointerMID( nullptr ), TranslucentLaserPointerMID( nullptr ), HoverMeshComponent( nullptr ), HoverPointLightComponent( nullptr ), HandMeshMID( nullptr ), bHaveMotionController( false ), bIsModifierPressed( false ), SelectAndMoveTriggerValue( 0.0f ), LaserStart( FVector::ZeroVector ), LaserEnd( FVector::ZeroVector ), ControllerType( EControllerType::Unknown ), OverrideControllerType( EControllerType::Unknown ), bHasUIInFront( false ), bHasUIOnForearm( false ), bIsClickingOnUI( false ), bIsRightClickingOnUI( false ), bIsHoveringOverUI( false ), UIScrollVelocity( 0.0f ), LastUIPressTime( 0.0f ), bIsTouchingTrackpad( false ), bIsPressingTrackpad( false ), TrackpadPosition( FVector2D::ZeroVector ), LastTrackpadPosition( FVector2D::ZeroVector ), bIsTrackpadPositionValid{ false, false }, LastTrackpadPositionUpdateTime( FTimespan::MinValue() ), LastActiveTrackpadUpdateTime( FTimespan::MinValue() ), bForceShowLaser(false), ForceLaserColor(), bFlickActionExecuted(false), bIsScrubbingSequence(false), ControllerMotionSource(NAME_None), bWantHelpLabels( false ), HelpLabelShowOrHideStartTime(FTimespan::MinValue()), bIsTriggerFullyPressed( false ), bIsTriggerPressed( false ), bHasTriggerBeenReleasedSinceLastPress( true ), InitialTouchPosition(FVector2D::ZeroVector), LastSwipe(ETouchSwipeDirection::None), VRMode( nullptr )
150 Пустое тело функции.
```

<a id="sym-1145265"></a>

## UVREditorInteractor::GetKnownActionMappings

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 153 · function

```
TMap<FViewportActionKeyInput,TArray<FKey>> UVREditorInteractor::GetKnownActionMappings(EControllerHand InHand,FName InHMDDeviceType) const
```

AST · строки 153–271

```
158 Объявляет — TMap<FViewportActionKeyInput, TArray<FKey>> ReturnMap;
160 Если (InHand == EControllerHand::Left || InHand == EControllerHand::AnyHand)
162   Если (InHMDDeviceType == SteamVRDeviceType || InHMDDeviceType == OpenXRDeviceType || InHMDDeviceType == NAME_None)
165     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::Vive_Left_Grip_Click)
166     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::Vive_Left_Menu_Click)
168     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::Vive_Left_Trackpad_Down)
169     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::Vive_Left_Trackpad_Left)
170     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::Vive_Left_Trackpad_Right)
171     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::Vive_Left_Trackpad_Up)
173     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::Vive_Left_Trigger_Axis)
174     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::Vive_Left_Trackpad_X)
175     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::Vive_Left_Trackpad_Y)
176     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::Vive_Left_Trackpad_Click)
177     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::Vive_Left_Trackpad_Touch)
180     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::ValveIndex_Left_Trackpad_Touch)
181     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::ValveIndex_Left_A_Click)
182     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier2)).Add(EKeys::ValveIndex_Left_B_Click)
183     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::ValveIndex_Left_Thumbstick_Touch)
185     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::ValveIndex_Left_Thumbstick_Down)
186     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::ValveIndex_Left_Thumbstick_Up)
187     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::ValveIndex_Left_Thumbstick_Left)
188     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::ValveIndex_Left_Thumbstick_Right)
190     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::ValveIndex_Left_Trigger_Axis)
191     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::ValveIndex_Left_Thumbstick_X)
192     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::ValveIndex_Left_Thumbstick_Y)
193     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::ValveIndex_Left_Thumbstick_Click)
196   Если (InHMDDeviceType == OculusDeviceType || InHMDDeviceType == OpenXRDeviceType || InHMDDeviceType == NAME_None)
198     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::OculusTouch_Left_Grip_Click)
199     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::OculusTouch_Left_X_Click)
200     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier2)).Add(EKeys::OculusTouch_Left_Y_Click)
201     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::OculusTouch_Left_Thumbstick_Touch)
203     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::OculusTouch_Left_Thumbstick_Down)
204     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::OculusTouch_Left_Thumbstick_Up)
205     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::OculusTouch_Left_Thumbstick_Left)
206     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::OculusTouch_Left_Thumbstick_Right)
208     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::OculusTouch_Left_Trigger_Axis)
209     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::OculusTouch_Left_Thumbstick_X)
210     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::OculusTouch_Left_Thumbstick_Y)
211     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::OculusTouch_Left_Thumbstick_Click)
215 Если (InHand == EControllerHand::Right || InHand == EControllerHand::AnyHand)
217   Если (InHMDDeviceType == SteamVRDeviceType || InHMDDeviceType == OpenXRDeviceType || InHMDDeviceType == NAME_None)
220     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::Vive_Right_Grip_Click)
221     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::Vive_Right_Menu_Click)
223     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::Vive_Right_Trackpad_Down)
224     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::Vive_Right_Trackpad_Left)
225     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::Vive_Right_Trackpad_Right)
226     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::Vive_Right_Trackpad_Up)
228     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::Vive_Right_Trigger_Axis)
229     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::Vive_Right_Trackpad_X)
230     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::Vive_Right_Trackpad_Y)
231     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::Vive_Right_Trackpad_Click)
232     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::Vive_Right_Trackpad_Touch)
235     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::ValveIndex_Right_Trackpad_Touch)
236     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::ValveIndex_Right_A_Click)
237     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier2)).Add(EKeys::ValveIndex_Right_B_Click)
238     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::ValveIndex_Right_Thumbstick_Touch)
240     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::ValveIndex_Right_Thumbstick_Down)
241     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::ValveIndex_Right_Thumbstick_Up)
242     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::ValveIndex_Right_Thumbstick_Left)
243     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::ValveIndex_Right_Thumbstick_Right)
245     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::ValveIndex_Right_Trigger_Axis)
246     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::ValveIndex_Right_Thumbstick_X)
247     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::ValveIndex_Right_Thumbstick_Y)
248     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::ValveIndex_Right_Thumbstick_Click)
251   Если (InHMDDeviceType == OculusDeviceType || InHMDDeviceType == OpenXRDeviceType || InHMDDeviceType == NAME_None)
253     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(ViewportWorldActionTypes::WorldMovement)).Add(EKeys::OculusTouch_Right_Grip_Click)
254     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier)).Add(EKeys::OculusTouch_Right_A_Click)
255     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Modifier2)).Add(EKeys::OculusTouch_Right_B_Click)
256     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::Touch)).Add(EKeys::OculusTouch_Right_Thumbstick_Touch)
258     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadDown)).Add(EKeys::OculusTouch_Right_Thumbstick_Down)
259     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadUp)).Add(EKeys::OculusTouch_Right_Thumbstick_Up)
260     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadLeft)).Add(EKeys::OculusTouch_Right_Thumbstick_Left)
261     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::TrackpadRight)).Add(EKeys::OculusTouch_Right_Thumbstick_Right)
263     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TriggerAxis)).Add(EKeys::OculusTouch_Right_Trigger_Axis)
264     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionX)).Add(EKeys::OculusTouch_Right_Thumbstick_X)
265     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput::Axis(UVREditorInteractor::TrackpadPositionY)).Add(EKeys::OculusTouch_Right_Thumbstick_Y)
266     Вызывает ReturnMap.FindOrAdd(FViewportActionKeyInput(VRActionTypes::ConfirmRadialSelection)).Add(EKeys::OculusTouch_Right_Thumbstick_Click)
270 Возвращает ReturnMap
```

<a id="sym-1145266"></a>

## UVREditorInteractor::Init_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 273 · function

```
void UVREditorInteractor::Init_Implementation(UVREditorMode * InVRMode)
```

AST · строки 273–309

```
275 Записывает в VRMode значение InVRMode
276 Вызывает KeyToActionMap.Reset()
278 Объявляет — const FName HMDDeviceType = InVRMode->GetHMDDeviceType();
281 Если (ControllerMotionSource == IMotionController::LeftHandSourceId)
283   Вызывает AddKeyAction( UVREditorInteractor::MotionController_Left_FullyPressedTriggerAxis, FViewportActionKeyInput( ViewportWorldActionTypes::SelectAndMove_FullyPressed ) )
284   Вызывает AddKeyAction( UVREditorInteractor::MotionController_Left_PressedTriggerAxis, FViewportActionKeyInput( ViewportWorldActionTypes::SelectAndMove ) )
286   Перебор — for (const TPair<FViewportActionKeyInput, TArray<FKey>>& ActionMappings : GetKnownActionMappings(EControllerHand::Left, HMDDeviceType))
288     Перебор — for (const FKey& Key : ActionMappings.Value)
290       Вызывает AddKeyAction(Key, ActionMappings.Key)
294 Иначе
294   Если (ControllerMotionSource == IMotionController::RightHandSourceId)
296     Вызывает AddKeyAction( UVREditorInteractor::MotionController_Right_FullyPressedTriggerAxis, FViewportActionKeyInput( ViewportWorldActionTypes::SelectAndMove_FullyPressed ) )
297     Вызывает AddKeyAction( UVREditorInteractor::MotionController_Right_PressedTriggerAxis, FViewportActionKeyInput( ViewportWorldActionTypes::SelectAndMove ) )
299     Перебор — for (const TPair<FViewportActionKeyInput, TArray<FKey>>& ActionMappings : GetKnownActionMappings(EControllerHand::Right, HMDDeviceType))
301       Перебор — for (const FKey& Key : ActionMappings.Value)
303         Вызывает AddKeyAction(Key, ActionMappings.Key)
308 Записывает в bHaveMotionController значение true
```

<a id="sym-1145267"></a>

## UVREditorInteractor::SetupComponent_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 312 · function

```
void UVREditorInteractor::SetupComponent_Implementation(AActor * OwningActor)
```

AST · строки 312–462

```
314 Записывает в OwningAvatar значение OwningActor
319 Записывает в MotionControllerComponent значение NewObject<UMotionControllerComponent>(OwningAvatar)
320 Вызывает OwningAvatar->AddOwnedComponent( MotionControllerComponent )
321 Вызывает MotionControllerComponent->SetupAttachment( OwningAvatar->GetRootComponent() )
322 Вызывает MotionControllerComponent->RegisterComponent()
323 Вызывает MotionControllerComponent->SetMobility( EComponentMobility::Movable )
324 Вызывает MotionControllerComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
325 Записывает в MotionControllerComponent->MotionSource значение ControllerMotionSource
328 Объявляет — const UVREditorAssetContainer& AssetContainer = VRMode->GetAssetContainer();
332 Записывает в HandMeshComponent значение VRMode->CreateMotionControllerMesh(OwningAvatar, MotionControllerComponent)
333 Если (ControllerMotionSource == IMotionController::RightHandSourceId && GetHMDDeviceType() == OculusDeviceType)
336   Записывает в HandMeshBaseScale значение FVector3d(1.0, -1.0, 1.0)
338 Иначе
340   Записывает в HandMeshBaseScale значение FVector3d(1.0, 1.0, 1.0)
342 Вызывает SetHandMeshComponentProperties()
344 Объявляет — UMaterialInterface* HandMeshMaterial = GetVRMode().GetHMDDeviceType() == SteamVRDeviceType ? AssetContainer.VivePreControllerMaterial : AssetContainer.OculusControllerMaterial;
345 Вызывает check( HandMeshMaterial != nullptr )
346 Записывает в HandMeshMID значение UMaterialInstanceDynamic::Create( HandMeshMaterial, GetTransientPackage() )
347 Вызывает check( HandMeshMID != nullptr )
348 Вызывает HandMeshComponent->SetMaterial( 0, HandMeshMID )
351 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetSystemName() == OpenXRDeviceType)
353   Записывает в LaserMotionControllerComponent значение NewObject<UMotionControllerComponent>(OwningAvatar)
354   Вызывает OwningAvatar->AddOwnedComponent(LaserMotionControllerComponent)
355   Вызывает LaserMotionControllerComponent->SetupAttachment(OwningAvatar->GetRootComponent())
356   Вызывает LaserMotionControllerComponent->RegisterComponent()
357   Вызывает LaserMotionControllerComponent->SetMobility(EComponentMobility::Movable)
358   Вызывает LaserMotionControllerComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
359   Записывает в LaserMotionControllerComponent->MotionSource значение (ControllerMotionSource == IMotionController::LeftHandSourceId) ? FName("LeftAim") : FName("RightAim")
366 Объявляет — UMaterialInterface* LaserPointerMaterial = AssetContainer.LaserPointerMaterial;
367 Вызывает check( LaserPointerMaterial != nullptr )
368 Записывает в LaserPointerMID значение UMaterialInstanceDynamic::Create( LaserPointerMaterial, GetTransientPackage() )
369 Вызывает check( LaserPointerMID != nullptr )
371 Объявляет — UMaterialInterface* TranslucentLaserPointerMaterial = AssetContainer.LaserPointerTranslucentMaterial;
372 Вызывает check( TranslucentLaserPointerMaterial != nullptr )
373 Записывает в TranslucentLaserPointerMID значение UMaterialInstanceDynamic::Create( TranslucentLaserPointerMaterial, GetTransientPackage() )
374 Вызывает check( TranslucentLaserPointerMID != nullptr )
379 Записывает в HoverMeshComponent значение NewObject<UStaticMeshComponent>(OwningAvatar)
380 Вызывает OwningAvatar->AddOwnedComponent( HoverMeshComponent )
381 Вызывает HoverMeshComponent->SetupAttachment(OwningAvatar->GetRootComponent() )
382 Вызывает HoverMeshComponent->RegisterComponent()
384 Объявляет — UStaticMesh* HoverMesh = AssetContainer.LaserPointerHoverMesh;
385 Вызывает check( HoverMesh != nullptr )
386 Вызывает HoverMeshComponent->SetStaticMesh( HoverMesh )
387 Вызывает HoverMeshComponent->SetMobility( EComponentMobility::Movable )
388 Вызывает HoverMeshComponent->SetCollisionEnabled( ECollisionEnabled::NoCollision )
389 Вызывает HoverMeshComponent->SetCastShadow( false )
391 Вызывает HoverMeshComponent->SetMaterial( 0, LaserPointerMID )
392 Вызывает HoverMeshComponent->SetMaterial( 1, TranslucentLaserPointerMID )
396 Записывает в HoverPointLightComponent значение NewObject<UPointLightComponent>(OwningAvatar)
397 Вызывает OwningAvatar->AddOwnedComponent( HoverPointLightComponent )
398 Вызывает HoverPointLightComponent->SetupAttachment( HoverMeshComponent )
399 Вызывает HoverPointLightComponent->RegisterComponent()
401 Вызывает HoverPointLightComponent->SetLightColor( FLinearColor::Red )
403 Вызывает HoverPointLightComponent->SetIntensity( 30.0f )
404 Вызывает HoverPointLightComponent->SetMobility( EComponentMobility::Movable )
405 Вызывает HoverPointLightComponent->SetAttenuationRadius( VREd::LaserPointerLightRadius->GetFloat() )
406 Записывает в HoverPointLightComponent->bUseInverseSquaredFalloff значение false
407 Вызывает HoverPointLightComponent->SetCastShadows( false )
412 Объявляет — const int32 NumLaserSplinePoints = 12;
414 Объявляет — UStaticMesh* MiddleSplineMesh = AssetContainer.LaserPointerMesh;
415 Вызывает check( MiddleSplineMesh != nullptr )
416 Объявляет — UStaticMesh* StartSplineMesh = AssetContainer.LaserPointerStartMesh;
417 Вызывает check( StartSplineMesh != nullptr )
418 Объявляет — UStaticMesh* EndSplineMesh = AssetContainer.LaserPointerEndMesh;
419 Вызывает check( EndSplineMesh != nullptr )
421 Записывает в LaserSplineComponent значение NewObject<USplineComponent>(OwningAvatar)
422 Вызывает OwningAvatar->AddOwnedComponent( LaserSplineComponent )
423 Вызывает LaserSplineComponent->SetupAttachment( LaserMotionControllerComponent ? LaserMotionControllerComponent : MotionControllerComponent )
424 Вызывает LaserSplineComponent->RegisterComponent()
425 Вызывает LaserSplineComponent->SetVisibility( false )
426 Вызывает LaserSplineMeshComponents.Empty()
428 Цикл — for (int32 i = 0; i < NumLaserSplinePoints; i++)
430   Объявляет — USplineMeshComponent* SplineSegment = NewObject<USplineMeshComponent>(OwningAvatar);
431   Вызывает SplineSegment->SetMobility( EComponentMobility::Movable )
432   Вызывает SplineSegment->SetCollisionEnabled( ECollisionEnabled::NoCollision )
433   Вызывает SplineSegment->SetbNeverNeedsCookedCollisionData( true )
434   Вызывает SplineSegment->SetSplineUpDir( FVector::UpVector, false )
436   Объявляет — UStaticMesh* StaticMesh = nullptr;
437   Если (i == 0)
439     Записывает в StaticMesh значение StartSplineMesh
441   Иначе
441     Если (i == NumLaserSplinePoints - 1)
443       Записывает в StaticMesh значение EndSplineMesh
445     Иначе
447       Записывает в StaticMesh значение MiddleSplineMesh
450   Вызывает SplineSegment->SetStaticMesh( StaticMesh )
451   Записывает в SplineSegment->bTickInEditor значение true
452   Записывает в SplineSegment->bCastDynamicShadow значение false
453   Записывает в SplineSegment->CastShadow значение false
454   Вызывает SplineSegment->SetMaterial( 0, LaserPointerMID )
455   Вызывает SplineSegment->SetMaterial( 1, TranslucentLaserPointerMID )
456   Вызывает SplineSegment->SetVisibility( true )
457   Вызывает SplineSegment->RegisterComponent()
459   Вызывает LaserSplineMeshComponents.Add( SplineSegment )
```

<a id="sym-1145268"></a>

## UVREditorInteractor::ReplaceHandMeshComponent

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 465 · function

```
void UVREditorInteractor::ReplaceHandMeshComponent(UStaticMesh * NewMesh,FVector MeshScale)
```

AST · строки 465–475

```
470 Вызывает HandMeshComponent->UnregisterComponent()
471 Вызывает HandMeshComponent->DestroyComponent()
472 Записывает в HandMeshComponent значение VRMode->CreateMotionControllerMesh(OwningAvatar, MotionControllerComponent, NewMesh)
473 Записывает в HandMeshBaseScale значение MeshScale
474 Вызывает SetHandMeshComponentProperties()
```

<a id="sym-1145269"></a>

## UVREditorInteractor::SetHandMeshComponentProperties

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 477 · function

```
void UVREditorInteractor::SetHandMeshComponentProperties()
```

AST · строки 477–499

```
479 Вызывает check(HandMeshComponent != nullptr)
481 Вызывает HandMeshComponent->SetCastShadow(false)
482 Вызывает HandMeshComponent->SetCollisionEnabled(ECollisionEnabled::PhysicsOnly)
483 Вызывает HandMeshComponent->SetCollisionResponseToAllChannels(ECR_Overlap)
484 Вызывает HandMeshComponent->SetGenerateOverlapEvents(true)
486 Записывает в HandMeshGripTransform значение FTransform::Identity
489 Если (GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetSystemName() == OpenXRDeviceType)
491   Объявляет — const FName GripSocket("OpenXrGrip");
492   Если (HandMeshComponent->DoesSocketExist(GripSocket))
494     Записывает в HandMeshGripTransform значение HandMeshComponent->GetSocketTransform(GripSocket, RTS_Component)
498 Вызывает UpdateHandMeshRelativeTransform()
```

<a id="sym-1145270"></a>

## UVREditorInteractor::UpdateHandMeshRelativeTransform_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 501 · function

```
void UVREditorInteractor::UpdateHandMeshRelativeTransform_Implementation()
```

AST · строки 501–508

```
504 Объявляет — const float WorldScaleFactor = WorldInteraction->GetWorldScaleFactor();
505 Объявляет — const FTransform ScaleTransform(FRotator::ZeroRotator, FVector::ZeroVector, HandMeshBaseScale / WorldScaleFactor);
506 Объявляет — const FTransform NewRelativeTransform = (ScaleTransform * HandMeshGripTransform).Inverse();
507 Вызывает HandMeshComponent->SetRelativeTransform(NewRelativeTransform)
```

<a id="sym-1145271"></a>

## UVREditorInteractor::Shutdown_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 510 · function

```
void UVREditorInteractor::Shutdown_Implementation()
```

AST · строки 510–532

```
512 Записывает в VRMode значение nullptr
513 Записывает в MotionControllerComponent значение nullptr
514 Записывает в HandMeshComponent значение nullptr
515 Записывает в LaserPointerMID значение nullptr
516 Записывает в TranslucentLaserPointerMID значение nullptr
517 Записывает в HoverMeshComponent значение nullptr
518 Записывает в HoverPointLightComponent значение nullptr
519 Записывает в HandMeshComponent значение nullptr
521 Перебор — for (auto& KeyAndValue : HelpLabels)
523   Объявляет — AFloatingText* FloatingText = KeyAndValue.Value;
524   Вызывает GetVRMode().DestroyTransientActor( FloatingText )
527 Вызывает HelpLabels.Empty()
529 Записывает в VRMode значение nullptr
531 Вызывает Super::Shutdown_Implementation()
```

<a id="sym-1145272"></a>

## UVREditorInteractor::GetControllerSide

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 534 · function

```
EControllerHand UVREditorInteractor::GetControllerSide() const
```

AST · строки 534–540

```
536 Объявляет — EControllerHand Hand = EControllerHand::Left;
537 Вызывает IMotionController::GetHandEnumForSourceName( ControllerMotionSource, Hand )
538 Возвращает Hand
```

<a id="sym-1145273"></a>

## UVREditorInteractor::GetControllerType

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 542 · function

```
EControllerType UVREditorInteractor::GetControllerType() const
```

AST · строки 542–545

```
544 Возвращает OverrideControllerType != EControllerType::Unknown ? OverrideControllerType : ControllerType
```

<a id="sym-1145274"></a>

## UVREditorInteractor::SetControllerType

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 547 · function

```
void UVREditorInteractor::SetControllerType(const EControllerType InControllerType)
```

AST · строки 547–551

```
549 Записывает в OverrideControllerType значение EControllerType::Unknown
550 Записывает в ControllerType значение InControllerType
```

<a id="sym-1145275"></a>

## UVREditorInteractor::TryOverrideControllerType

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 553 · function

```
bool UVREditorInteractor::TryOverrideControllerType(const EControllerType InControllerType)
```

AST · строки 553–562

```
555 Если (InControllerType != EControllerType::Unknown && OverrideControllerType != EControllerType::Unknown)
557   Возвращает false
560 Записывает в OverrideControllerType значение InControllerType
561 Возвращает true
```

<a id="sym-1145276"></a>

## UVREditorInteractor::Tick_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 564 · function

```
void UVREditorInteractor::Tick_Implementation(const float DeltaTime)
```

AST · строки 564–793

```
566 Вызывает Super::Tick_Implementation( DeltaTime )
569 Вызывает MotionControllerComponent->TickComponent( DeltaTime, ELevelTick::LEVELTICK_PauseTick, nullptr )
570 Вызывает LaserMotionControllerComponent->TickComponent( DeltaTime, ELevelTick::LEVELTICK_PauseTick, nullptr )
572 Вызывает UpdateHandMeshRelativeTransform()
574 Вызывает UpdateRadialMenuInput( DeltaTime )
577 Объявляет — const float WorldScaleFactor = WorldInteraction->GetWorldScaleFactor();
580 Если (bHaveMotionController)
582   Вызывает HandMeshComponent->SetVisibility( true )
584 Иначе
586   Вызывает HandMeshComponent->SetVisibility( false )
590 Объявляет — float LaserPointerRadius = VREd::LaserPointerRadius->GetFloat() * WorldScaleFactor;
591 Объявляет — float HoverMeshRadius = VREd::LaserPointerHoverBallRadius->GetFloat() * WorldScaleFactor;
595 Если (IsHoveringOverUI())
597   Обновляет LaserPointerRadius операцией *= с VREd::LaserRadiusScaleWhenOverUI->GetFloat()
598   Обновляет HoverMeshRadius операцией *= с VREd::HoverBallRadiusScaleWhenOverUI->GetFloat()
601 Объявляет — const bool bEvenIfBlocked = false;
604 Объявляет — const bool bDraggingWorld = (InteractorData.DraggingMode == EViewportInteractionDraggingMode::World || (GetOtherInteractor() != nullptr && GetOtherInteractor()->GetInteractorData().DraggingMode == EViewportInteractionDraggingMode::World && InteractorData.DraggingMode == EViewportInteractionDraggingMode::AssistingDrag));
607 Объявляет — FVector LaserPointerStart(0), LaserPointerEnd(0);
608 Объявляет — const bool bHasLaser = GetLaserPointer(/* Out */ LaserPointerStart, /* Out */ LaserPointerEnd, bEvenIfBlocked );
609 Если (bForceShowLaser || (bHasLaser && !bDraggingWorld))
612   Вызывает SetLaserVisibility( GetVRMode().IsActuallyUsingVR() )
620   Если (IsHoveringOverGizmo() || IsHoveringOverUI() || IsHovering())
624     Записывает в LaserPointerEnd значение GetHoverLocation()
627   Если (IsHovering() && !GetIsLaserBlocked())
629     Объявляет — const FVector DirectionTowardHoverLocation = (GetHoverLocation() - LaserPointerStart).GetSafeNormal();
632     Вызывает HoverMeshComponent->SetRelativeScale3D( FVector( HoverMeshRadius * 2.0f ) * (0.25f + 1.0f - this->GetSelectAndMoveTriggerValue() * 0.75f) )
633     Вызывает HoverMeshComponent->SetVisibility( true )
634     Вызывает HoverMeshComponent->SetWorldLocation( GetHoverLocation() )
637     Вызывает HoverPointLightComponent->SetVisibility( !IsHoveringOverUI() )
640     Вызывает HoverPointLightComponent->SetAttenuationRadius( VREd::LaserPointerLightRadius->GetFloat() * WorldScaleFactor )
643     Объявляет — const float PullBackAmount = VREd::LaserPointerLightPullBackDistance->GetFloat() * WorldInteraction->GetWorldScaleFactor();
644     Вызывает HoverPointLightComponent->SetWorldLocation( GetHoverLocation() - PullBackAmount * DirectionTowardHoverLocation )
646   Иначе
648     Вызывает HoverMeshComponent->SetVisibility( false )
649     Вызывает HoverPointLightComponent->SetVisibility( false )
652 Иначе
654   Вызывает SetLaserVisibility( false )
655   Вызывает HoverMeshComponent->SetVisibility( false )
656   Вызывает HoverPointLightComponent->SetVisibility( false )
663 Объявляет — float LaserPointerStartOffset = WorldScaleFactor * (GetVRMode().GetHMDDeviceType() == OculusDeviceType ? VREd::OculusLaserPointerStartOffset->GetFloat() : VREd::ViveLaserPointerStartOffset->GetFloat());
668 Если (LaserMotionControllerComponent)
670   Записывает в LaserPointerStartOffset значение 0.0f
674 Объявляет — FTransform InteractorTransform;
675 Объявляет — FVector InteractorForwardVector;
677 Если (GetTransformAndForwardVector( /* Out */ InteractorTransform, /* Out */ InteractorForwardVector))
679   Вызывает InteractorForwardVector.Normalize()
682   Записывает в LaserPointerStart значение InteractorTransform.GetLocation() + (InteractorForwardVector * LaserPointerStartOffset)
684   Вызывает UpdateSplineLaser(LaserPointerStart, LaserPointerEnd, InteractorForwardVector)
688 Записывает в bForceShowLaser значение false
693 Объявляет — FLinearColor ResultColor;
694 Объявляет — float CrawlSpeed = 0.0f;
695 Объявляет — float CrawlFade = 0.0f;
697 Если (ForceLaserColor.IsSet())
699   Записывает в ResultColor значение ForceLaserColor.GetValue()
700   Вызывает ForceLaserColor.Reset()
702 Иначе
704   Если (InteractorData.HoveringOverTransformGizmoComponent != nullptr)
706     Записывает в ResultColor значение WorldInteraction->GetColor( UViewportWorldInteraction::EColors::GizmoHover )
708   Иначе
710     Объявляет — const EViewportInteractionDraggingMode DraggingMode = GetDraggingMode();
711     Если (DraggingMode == EViewportInteractionDraggingMode::World || (DraggingMode == EViewportInteractionDraggingMode::AssistingDrag && GetOtherInteractor() != nullptr && GetOtherInteractor()->GetDraggingMode() == EViewportInteractionDraggingMode::World))
715       Записывает в CrawlFade значение 1.0f
716       Записывает в CrawlSpeed значение 5.0f
717       Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::WorldDraggingColor )
719     Иначе
719       Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact || DraggingMode == EViewportInteractionDraggingMode::Material || DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || DraggingMode == EViewportInteractionDraggingMode::AssistingDrag)
724         Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::SelectionColor )
726       Иначе
726         Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo)
728           Записывает в ResultColor значение WorldInteraction->GetColor( UViewportWorldInteraction::EColors::GizmoHover )
730         Иначе
730           Если (DraggingMode == EViewportInteractionDraggingMode::Interactable || (GetVRMode().GetUISystem().IsInteractorDraggingDockUI( this ) && GetVRMode().GetUISystem().IsDraggingDockUI()))
733             Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::UIColor )
735           Иначе
735             Если (GetLastHoverComponent() != nullptr && GetLastHoverComponent()->GetOwner() != nullptr && GetLastHoverComponent()->GetOwner()->IsA( AVREditorDockableWindow::StaticClass() ))
737               Объявляет — AVREditorDockableWindow* HoveredDockWindow = Cast<AVREditorDockableWindow>( GetLastHoverComponent()->GetOwner() );
738               Если (HoveredDockWindow && HoveredDockWindow->GetSelectionBarMeshComponent() == GetLastHoverComponent())
740                 Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::UIColor )
742               Иначе
744                 Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::DefaultColor )
747             Иначе
747               Если (GetControllerType() == EControllerType::Laser && VRMode->IsAimingTeleport())
749                 Записывает в CrawlFade значение 1.0f
750                 Записывает в CrawlSpeed значение 5.0f
751                 Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::WorldDraggingColor )
753               Иначе
753                 Если (GetControllerType() == EControllerType::UI)
755                   Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::UIColor )
757                 Иначе
757                   Если (IsHoveringOverSelectedActor())
759                     Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::SelectionColor )
761                   Иначе
763                     Записывает в ResultColor значение GetVRMode().GetColor( UVREditorMode::EColors::DefaultColor )
768 Вызывает SetLaserVisuals( ResultColor, CrawlFade, CrawlSpeed )
771 Вызывает UpdateHelpLabels()
774 Если (GetControllerType() == EControllerType::UI)
776   Если (GetOtherInteractor() && (GetOtherInteractor()->GetDraggingMode() == EViewportInteractionDraggingMode::TransformablesFreely))
779     Вызывает TryOverrideControllerType( EControllerType::AssistingLaser )
784 Иначе
784   Если (GetControllerType() == EControllerType::AssistingLaser)
786     Если (GetOtherInteractor() && !(GetOtherInteractor()->GetDraggingMode() == EViewportInteractionDraggingMode::TransformablesFreely || GetOtherInteractor()->GetInteractorData().bWasAssistingDrag))
790       Вызывает TryOverrideControllerType( EControllerType::Unknown )
```

<a id="sym-1145277"></a>

## UVREditorInteractor::GetHMDDeviceType

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 795 · function

```
FName UVREditorInteractor::GetHMDDeviceType() const
```

AST · строки 795–798

```
797 Возвращает GetVRMode().GetHMDDeviceType()
```

<a id="sym-1145278"></a>

## UVREditorInteractor::CalculateDragRay

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 800 · function

```
void UVREditorInteractor::CalculateDragRay(double & InOutDragRayLength,double & InOutDragRayVelocity)
```

AST · строки 800–867

```
802 Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FPlatformTime::Seconds() );
803 Объявляет — const float WorldScaleFactor = WorldInteraction->GetWorldScaleFactor();
807 Если (bIsTrackpadPositionValid[1])
809   Объявляет — const bool bIsAbsolute = (GetVRMode().GetHMDDeviceType() == SteamVRDeviceType);
810   Объявляет — float SlideDelta = GetTrackpadSlideDelta() * WorldScaleFactor;
812   Если (!FMath::IsNearlyZero( SlideDelta ))
814     Обновляет InOutDragRayLength операцией += с SlideDelta
816     Записывает в InOutDragRayVelocity значение 0.0f
819     Если (bIsAbsolute && FMath::Abs( SlideDelta ) >= VREd::MinVelocityForInertia->GetFloat() * WorldScaleFactor)
822       Если (CurrentTime - LastTrackpadPositionUpdateTime <= FTimespan::FromSeconds( 1.0f / 30.0f ))
824         Записывает в InOutDragRayVelocity значение SlideDelta
829     Если (InOutDragRayLength < 0.0f)
831       Записывает в InOutDragRayLength значение 0.0f
832       Записывает в InOutDragRayVelocity значение 0.0f
836     Если (InteractorData.DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact && !FMath::IsNearlyZero( SlideDelta, VREd::TrackpadStopImpactAtLaserBuffer->GetFloat() ))
838       Записывает в InteractorData.DraggingMode значение EViewportInteractionDraggingMode::TransformablesFreely
842 Иначе
844   Если (!FMath::IsNearlyZero( InOutDragRayVelocity ))
847     Обновляет InOutDragRayLength операцией += с InOutDragRayVelocity
850     Если (InOutDragRayLength < 0.0f)
852       Записывает в InOutDragRayLength значение 0.0f
853       Записывает в InOutDragRayVelocity значение 0.0f
857     Объявляет — FVector RayVelocityVector( InOutDragRayVelocity, 0.0f, 0.0f );
858     Объявляет — const bool bVelocitySensitive = true;
859     Вызывает WorldInteraction->ApplyVelocityDamping( RayVelocityVector, bVelocitySensitive )
860     Записывает в InOutDragRayVelocity значение RayVelocityVector.X
862   Иначе
864     Записывает в InOutDragRayVelocity значение 0.0f
```

<a id="sym-1145279"></a>

## UVREditorInteractor::GetHitResultFromLaserPointer

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 869 · function

```
FHitResult UVREditorInteractor::GetHitResultFromLaserPointer(TArray<AActor * > * OptionalListOfIgnoredActors,const EHitResultGizmoFilterMode GizmoFilterMode,TArray<UClass * > * ObjectsInFrontOfGizmo,const bool bEvenIfBlocked,const float LaserLengthOverride)
```

AST · строки 869–899

```
872 Объявляет — static TArray<AActor*> IgnoredActors;
873 Вызывает IgnoredActors.Reset()
874 Если (OptionalListOfIgnoredActors == nullptr)
876   Записывает в OptionalListOfIgnoredActors значение &IgnoredActors
880 Если (GetDraggingMode() == EViewportInteractionDraggingMode::TransformablesAtLaserImpact)
882   Цикл — for (TActorIterator<AVREditorFloatingUI> UIActorIt( WorldInteraction->GetWorld(), AVREditorFloatingUI::StaticClass() ); UIActorIt; ++UIActorIt)
884     Вызывает OptionalListOfIgnoredActors->Add( *UIActorIt )
888 Объявляет — static TArray<UClass*> PriorityOverGizmoObjects;
889 Вызывает PriorityOverGizmoObjects.Reset()
890 Если (ObjectsInFrontOfGizmo == nullptr)
892   Записывает в ObjectsInFrontOfGizmo значение &PriorityOverGizmoObjects
895 Вызывает ObjectsInFrontOfGizmo->Add( AVREditorDockableWindow::StaticClass() )
896 Вызывает ObjectsInFrontOfGizmo->Add( AVREditorFloatingUI::StaticClass() )
898 Возвращает UViewportInteractor::GetHitResultFromLaserPointer( OptionalListOfIgnoredActors, GizmoFilterMode, ObjectsInFrontOfGizmo, bEvenIfBlocked, LaserLengthOverride )
```

<a id="sym-1145280"></a>

## UVREditorInteractor::PreviewInputKey

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 901 · function

```
void UVREditorInteractor::PreviewInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

AST · строки 901–968

```
903 Если (bIsScrubbingSequence && GetControllerType() == EControllerType::UI && Action.ActionType == ViewportWorldActionTypes::SelectAndMove && Action.Event == IE_Pressed)
908   Вызывает ToggleSequencerScrubbingMode()
909   Вызывает GetVRMode().GetUISystem().TryToSpawnRadialMenu( this, true )
913 Если (Action.ActionType == VRActionTypes::Touch)
915   Если (Event == IE_Pressed)
918     Записывает в InitialTouchPosition значение TrackpadPosition
920   Иначе
920     Если (Event == IE_Released)
922       Записывает в bIsTrackpadPositionValid[0] значение false
923       Записывает в bIsTrackpadPositionValid[1] значение false
926       Объявляет — const FVector2D SwipeDelta = LastTrackpadPosition - InitialTouchPosition;
927       Объявляет — const float AbsSwipeDeltaX = FMath::Abs( (float)SwipeDelta.X );
928       Объявляет — const float AbsSwipeDeltaY = FMath::Abs( (float)SwipeDelta.Y );
929       Если (!FMath::IsNearlyZero( SwipeDelta.X, 1.0f ) && AbsSwipeDeltaX > AbsSwipeDeltaY)
931         Если (SwipeDelta.X > 0)
933           Записывает в LastSwipe значение ETouchSwipeDirection::Right
934           Если (bIsUndoRedoSwipeEnabled)
936             Вызывает UndoRedoFromSwipe( LastSwipe )
939         Иначе
939           Если (SwipeDelta.X < 0)
941             Записывает в LastSwipe значение ETouchSwipeDirection::Left
942             Если (bIsUndoRedoSwipeEnabled)
944               Вызывает UndoRedoFromSwipe( LastSwipe )
948       Иначе
948         Если (!FMath::IsNearlyZero( SwipeDelta.Y, 1.0f ))
950           Если (SwipeDelta.Y > 0)
952             Записывает в LastSwipe значение ETouchSwipeDirection::Up
954           Иначе
954             Если (SwipeDelta.Y < 0)
956               Записывает в LastSwipe значение ETouchSwipeDirection::Down
962 Записывает в ActionKeysPressed.FindOrAdd(Action.ActionType) значение (Event == IE_Released) ? false : true
964 Если (!bOutWasHandled)
966   Вызывает Super::PreviewInputKey( ViewportClient, Action, Key, Event, bOutWasHandled )
```

<a id="sym-1145281"></a>

## UVREditorInteractor::HandleInputKey

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 970 · function

```
void UVREditorInteractor::HandleInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

AST · строки 970–1003

```
972 Если (!bOutWasHandled && Action.ActionType == VRActionTypes::ConfirmRadialSelection)
974   Записывает в bOutWasHandled значение true
975   Объявляет — const EViewportInteractionDraggingMode DraggingMode = GetDraggingMode();
977   Если (Event == IE_Pressed)
980     Если (!IsCarrying() && DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely)
982       Объявляет — FVector PlaceAt = GetHoverLocation();
983       Объявляет — const bool bIsPlacingActors = true;
984       Объявляет — const bool bAllowInterpolationWhenPlacing = true;
985       Объявляет — const bool bShouldUseLaserImpactDrag = true;
986       Объявляет — const bool bStartTransaction = true;
987       Объявляет — const bool bWithGrabberSphere = false;
988       Вызывает WorldInteraction->StartDragging( this, WorldInteraction->GetTransformGizmoActor()->GetRootComponent(), PlaceAt, bIsPlacingActors, bAllowInterpolationWhenPlacing, bShouldUseLaserImpactDrag, bStartTransaction, bWithGrabberSphere )
991   Иначе
991     Если (Event == IE_Released)
994       Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact)
996         Вызывает SetDraggingMode( EViewportInteractionDraggingMode::TransformablesFreely )
1001 Вызывает ApplyButtonPressColors( Action )
1002 Вызывает Super::HandleInputKey( ViewportClient, Action, Key, Event, bOutWasHandled )
```

<a id="sym-1145282"></a>

## UVREditorInteractor::HandleInputAxis

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1006 · function

```
void UVREditorInteractor::HandleInputAxis(FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const float Delta,const float DeltaTime,bool & bOutWasHandled)
```

AST · строки 1006–1179

```
1008 Объявляет — const FName HmdDeviceType = GetHMDDeviceType();
1010 Если (!bOutWasHandled && Action.ActionType == TriggerAxis)
1012   Объявляет — const float TriggerPressedThreshold = (HmdDeviceType == OculusDeviceType) ? GetDefault<UVRModeSettings>()->TriggerPressedThreshold_Rift : GetDefault<UVRModeSettings>()->TriggerPressedThreshold_Vive;
1013   Объявляет — const float TriggerDeadZone = (HmdDeviceType == OculusDeviceType) ? VREd::TriggerDeadZone_Rift->GetFloat() : VREd::TriggerDeadZone_Vive->GetFloat();
1018   Записывает в SelectAndMoveTriggerValue значение Delta
1020   Если (!bIsTriggerPressed && // Don't fire if we are already pressed
				bHasTriggerBeenReleasedSinceLastPress &&	// Only if we've been fully released since the last time we fired Delta >= TriggerPressedThreshold)
1024     Записывает в bIsTriggerPressed значение true
1025     Записывает в bHasTriggerBeenReleasedSinceLastPress значение false
1027     Объявляет — const EInputEvent InputEvent = IE_Pressed;
1028     Объявляет — const bool bWasLightPressHandled = UViewportInteractor::HandleInputKey( ViewportClient, ControllerMotionSource == IMotionController::LeftHandSourceId ? MotionController_Left_PressedTriggerAxis : MotionController_Right_PressedTriggerAxis, InputEvent );
1030   Иначе
1030     Если (bIsTriggerPressed && Delta < TriggerPressedThreshold)
1032       Записывает в bIsTriggerPressed значение false
1035       Объявляет — const EInputEvent InputEvent = IE_Released;
1036       Объявляет — const bool bWasLightReleaseHandled = UViewportInteractor::HandleInputKey( ViewportClient, ControllerMotionSource == IMotionController::LeftHandSourceId ? MotionController_Left_PressedTriggerAxis : MotionController_Right_PressedTriggerAxis, InputEvent );
1040   Если (!bHasTriggerBeenReleasedSinceLastPress && Delta < TriggerDeadZone)
1042     Записывает в bHasTriggerBeenReleasedSinceLastPress значение true
1047   Объявляет — const float TriggerFullyPressedThreshold = (HmdDeviceType == OculusDeviceType) ? VREd::TriggerFullyPressedThreshold_Rift->GetFloat() : VREd::TriggerFullyPressedThreshold_Vive->GetFloat();
1049   Если (!bIsTriggerFullyPressed && // Don't fire if we are already pressed Delta >= TriggerFullyPressedThreshold)
1052     Записывает в bIsTriggerFullyPressed значение true
1054     Объявляет — const EInputEvent InputEvent = IE_Pressed;
1055     Вызывает UViewportInteractor::HandleInputKey( ViewportClient, ControllerMotionSource == IMotionController::LeftHandSourceId ? MotionController_Left_FullyPressedTriggerAxis : MotionController_Right_FullyPressedTriggerAxis, InputEvent )
1057   Иначе
1057     Если (bIsTriggerFullyPressed && Delta < TriggerPressedThreshold)
1059       Записывает в bIsTriggerFullyPressed значение false
1061       Объявляет — const EInputEvent InputEvent = IE_Released;
1062       Вызывает UViewportInteractor::HandleInputKey( ViewportClient, ControllerMotionSource == IMotionController::LeftHandSourceId ? MotionController_Left_FullyPressedTriggerAxis : MotionController_Right_FullyPressedTriggerAxis, InputEvent )
1067 Если (!bOutWasHandled)
1069   Если (Delta != 0)
1071     Если (Action.ActionType == VRActionTypes::TrackpadPositionX)
1073       Записывает в LastTrackpadPosition.X значение bIsTrackpadPositionValid[0] ? TrackpadPosition.X : Delta
1074       Записывает в LastTrackpadPositionUpdateTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
1075       Записывает в TrackpadPosition.X значение Delta
1076       Записывает в bIsTrackpadPositionValid[0] значение true
1079     Если (Action.ActionType == VRActionTypes::TrackpadPositionY)
1081       Объявляет — float DeltaAxis = Delta;
1082       Если (VREd::InvertTrackpadVertical->GetInt() != 0)
1084         Записывает в DeltaAxis значение -DeltaAxis
1087       Записывает в LastTrackpadPosition.Y значение bIsTrackpadPositionValid[1] ? TrackpadPosition.Y : DeltaAxis
1088       Записывает в LastTrackpadPositionUpdateTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
1089       Записывает в TrackpadPosition.Y значение DeltaAxis
1090       Записывает в bIsTrackpadPositionValid[1] значение true
1096 Если (Action.ActionType == TrackpadPositionX || Action.ActionType == TrackpadPositionY)
1098   Объявляет — const bool bTrackpadValid = bIsTrackpadPositionValid[0] && bIsTrackpadPositionValid[1];
1099   Если (VRMode->NeedsSyntheticDpad() && bTrackpadValid)
1102     Объявляет — const float WedgeAngle = 3.0f * UE_PI / 4.0f;
1103     Объявляет — const float CenterRegion = 0.75f;
1105     Объявляет — const float WedgeHalfAngle = WedgeAngle / 2.0f;
1107     Операция — enum EDpadDirection { Up, Down, Left, Right, }
1115     Объявляет — const float Magnitude = (float) TrackpadPosition.Size();
1116     Объявляет — const float Angle = FMath::Atan2((float)TrackpadPosition.Y, (float)TrackpadPosition.X);
1118     Объявляет — auto IsDpadDirectionPressed = [&](EDpadDirection Dir) -> bool { if (Magnitude <= CenterRegion) { return false; } switch (Dir) { case Up: return Angle >= (UE_PI * .5f - WedgeHalfAngle) && Angle <= (UE_PI * .5f + WedgeHalfAngle); case Down: return Angle >= (-UE_PI * .5f - WedgeHalfAngle) && Angle <= (-UE_PI * .5f + WedgeHalfAngle); case Left: return Angle >= (UE_PI - WedgeHalfAngle) || Angle <= (-UE_PI + WedgeHalfAngle); case Right: return Angle >= (-WedgeHalfAngle) && Angle <= (WedgeHalfAngle); default: checkNoEntry(); return false; } };
1135     Объявляет — auto CheckSendDpadKeyEvent = [&](EDpadDirection Dir) { FName ActionName; switch (Dir) { case Up: ActionName = VRActionTypes::TrackpadUp; break; case Down: ActionName = VRActionTypes::TrackpadDown; break; case Left: ActionName = VRActionTypes::TrackpadLeft; break; case Right: ActionName = VRActionTypes::TrackpadRight; break; default: checkNoEntry(); return; } const bool bWasPressed = IsActionKeyPressed(ActionName); const bool bPressedNow = IsDpadDirectionPressed(Dir); if (bPressedNow != bWasPressed) { FKey InputKey; for (const TPair<FKey, FViewportActionKeyInput>& ActionPair : KeyToActionMap) { if (ActionPair.Value.ActionType == ActionName) { InputKey = ActionPair.Key; } } if (ensure(InputKey.IsValid())) { const EInputEvent InputEvent = bPressedNow ? IE_Pressed : IE_Released; UE_LOGF(LogVREditor, Verbose, "Synthesized D-pad event: Key %ls %ls", *InputKey.ToString(), InputEvent == IE_Pressed ? TEXT("pressed") : TEXT("released")); UViewportInteractor::HandleInputKey(ViewportClient, InputKey, InputEvent); } } };
1171     Вызывает CheckSendDpadKeyEvent(Up)
1172     Вызывает CheckSendDpadKeyEvent(Down)
1173     Вызывает CheckSendDpadKeyEvent(Left)
1174     Вызывает CheckSendDpadKeyEvent(Right)
1178 Вызывает Super::HandleInputAxis( ViewportClient, Action, Key, Delta, DeltaTime, bOutWasHandled )
```

<a id="sym-1145283"></a>

## UVREditorInteractor::HandleInputAxis::__anon8d092d1e0102

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1119 · function

```
bool UVREditorInteractor::HandleInputAxis::__anon8d092d1e0102(EDpadDirection Dir)
```

Лямбда AST · строки 1119–1133

```
1118 Захват лямбды — [&]
1120 Если (Magnitude <= CenterRegion)
1122   Возвращает false
1125 Выбор ветви — switch (Dir)
1127   Ветка Up
1127     Возвращает Angle >= (UE_PI * .5f - WedgeHalfAngle) && Angle <= (UE_PI * .5f + WedgeHalfAngle)
1128   Ветка Down
1128     Возвращает Angle >= (-UE_PI * .5f - WedgeHalfAngle) && Angle <= (-UE_PI * .5f + WedgeHalfAngle)
1129   Ветка Left
1129     Возвращает Angle >= (UE_PI - WedgeHalfAngle) || Angle <= (-UE_PI + WedgeHalfAngle)
1130   Ветка Right
1130     Возвращает Angle >= (-WedgeHalfAngle) && Angle <= (WedgeHalfAngle)
1131   Ветка default
1131     Вызывает checkNoEntry()
1131     Возвращает false
```

<a id="sym-1145284"></a>

## UVREditorInteractor::HandleInputAxis::__anon8d092d1e0202

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1136 · function

```
UVREditorInteractor::HandleInputAxis::__anon8d092d1e0202(EDpadDirection Dir)
```

Лямбда AST · строки 1136–1169

```
1135 Захват лямбды — [&]
1137 Объявляет — FName ActionName;
1138 Выбор ветви — switch (Dir)
1140   Ветка Up
1140     Записывает в ActionName значение VRActionTypes::TrackpadUp
1140     Выходит из ближайшего цикла или switch — break;
1141   Ветка Down
1141     Записывает в ActionName значение VRActionTypes::TrackpadDown
1141     Выходит из ближайшего цикла или switch — break;
1142   Ветка Left
1142     Записывает в ActionName значение VRActionTypes::TrackpadLeft
1142     Выходит из ближайшего цикла или switch — break;
1143   Ветка Right
1143     Записывает в ActionName значение VRActionTypes::TrackpadRight
1143     Выходит из ближайшего цикла или switch — break;
1144   Ветка default
1144     Вызывает checkNoEntry()
1144     Завершает вызов без значения
1147 Объявляет — const bool bWasPressed = IsActionKeyPressed(ActionName);
1148 Объявляет — const bool bPressedNow = IsDpadDirectionPressed(Dir);
1150 Если (bPressedNow != bWasPressed)
1152   Объявляет — FKey InputKey;
1153   Перебор — for (const TPair<FKey, FViewportActionKeyInput>& ActionPair : KeyToActionMap)
1155     Если (ActionPair.Value.ActionType == ActionName)
1157       Записывает в InputKey значение ActionPair.Key
1161   Если (ensure(InputKey.IsValid()))
1163     Объявляет — const EInputEvent InputEvent = bPressedNow ? IE_Pressed : IE_Released;
1164     Вызывает UE_LOGF(LogVREditor, Verbose, "Synthesized D-pad event: Key %ls %ls", *InputKey.ToString(), InputEvent == IE_Pressed ? TEXT("pressed") : TEXT("released"))
1166     Вызывает UViewportInteractor::HandleInputKey(ViewportClient, InputKey, InputEvent)
```

<a id="sym-1145285"></a>

## UVREditorInteractor::ToggleSequencerScrubbingMode

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1181 · function

```
void UVREditorInteractor::ToggleSequencerScrubbingMode()
```

AST · строки 1181–1184

```
1183 Записывает в bIsScrubbingSequence значение !bIsScrubbingSequence
```

<a id="sym-1145286"></a>

## UVREditorInteractor::IsScrubbingSequencer

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1186 · function

```
bool UVREditorInteractor::IsScrubbingSequencer() const
```

AST · строки 1186–1189

```
1188 Возвращает bIsScrubbingSequence
```

<a id="sym-1145287"></a>

## UVREditorInteractor::GetMotionControllerComponent

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1191 · function

```
class:UMotionControllerComponent * UVREditorInteractor::GetMotionControllerComponent() const
```

AST · строки 1191–1194

```
1193 Возвращает MotionControllerComponent
```

<a id="sym-1145288"></a>

## UVREditorInteractor::SetControllerHandSide

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1196 · function

```
void UVREditorInteractor::SetControllerHandSide(const FName InControllerHandSide)
```

Выполняет присваивание ControllerMotionSource из InControllerHandSide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1196–1199

```
1198 Записывает в ControllerMotionSource значение InControllerHandSide
```

<a id="sym-1145289"></a>

## UVREditorInteractor::GetControllerHandSide

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1201 · function

```
FName UVREditorInteractor::GetControllerHandSide() const
```

AST · строки 1201–1204

```
1203 Возвращает ControllerMotionSource
```

<a id="sym-1145290"></a>

## UVREditorInteractor::ResetHoverState

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1206 · function

```
void UVREditorInteractor::ResetHoverState()
```

AST · строки 1206–1210

```
1208 Вызывает Super::ResetHoverState()
1209 Записывает в bIsHoveringOverUI значение false
```

<a id="sym-1145291"></a>

## UVREditorInteractor::GetSlideDelta_Implementation

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1212 · function

```
float UVREditorInteractor::GetSlideDelta_Implementation() const
```

Возвращает результат GetTrackpadSlideDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1215

```
1214 Возвращает GetTrackpadSlideDelta()
```

<a id="sym-1145292"></a>

## UVREditorInteractor::PlayHapticEffect

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1217 · function

```
void UVREditorInteractor::PlayHapticEffect(const float Strength)
```

AST · строки 1217–1232

```
1219 Объявляет — IInputInterface* InputInterface = FSlateApplication::Get().GetInputInterface();
1220 Если (InputInterface)
1222   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1225   Объявляет — FForceFeedbackValues ForceFeedbackValues;
1226   Записывает в ForceFeedbackValues.LeftLarge значение ControllerMotionSource == IMotionController::LeftHandSourceId ? Strength : 0
1227   Записывает в ForceFeedbackValues.RightLarge значение ControllerMotionSource == IMotionController::RightHandSourceId ? Strength : 0
1230   Вызывает InputInterface->SetForceFeedbackChannelValues( WorldInteraction->GetMotionControllerID(), ForceFeedbackValues )
```

<a id="sym-1145293"></a>

## UVREditorInteractor::SetForceShowLaser

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1234 · function

```
void UVREditorInteractor::SetForceShowLaser(const bool bInForceShow)
```

Выполняет присваивание bForceShowLaser из bInForceShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1234–1237

```
1236 Записывает в bForceShowLaser значение bInForceShow
```

<a id="sym-1145294"></a>

## UVREditorInteractor::IsCarrying

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1239 · function

```
bool UVREditorInteractor::IsCarrying() const
```

AST · строки 1239–1244

```
1241 Объявляет — const TArray<TUniquePtr<class FViewportTransformable>>& Transformables = VRMode->GetWorldInteraction().GetTransformables();
1242 Объявляет — const bool bCanBeCarried = Transformables.Num() == 1 && Transformables[0].Get()->ShouldBeCarried();
1243 Возвращает (bCanBeCarried && GetDraggingMode() == EViewportInteractionDraggingMode::TransformablesFreely)
```

<a id="sym-1145295"></a>

## UVREditorInteractor::GetTrackpadSlideDelta

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1246 · function

```
float UVREditorInteractor::GetTrackpadSlideDelta(const bool Axis) const
```

AST · строки 1246–1269

```
1248 Если (IsCarrying())
1250   Возвращает 0.0f
1253 Объявляет — const bool bIsAbsolute = (GetVRMode().GetHMDDeviceType() == SteamVRDeviceType);
1254 Объявляет — float SlideDelta = 0.0f;
1255 Если (IsActionKeyPressed(VRActionTypes::Touch) || !bIsAbsolute)
1257   Если (bIsAbsolute)
1259     Записывает в SlideDelta значение (float) ((TrackpadPosition[Axis] - LastTrackpadPosition[Axis]) * VREd::TrackpadAbsoluteDragSpeed->GetFloat())
1261   Иначе
1263     Записывает в SlideDelta значение (float) (TrackpadPosition[Axis] * VREd::TrackpadRelativeDragSpeed->GetFloat())
1267 Возвращает SlideDelta
```

<a id="sym-1145296"></a>

## UVREditorInteractor::IsActionKeyPressed

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1272 · function

```
bool UVREditorInteractor::IsActionKeyPressed(FName ActionName) const
```

AST · строки 1272–1280

```
1274 Если (const bool* bResult = ActionKeysPressed.Find(ActionName))
1276   Возвращает *bResult
1279 Возвращает false
```

<a id="sym-1145297"></a>

## UVREditorInteractor::PollInput

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1283 · function

```
void UVREditorInteractor::PollInput()
```

AST · строки 1283–1313

```
1285 Записывает в bHaveMotionController значение false
1286 Записывает в InteractorData.LastTransform значение InteractorData.Transform
1287 Записывает в InteractorData.LastRoomSpaceTransform значение InteractorData.RoomSpaceTransform
1290 Объявляет — TArray<IMotionController*> MotionControllers = IModularFeatures::Get().GetModularFeatureImplementations<IMotionController>( IMotionController::GetModularFeatureName() );
1291 Перебор — for (auto MotionController : MotionControllers) // @todo viewportinteraction: Needs support for multiple pairs of motion controllers
1293   Если (MotionController != nullptr)
1295     Объявляет — FVector Location = FVector::ZeroVector;
1296     Объявляет — FRotator Rotation = FRotator::ZeroRotator;
1297     Объявляет — float WorldScale = 100.0f;
1298     Если (VRMode != nullptr)
1300       Записывает в WorldScale значение GetVRMode().GetWorldScaleFactor() *100.0f
1303     Объявляет — const FName MotionSource = LaserMotionControllerComponent ? LaserMotionControllerComponent->MotionSource : ControllerMotionSource;
1304     Если (MotionController->GetControllerOrientationAndPosition( WorldInteraction->GetMotionControllerID(), MotionSource,/* Out */ Rotation, /* Out */ Location, WorldScale ))
1306       Записывает в bHaveMotionController значение true
1307       Записывает в InteractorData.RoomSpaceTransform значение FTransform( Rotation.Quaternion(), Location, FVector( 1.0f ) )
1308       Записывает в InteractorData.Transform значение InteractorData.RoomSpaceTransform * WorldInteraction->GetRoomTransform()
1309       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1145298"></a>

## UVREditorInteractor::GetTransformAndForwardVector

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1316 · function

```
bool UVREditorInteractor::GetTransformAndForwardVector(FTransform & OutHandTransform,FVector & OutForwardVector) const
```

AST · строки 1316–1341

```
1318 Если (bHaveMotionController)
1320   Если (LaserMotionControllerComponent)
1322     Записывает в OutHandTransform значение InteractorData.Transform
1323     Записывает в OutForwardVector значение InteractorData.Transform.TransformVector(FVector::ForwardVector)
1325   Иначе
1327     Объявляет — const float LaserPointerRotationOffset = GetHMDDeviceType() == OculusDeviceType ? VREd::OculusLaserPointerRotationOffset->GetFloat() : VREd::ViveLaserPointerRotationOffset->GetFloat();
1331     Записывает в OutHandTransform значение InteractorData.Transform
1332     Записывает в OutForwardVector значение OutHandTransform.GetRotation() .RotateVector(FRotator(LaserPointerRotationOffset, 0.0f, 0.0f) .RotateVector(FVector::ForwardVector))
1337   Возвращает true
1340 Возвращает false
```

<a id="sym-1145299"></a>

## UVREditorInteractor::ApplyButtonPressColors

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1345 · function

```
void UVREditorInteractor::ApplyButtonPressColors(const FViewportActionKeyInput & Action)
```

AST · строки 1345–1384

```
1347 Объявляет — const float PressStrength = 10.0f;
1348 Объявляет — const FName ActionType = Action.ActionType;
1349 Объявляет — const EInputEvent Event = Action.Event;
1352 Если (ActionType == ViewportWorldActionTypes::SelectAndMove)
1354   Объявляет — static FName StaticTriggerParameter( "B1" );
1355   Вызывает SetMotionControllerButtonPressedVisuals( Event, StaticTriggerParameter, PressStrength )
1359 Если (ActionType == ViewportWorldActionTypes::WorldMovement)
1361   Объявляет — static FName StaticShoulderParameter( "B2" );
1362   Вызывает SetMotionControllerButtonPressedVisuals( Event, StaticShoulderParameter, PressStrength )
1366 Если (ActionType == VRActionTypes::ConfirmRadialSelection)
1368   Объявляет — static FName StaticTrackpadParameter( "B3" );
1369   Вызывает SetMotionControllerButtonPressedVisuals( Event, StaticTrackpadParameter, PressStrength )
1373 Если (ActionType == VRActionTypes::Modifier)
1375   Объявляет — static FName StaticModifierParameter( "B4" );
1376   Вызывает SetMotionControllerButtonPressedVisuals( Event, StaticModifierParameter, PressStrength )
1379 Если (ActionType == VRActionTypes::Modifier2)
1381   Объявляет — static FName StaticModifierParameter( "B5" );
1382   Вызывает SetMotionControllerButtonPressedVisuals( Event, StaticModifierParameter, PressStrength )
```

<a id="sym-1145300"></a>

## UVREditorInteractor::SetMotionControllerButtonPressedVisuals

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1386 · function

```
void UVREditorInteractor::SetMotionControllerButtonPressedVisuals(const EInputEvent Event,const FName & ParameterName,const float PressStrength)
```

AST · строки 1386–1396

```
1388 Если (Event == IE_Pressed)
1390   Вызывает HandMeshMID->SetScalarParameterValue( ParameterName, PressStrength )
1392 Иначе
1392   Если (Event == IE_Released)
1394     Вызывает HandMeshMID->SetScalarParameterValue( ParameterName, 0.0f )
```

<a id="sym-1145301"></a>

## UVREditorInteractor::ShowHelpForHand

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1398 · function

```
void UVREditorInteractor::ShowHelpForHand(const bool bShowIt)
```

AST · строки 1398–1488

```
1400 Если (bShowIt != bWantHelpLabels)
1402   Записывает в bWantHelpLabels значение bShowIt
1404   Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FApp::GetCurrentTime() );
1405   Объявляет — const FTimespan TimeSinceStartedFadingOut = CurrentTime - HelpLabelShowOrHideStartTime;
1406   Объявляет — const FTimespan HelpLabelFadeDuration = FTimespan::FromSeconds( VREd::HelpLabelFadeDuration->GetFloat() );
1409   Если (TimeSinceStartedFadingOut < HelpLabelFadeDuration)
1412     Записывает в HelpLabelShowOrHideStartTime значение CurrentTime - (HelpLabelFadeDuration - TimeSinceStartedFadingOut)
1414   Иначе
1416     Записывает в HelpLabelShowOrHideStartTime значение FTimespan::FromSeconds( FApp::GetCurrentTime() )
1419   Если (bShowIt && HelpLabels.Num() == 0)
1421     Перебор — for (const auto& KeyToAction : KeyToActionMap)
1423       Объявляет — const FKey Key = KeyToAction.Key;
1424       Объявляет — const FViewportActionKeyInput& Action = KeyToAction.Value;
1426       Объявляет — UStaticMeshSocket* Socket = FindMeshSocketForKey( HandMeshComponent->GetStaticMesh(), Key );
1427       Если (Socket != nullptr)
1429         Объявляет — FText LabelText;
1430         Объявляет — FString ComponentName;
1432         Если (Action.ActionType == VRActionTypes::Modifier)
1434           Записывает в LabelText значение LOCTEXT( "ModifierHelp", "Modifier" )
1435           Записывает в ComponentName значение TEXT( "ModifierHelp" )
1437         Иначе
1437           Если (Action.ActionType == ViewportWorldActionTypes::WorldMovement)
1439             Записывает в LabelText значение LOCTEXT( "WorldMovementHelp", "Move World" )
1440             Записывает в ComponentName значение TEXT( "WorldMovementHelp" )
1442           Иначе
1442             Если (Action.ActionType == ViewportWorldActionTypes::SelectAndMove_FullyPressed)
1444               Записывает в LabelText значение LOCTEXT( "SelectAndMove_FullyPressedHelp", "Select & Move" )
1445               Записывает в ComponentName значение TEXT( "SelectAndMove_FullyPressedHelp" )
1447             Иначе
1447               Если (Action.ActionType == ViewportWorldActionTypes::SelectAndMove)
1449                 Записывает в LabelText значение LOCTEXT( "SelectAndMove_Help", "Select & Move" )
1450                 Записывает в ComponentName значение TEXT( "SelectAndMove_Help" )
1452               Иначе
1452                 Если (Action.ActionType == VRActionTypes::Touch)
1454                   Записывает в LabelText значение LOCTEXT( "TouchHelp", "Slide" )
1455                   Записывает в ComponentName значение TEXT( "TouchHelp" )
1457                 Иначе
1457                   Если (Action.ActionType == ViewportWorldActionTypes::Undo)
1459                     Записывает в LabelText значение LOCTEXT( "UndoHelp", "Undo" )
1460                     Записывает в ComponentName значение TEXT( "UndoHelp" )
1462                   Иначе
1462                     Если (Action.ActionType == ViewportWorldActionTypes::Redo)
1464                       Записывает в LabelText значение LOCTEXT( "RedoHelp", "Redo" )
1465                       Записывает в ComponentName значение TEXT( "RedoHelp" )
1467                     Иначе
1467                       Если (Action.ActionType == ViewportWorldActionTypes::Delete)
1469                         Записывает в LabelText значение LOCTEXT( "DeleteHelp", "Delete" )
1470                         Записывает в ComponentName значение TEXT( "DeleteHelp" )
1472                       Иначе
1472                         Если (Action.ActionType == VRActionTypes::ConfirmRadialSelection)
1474                           Записывает в LabelText значение LOCTEXT( "ConfirmRadialSelectionHelp", "Radial Menu" )
1475                           Записывает в ComponentName значение TEXT( "ConfirmRadialSelectionHelp" )
1478         Объявляет — const bool bWithSceneComponent = false;
1479         Вызывает check( VRMode )
1480         Объявляет — AFloatingText* FloatingText = GetVRMode().SpawnTransientSceneActor<AFloatingText>( ComponentName );
1481         Вызывает FloatingText->SetText( LabelText )
1483         Вызывает HelpLabels.Add( Key, FloatingText )
```

<a id="sym-1145302"></a>

## UVREditorInteractor::UpdateHelpLabels

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1491 · function

```
void UVREditorInteractor::UpdateHelpLabels()
```

AST · строки 1491–1566

```
1493 Объявляет — const FTimespan HelpLabelFadeDuration = FTimespan::FromSeconds( VREd::HelpLabelFadeDuration->GetFloat() );
1495 Объявляет — const FTransform HeadTransform = GetVRMode().GetHeadTransform();
1498 Объявляет — const float DistanceToHead = (float) (GetTransform().GetLocation() - HeadTransform.GetLocation()).Size();
1499 Объявляет — const float MinDistanceToHeadForHelp = VREd::HelpLabelFadeDistance->GetFloat() * GetVRMode().GetWorldScaleFactor();
1500 Объявляет — bool bShowHelp = VREd::ShowControllerHelpLabels->GetInt() != 0 && DistanceToHead <= MinDistanceToHeadForHelp;
1503 Если (HasUIOnForearm() || GetVRMode().GetUISystem().IsShowingRadialMenu( this ))
1505   Записывает в bShowHelp значение false
1508 Вызывает ShowHelpForHand( bShowHelp )
1511 Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FApp::GetCurrentTime() );
1512 Объявляет — const FTimespan TimeSinceStartedFadingOut = CurrentTime - HelpLabelShowOrHideStartTime;
1513 Если (!bWantHelpLabels && (TimeSinceStartedFadingOut > HelpLabelFadeDuration))
1516   Перебор — for (auto& KeyAndValue : HelpLabels)
1518     Объявляет — AFloatingText* FloatingText = KeyAndValue.Value;
1519     Вызывает GetVRMode().DestroyTransientActor( FloatingText )
1521   Вызывает HelpLabels.Reset()
1523 Иначе
1526   Объявляет — float FadeAlpha = FMath::Clamp( (float)TimeSinceStartedFadingOut.GetTotalSeconds() / (float)HelpLabelFadeDuration.GetTotalSeconds(), 0.0f, 1.0f );
1527   Если (!bWantHelpLabels)
1529     Записывает в FadeAlpha значение 1.0f - FadeAlpha
1533   Записывает в FadeAlpha значение FMath::Pow( FadeAlpha, 3.0f )
1535   Перебор — for (auto& KeyAndValue : HelpLabels)
1537     Объявляет — const FKey Key = KeyAndValue.Key;
1538     Объявляет — AFloatingText* FloatingText = KeyAndValue.Value;
1540     Объявляет — UStaticMeshSocket* Socket = FindMeshSocketForKey( HandMeshComponent->GetStaticMesh(), Key );
1541     Вызывает check( Socket != nullptr )
1542     Объявляет — FTransform SocketRelativeTransform( Socket->RelativeRotation, Socket->RelativeLocation, Socket->RelativeScale );
1545     Если (ControllerMotionSource == IMotionController::RightHandSourceId && GetVRMode().GetHMDDeviceType() == OculusDeviceType)
1547       Объявляет — const FVector Scale3D = SocketRelativeTransform.GetLocation();
1548       Вызывает SocketRelativeTransform.SetLocation( FVector( Scale3D.X, -Scale3D.Y, Scale3D.Z ) )
1552     Объявляет — FTransform HandTransformWithWorldToMetersScaling = GetTransform();
1553     Вызывает HandTransformWithWorldToMetersScaling.SetScale3D( HandTransformWithWorldToMetersScaling.GetScale3D() * FVector( GetVRMode().GetWorldScaleFactor() ) )
1556     Объявляет — FTransform FloatingTextTransform = SocketRelativeTransform * HandTransformWithWorldToMetersScaling;
1557     Вызывает FloatingText->SetActorTransform( FloatingTextTransform )
1560     Вызывает FloatingText->Update( HeadTransform.GetLocation() )
1563     Вызывает FloatingText->SetOpacity( FadeAlpha )
```

<a id="sym-1145303"></a>

## UVREditorInteractor::FindMeshSocketForKey

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1569 · function

```
UStaticMeshSocket * UVREditorInteractor::FindMeshSocketForKey(UStaticMesh * StaticMesh,const FKey Key)
```

AST · строки 1569–1660

```
1572 Объявляет — FName SocketName = NAME_None;
1573 Если (Key == EKeys::Vive_Left_Menu_Click || Key == EKeys::Vive_Right_Menu_Click)
1575   Объявляет — static FName ShoulderSocketName( "Shoulder" );
1576   Записывает в SocketName значение ShoulderSocketName
1578 Иначе
1578   Если (Key == VREditorKeyNames::MotionController_Left_FullyPressedTriggerAxis || Key == VREditorKeyNames::MotionController_Right_FullyPressedTriggerAxis || Key == VREditorKeyNames::MotionController_Left_PressedTriggerAxis || Key == VREditorKeyNames::MotionController_Right_PressedTriggerAxis)
1581     Объявляет — static FName TriggerSocketName( "Trigger" );
1582     Записывает в SocketName значение TriggerSocketName
1584   Иначе
1584     Если (Key == EKeys::Vive_Left_Grip_Click || Key == EKeys::Vive_Right_Grip_Click || Key == EKeys::ValveIndex_Left_Trackpad_Touch || Key == EKeys::ValveIndex_Right_Trackpad_Touch || Key == EKeys::OculusTouch_Left_Grip_Click || Key == EKeys::OculusTouch_Right_Grip_Click)
1588       Объявляет — static FName GripSocketName( "Grip" );
1589       Записывает в SocketName значение GripSocketName
1591     Иначе
1591       Если (Key == EKeys::Vive_Left_Trackpad_Click || Key == EKeys::Vive_Right_Trackpad_Click || Key == EKeys::ValveIndex_Left_Thumbstick_Touch || Key == EKeys::ValveIndex_Right_Thumbstick_Click || Key == EKeys::OculusTouch_Left_Thumbstick_Touch || Key == EKeys::OculusTouch_Right_Thumbstick_Click)
1595         Объявляет — static FName ThumbstickSocketName( "Thumbstick" );
1596         Записывает в SocketName значение ThumbstickSocketName
1598       Иначе
1598         Если (Key == EKeys::Vive_Left_Trackpad_Touch || Key == EKeys::Vive_Right_Trackpad_Touch || Key == EKeys::ValveIndex_Left_Thumbstick_Touch || Key == EKeys::ValveIndex_Right_Thumbstick_Touch || Key == EKeys::OculusTouch_Left_Thumbstick_Touch || Key == EKeys::OculusTouch_Right_Thumbstick_Touch)
1602           Объявляет — static FName TouchSocketName( "Touch" );
1603           Записывает в SocketName значение TouchSocketName
1605         Иначе
1605           Если (Key == EKeys::Vive_Left_Trackpad_Down || Key == EKeys::Vive_Right_Trackpad_Down || Key == EKeys::ValveIndex_Left_Thumbstick_Down || Key == EKeys::ValveIndex_Right_Thumbstick_Down || Key == EKeys::OculusTouch_Left_Thumbstick_Down || Key == EKeys::OculusTouch_Right_Thumbstick_Down)
1609             Объявляет — static FName DownSocketName( "Down" );
1610             Записывает в SocketName значение DownSocketName
1612           Иначе
1612             Если (Key == EKeys::Vive_Left_Trackpad_Up || Key == EKeys::Vive_Right_Trackpad_Up || Key == EKeys::ValveIndex_Left_Thumbstick_Up || Key == EKeys::ValveIndex_Right_Thumbstick_Up || Key == EKeys::OculusTouch_Left_Thumbstick_Up || Key == EKeys::OculusTouch_Right_Thumbstick_Up)
1616               Объявляет — static FName UpSocketName( "Up" );
1617               Записывает в SocketName значение UpSocketName
1619             Иначе
1619               Если (Key == EKeys::Vive_Left_Trackpad_Left || Key == EKeys::Vive_Right_Trackpad_Left || Key == EKeys::ValveIndex_Left_Thumbstick_Left || Key == EKeys::ValveIndex_Right_Thumbstick_Left || Key == EKeys::OculusTouch_Left_Thumbstick_Left || Key == EKeys::OculusTouch_Right_Thumbstick_Left)
1623                 Объявляет — static FName LeftSocketName( "Left" );
1624                 Записывает в SocketName значение LeftSocketName
1626               Иначе
1626                 Если (Key == EKeys::Vive_Left_Trackpad_Right || Key == EKeys::Vive_Right_Trackpad_Right || Key == EKeys::ValveIndex_Left_Thumbstick_Right || Key == EKeys::ValveIndex_Right_Thumbstick_Right || Key == EKeys::OculusTouch_Left_Thumbstick_Right || Key == EKeys::OculusTouch_Right_Thumbstick_Right)
1630                   Объявляет — static FName RightSocketName( "Right" );
1631                   Записывает в SocketName значение RightSocketName
1633                 Иначе
1633                   Если (Key == EKeys::ValveIndex_Left_A_Click || Key == EKeys::ValveIndex_Right_A_Click || Key == EKeys::OculusTouch_Left_X_Click || Key == EKeys::OculusTouch_Right_A_Click)
1636                     Объявляет — static FName FaceButton1SocketName( "FaceButton1" );
1637                     Записывает в SocketName значение FaceButton1SocketName
1639                   Иначе
1639                     Если (Key == EKeys::ValveIndex_Left_B_Click || Key == EKeys::ValveIndex_Right_B_Click || Key == EKeys::OculusTouch_Left_Y_Click || Key == EKeys::OculusTouch_Right_B_Click)
1642                       Объявляет — static FName FaceButton2SocketName( "FaceButton2" );
1643                       Записывает в SocketName значение FaceButton2SocketName
1645                     Иначе
1650 Если (SocketName != NAME_None)
1652   Объявляет — UStaticMeshSocket* Socket = StaticMesh->FindSocket( SocketName );
1653   Если (Socket != nullptr)
1655     Возвращает Socket
1659 Возвращает nullptr
```

<a id="sym-1145304"></a>

## UVREditorInteractor::UpdateSplineLaser

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1662 · function

```
void UVREditorInteractor::UpdateSplineLaser(const FVector & InStartLocation,const FVector & InEndLocation,const FVector & InForward)
```

AST · строки 1662–1718

```
1664 Если (LaserSplineComponent)
1666   Записывает в LaserStart значение InStartLocation
1667   Записывает в LaserEnd значение InEndLocation
1670   Вызывает LaserSplineComponent->ClearSplinePoints( true )
1672   Объявляет — const FVector SmoothLaserDirection = InEndLocation - InStartLocation;
1673   Объявляет — float Distance = (float) SmoothLaserDirection.Size();
1674   Объявляет — const FVector StraightLaserEndLocation = InStartLocation + (InForward * Distance);
1675   Объявляет — const int32 NumLaserSplinePoints = LaserSplineMeshComponents.Num();
1677   Вызывает LaserSplineComponent->AddSplinePoint( InStartLocation, ESplineCoordinateSpace::Local, false )
1678   Цикл — for (int32 Index = 1; Index < NumLaserSplinePoints; Index++)
1680     Объявляет — float Alpha = (float)Index / (float)NumLaserSplinePoints;
1681     Записывает в Alpha значение FMath::Sin( Alpha * PI * 0.5f )
1682     Объявляет — const FVector PointOnStraightLaser = FMath::Lerp( InStartLocation, StraightLaserEndLocation, Alpha );
1683     Объявляет — const FVector PointOnSmoothLaser = FMath::Lerp( InStartLocation, InEndLocation, Alpha );
1684     Объявляет — const FVector PointBetweenLasers = FMath::Lerp( PointOnStraightLaser, PointOnSmoothLaser, Alpha );
1685     Вызывает LaserSplineComponent->AddSplinePoint( PointBetweenLasers, ESplineCoordinateSpace::Local, false )
1687   Вызывает LaserSplineComponent->AddSplinePoint( InEndLocation, ESplineCoordinateSpace::Local, false )
1690   Вызывает LaserSplineComponent->UpdateSpline()
1692   Объявляет — const float LaserPointerRadius = VREd::LaserPointerRadius->GetFloat() * VRMode->GetWorldScaleFactor();
1693   Обновляет Distance операцией *= с 0.0001f
1694   Цикл — for (int32 Index = 0; Index < NumLaserSplinePoints; Index++)
1696     Объявляет — USplineMeshComponent* SplineMeshComponent = LaserSplineMeshComponents[Index];
1697     Вызывает check( SplineMeshComponent != nullptr )
1699     Объявляет — FVector StartLoc, StartTangent, EndLoc, EndTangent;
1700     Вызывает LaserSplineComponent->GetLocationAndTangentAtSplinePoint( Index, StartLoc, StartTangent, ESplineCoordinateSpace::Local )
1701     Вызывает LaserSplineComponent->GetLocationAndTangentAtSplinePoint( Index + 1, EndLoc, EndTangent, ESplineCoordinateSpace::Local )
1703     Объявляет — const float AlphaIndex = (float)Index / (float)NumLaserSplinePoints;
1704     Объявляет — const float AlphaDistance = Distance * AlphaIndex;
1705     Объявляет — float Radius = LaserPointerRadius * ((AlphaIndex * AlphaDistance) + 1);
1706     Объявляет — FVector2D LaserScale( Radius, Radius );
1707     Вызывает SplineMeshComponent->SetStartScale( LaserScale, false )
1709     Объявляет — const float NextAlphaIndex = (float)(Index + 1) / (float)NumLaserSplinePoints;
1710     Объявляет — const float NextAlphaDistance = Distance * NextAlphaIndex;
1711     Записывает в Radius значение LaserPointerRadius * ((NextAlphaIndex * NextAlphaDistance) + 1)
1712     Записывает в LaserScale значение FVector2D( Radius, Radius )
1713     Вызывает SplineMeshComponent->SetEndScale( LaserScale, false )
1715     Вызывает SplineMeshComponent->SetStartAndEnd( StartLoc, StartTangent, EndLoc, EndTangent, true )
```

<a id="sym-1145305"></a>

## UVREditorInteractor::SetLaserVisibility

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1720 · function

```
void UVREditorInteractor::SetLaserVisibility(const bool bVisible)
```

AST · строки 1720–1726

```
1722 Перебор — for (USplineMeshComponent* SplineMeshComponent : LaserSplineMeshComponents)
1724   Вызывает SplineMeshComponent->SetVisibility( bVisible )
```

<a id="sym-1145306"></a>

## UVREditorInteractor::SetLaserVisuals

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1728 · function

```
void UVREditorInteractor::SetLaserVisuals(const FLinearColor & NewColor,const float CrawlFade,const float CrawlSpeed)
```

AST · строки 1728–1746

```
1730 Объявляет — static FName StaticLaserColorParameterName( "LaserColor" );
1731 Вызывает LaserPointerMID->SetVectorParameterValue( StaticLaserColorParameterName, NewColor )
1732 Вызывает TranslucentLaserPointerMID->SetVectorParameterValue( StaticLaserColorParameterName, NewColor )
1734 Объявляет — static FName StaticCrawlParameterName( "Crawl" );
1735 Вызывает LaserPointerMID->SetScalarParameterValue( StaticCrawlParameterName, CrawlFade )
1736 Вызывает TranslucentLaserPointerMID->SetScalarParameterValue( StaticCrawlParameterName, CrawlFade )
1738 Объявляет — static FName StaticCrawlSpeedParameterName( "CrawlSpeed" );
1739 Вызывает LaserPointerMID->SetScalarParameterValue( StaticCrawlSpeedParameterName, CrawlSpeed )
1740 Вызывает TranslucentLaserPointerMID->SetScalarParameterValue( StaticCrawlSpeedParameterName, CrawlSpeed )
1742 Объявляет — static FName StaticHandTrimColorParameter( "TrimGlowColor" );
1743 Вызывает HandMeshMID->SetVectorParameterValue( StaticHandTrimColorParameter, NewColor )
1745 Вызывает HoverPointLightComponent->SetLightColor( NewColor )
```

<a id="sym-1145307"></a>

## UVREditorInteractor::UpdateRadialMenuInput

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1748 · function

```
void UVREditorInteractor::UpdateRadialMenuInput(const float DeltaTime)
```

AST · строки 1748–1848

```
1750 Объявляет — UVREditorUISystem& UISystem = GetVRMode().GetUISystem();
1751 Объявляет — const FName HMDDeviceType = GetVRMode().GetHMDDeviceType();
1753 Объявляет — EViewportInteractionDraggingMode DraggingMode = GetDraggingMode();
1754 Если (GetControllerType() == EControllerType::UI)
1756   Если ((bIsTrackpadPositionValid[0] && bIsTrackpadPositionValid[1]) && DraggingMode != EViewportInteractionDraggingMode::AssistingDrag)
1759     Если (bIsScrubbingSequence)
1761       Объявляет — const FVector2D ReturnToCenter = FVector2D::ZeroVector;
1762       Вызывает UISystem.GetRadialMenuFloatingUI()->HighlightSlot( ReturnToCenter )
1764       Объявляет — const float NewPlayRate = (float) FMath::GetMappedRangeValueClamped( FVector2D( -1.0f, 1.0f ), FVector2D( -1.0f*VREd::SequencerScrubMax->GetFloat(), VREd::SequencerScrubMax->GetFloat() ), TrackpadPosition.X );
1765       Вызывает FVREditorActionCallbacks::PlaySequenceAtRate( VRMode, NewPlayRate )
1767     Иначе
1770       Если (UISystem.IsShowingRadialMenu( this ))
1772         Если (UISystem.GetRadialMenuFloatingUI()->GetWidgetComponents().Num() > 0)
1774           Вызывает UISystem.GetRadialMenuFloatingUI()->HighlightSlot( TrackpadPosition )
1776           Если (TrackpadPosition.GetAbsMax() > VREd::MinJoystickOffsetBeforeFlick->GetFloat())
1778             Записывает в LastActiveTrackpadUpdateTime значение FTimespan::FromSeconds( FPlatformTime::Seconds() )
1782       Иначе
1782         Если (!UISystem.IsShowingRadialMenu( this ) && TrackpadPosition.GetAbsMax() > VREd::MinJoystickOffsetBeforeFlick->GetFloat())
1785           Объявляет — const bool bForceRefresh = false;
1786           Вызывает UISystem.TryToSpawnRadialMenu( this, bForceRefresh )
1787           Записывает в LastActiveTrackpadUpdateTime значение FTimespan::FromSeconds( FPlatformTime::Seconds() )
1792   Иначе
1792     Если (HMDDeviceType == SteamVRDeviceType && !IsActionKeyPressed(VRActionTypes::Touch))
1794       Если (bIsScrubbingSequence)
1796         Вызывает FVREditorActionCallbacks::PauseSequencePlayback( VRMode )
1799       Если (UISystem.IsShowingRadialMenu( this ))
1801         Объявляет — const FVector2D ReturnToCenter = FVector2D::ZeroVector;
1802         Вызывает UISystem.GetRadialMenuFloatingUI()->HighlightSlot( ReturnToCenter )
1807 Иначе
1807   Если (GetControllerType() == EControllerType::Laser)
1809     Если (HMDDeviceType != SteamVRDeviceType && (bIsTrackpadPositionValid[0] && bIsTrackpadPositionValid[1]) && DraggingMode != EViewportInteractionDraggingMode::TransformablesWithGizmo && DraggingMode != EViewportInteractionDraggingMode::TransformablesFreely && DraggingMode != EViewportInteractionDraggingMode::TransformablesAtLaserImpact && DraggingMode != EViewportInteractionDraggingMode::AssistingDrag && !VRMode->IsAimingTeleport())
1818       Если (TrackpadPosition.X < -1 * VREd::MinJoystickOffsetBeforeFlick->GetFloat() && bFlickActionExecuted == false && !IsHoveringOverUI())
1822         Если (bIsUndoRedoSwipeEnabled)
1824           Вызывает VRMode->GetWorldInteraction().Undo()
1826         Записывает в bFlickActionExecuted значение true
1829       Если (TrackpadPosition.X > VREd::MinJoystickOffsetBeforeFlick->GetFloat() && bFlickActionExecuted == false && !IsHoveringOverUI())
1833         Если (bIsUndoRedoSwipeEnabled)
1835           Вызывает VRMode->GetWorldInteraction().Redo()
1837         Записывает в bFlickActionExecuted значение true
1841       Если (FMath::IsNearlyZero( TrackpadPosition.X ) && !IsHoveringOverUI())
1844         Записывает в bFlickActionExecuted значение false
```

<a id="sym-1145308"></a>

## UVREditorInteractor::UndoRedoFromSwipe

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1850 · function

```
void UVREditorInteractor::UndoRedoFromSwipe(const ETouchSwipeDirection InSwipeDirection)
```

AST · строки 1850–1872

```
1852 Объявляет — EViewportInteractionDraggingMode DraggingMode = GetDraggingMode();
1853 Если (GetControllerType() == EControllerType::Laser && VRMode->GetHMDDeviceType() == SteamVRDeviceType && DraggingMode != EViewportInteractionDraggingMode::TransformablesWithGizmo && DraggingMode != EViewportInteractionDraggingMode::TransformablesFreely && DraggingMode != EViewportInteractionDraggingMode::TransformablesAtLaserImpact && DraggingMode != EViewportInteractionDraggingMode::AssistingDrag && !VRMode->IsAimingTeleport())
1861   Если (InSwipeDirection == ETouchSwipeDirection::Left)
1863     Вызывает VRMode->GetWorldInteraction().Undo()
1864     Записывает в bFlickActionExecuted значение true
1866   Иначе
1866     Если (InSwipeDirection == ETouchSwipeDirection::Right)
1868       Вызывает VRMode->GetWorldInteraction().Redo()
1869       Записывает в bFlickActionExecuted значение true
```

<a id="sym-1145309"></a>

## UVREditorInteractor::GetIsLaserBlocked

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1874 · function

```
bool UVREditorInteractor::GetIsLaserBlocked() const
```

AST · строки 1874–1877

```
1876 Возвращает Super::GetIsLaserBlocked() || (GetControllerType() != EControllerType::Laser && GetControllerType() != EControllerType::AssistingLaser)
```

<a id="sym-1145310"></a>

## UVREditorInteractor::ResetTrackpad

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1880 · function

```
void UVREditorInteractor::ResetTrackpad()
```

AST · строки 1880–1885

```
1882 Записывает в TrackpadPosition значение FVector2D::ZeroVector
1883 Записывает в bIsTrackpadPositionValid[0] значение false
1884 Записывает в bIsTrackpadPositionValid[1] значение false
```

<a id="sym-1145311"></a>

## UVREditorInteractor::IsTouchingTrackpad

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1887 · function

```
bool UVREditorInteractor::IsTouchingTrackpad() const
```

Возвращает результат IsActionKeyPressed с аргументами VRActionTypes::Touch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1887–1890

```
1889 Возвращает IsActionKeyPressed(VRActionTypes::Touch)
```

<a id="sym-1145312"></a>

## UVREditorInteractor::GetTrackpadPosition

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1892 · function

```
FVector2D UVREditorInteractor::GetTrackpadPosition() const
```

AST · строки 1892–1895

```
1894 Возвращает TrackpadPosition
```

<a id="sym-1145313"></a>

## UVREditorInteractor::GetLastTrackpadPosition

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1897 · function

```
FVector2D UVREditorInteractor::GetLastTrackpadPosition() const
```

AST · строки 1897–1900

```
1899 Возвращает LastTrackpadPosition
```

<a id="sym-1145314"></a>

## UVREditorInteractor::IsTrackpadPositionValid

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1902 · function

```
bool UVREditorInteractor::IsTrackpadPositionValid(const int32 AxisIndex) const
```

Возвращает результат индексирования bIsTrackpadPositionValid значением AxisIndex. Проверка допустимости индекса внутри оператора [] зависит от типа bIsTrackpadPositionValid.

AST · строки 1902–1905

```
1904 Возвращает bIsTrackpadPositionValid[AxisIndex]
```

<a id="sym-1145315"></a>

## UVREditorInteractor::GetLastTrackpadPositionUpdateTime

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1907 · function

```
FTimespan & UVREditorInteractor::GetLastTrackpadPositionUpdateTime()
```

Границы Ctags · строки 1907–1910

```
1909 Возвращает LastTrackpadPositionUpdateTime
```

<a id="sym-1145316"></a>

## UVREditorInteractor::GetLastActiveTrackpadUpdateTime

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1912 · function

```
FTimespan & UVREditorInteractor::GetLastActiveTrackpadUpdateTime()
```

Границы Ctags · строки 1912–1915

```
1914 Возвращает LastActiveTrackpadUpdateTime
```

<a id="sym-1145317"></a>

## UVREditorInteractor::GetLaserStart

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1917 · function

```
const FVector & UVREditorInteractor::GetLaserStart() const
```

Границы Ctags · строки 1917–1920

```
1919 Возвращает LaserStart
```

<a id="sym-1145318"></a>

## UVREditorInteractor::GetLaserEnd

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1922 · function

```
const FVector & UVREditorInteractor::GetLaserEnd() const
```

Границы Ctags · строки 1922–1925

```
1924 Возвращает LaserEnd
```

<a id="sym-1145319"></a>

## UVREditorInteractor::SetForceLaserColor

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1927 · function

```
void UVREditorInteractor::SetForceLaserColor(const FLinearColor & InColor)
```

Выполняет присваивание ForceLaserColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1927–1930

```
1929 Записывает в ForceLaserColor значение InColor
```

<a id="sym-1145320"></a>

## UVREditorInteractor::GetTeleportActor

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1932 · function

```
AVREditorTeleporter * UVREditorInteractor::GetTeleportActor()
```

Возвращает результат VRMode->GetTeleportActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1932–1935

```
1934 Возвращает VRMode->GetTeleportActor()
```

<a id="sym-1145321"></a>

## UVREditorInteractor::IsHoveringOverUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1937 · function

```
bool UVREditorInteractor::IsHoveringOverUI() const
```

AST · строки 1937–1940

```
1939 Возвращает bIsHoveringOverUI
```

<a id="sym-1145322"></a>

## UVREditorInteractor::SetHasUIOnForearm

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1942 · function

```
void UVREditorInteractor::SetHasUIOnForearm(const bool bInHasUIOnForearm)
```

Выполняет присваивание bHasUIOnForearm из bInHasUIOnForearm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1942–1945

```
1944 Записывает в bHasUIOnForearm значение bInHasUIOnForearm
```

<a id="sym-1145323"></a>

## UVREditorInteractor::HasUIOnForearm

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1947 · function

```
bool UVREditorInteractor::HasUIOnForearm() const
```

AST · строки 1947–1950

```
1949 Возвращает bHasUIOnForearm
```

<a id="sym-1145324"></a>

## UVREditorInteractor::GetLastHoveredWidgetComponent

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1952 · function

```
UWidgetComponent * UVREditorInteractor::GetLastHoveredWidgetComponent() const
```

Возвращает результат InteractorData.LastHoveredWidgetComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1952–1955

```
1954 Возвращает InteractorData.LastHoveredWidgetComponent.Get()
```

<a id="sym-1145325"></a>

## UVREditorInteractor::SetLastHoveredWidgetComponent

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1957 · function

```
void UVREditorInteractor::SetLastHoveredWidgetComponent(UWidgetComponent * NewHoveringOverWidgetComponent)
```

Выполняет присваивание InteractorData.LastHoveredWidgetComponent из NewHoveringOverWidgetComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1957–1960

```
1959 Записывает в InteractorData.LastHoveredWidgetComponent значение NewHoveringOverWidgetComponent
```

<a id="sym-1145326"></a>

## UVREditorInteractor::IsModifierPressed

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1962 · function

```
bool UVREditorInteractor::IsModifierPressed() const
```

Возвращает результат IsActionKeyPressed с аргументами VRActionTypes::Modifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1962–1965

```
1964 Возвращает IsActionKeyPressed(VRActionTypes::Modifier)
```

<a id="sym-1145327"></a>

## UVREditorInteractor::SetIsClickingOnUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1967 · function

```
void UVREditorInteractor::SetIsClickingOnUI(const bool bInIsClickingOnUI)
```

Выполняет присваивание bIsClickingOnUI из bInIsClickingOnUI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1967–1970

```
1969 Записывает в bIsClickingOnUI значение bInIsClickingOnUI
```

<a id="sym-1145328"></a>

## UVREditorInteractor::IsClickingOnUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1972 · function

```
bool UVREditorInteractor::IsClickingOnUI() const
```

AST · строки 1972–1975

```
1974 Возвращает bIsClickingOnUI
```

<a id="sym-1145329"></a>

## UVREditorInteractor::SetIsHoveringOverUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1977 · function

```
void UVREditorInteractor::SetIsHoveringOverUI(const bool bInIsHoveringOverUI)
```

Выполняет присваивание bIsHoveringOverUI из bInIsHoveringOverUI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1977–1980

```
1979 Записывает в bIsHoveringOverUI значение bInIsHoveringOverUI
```

<a id="sym-1145330"></a>

## UVREditorInteractor::SetIsRightClickingOnUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1982 · function

```
void UVREditorInteractor::SetIsRightClickingOnUI(const bool bInIsRightClickingOnUI)
```

Выполняет присваивание bIsRightClickingOnUI из bInIsRightClickingOnUI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1982–1985

```
1984 Записывает в bIsRightClickingOnUI значение bInIsRightClickingOnUI
```

<a id="sym-1145331"></a>

## UVREditorInteractor::IsRightClickingOnUI

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1987 · function

```
bool UVREditorInteractor::IsRightClickingOnUI() const
```

AST · строки 1987–1990

```
1989 Возвращает bIsRightClickingOnUI
```

<a id="sym-1145332"></a>

## UVREditorInteractor::SetLastUIPressTime

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1992 · function

```
void UVREditorInteractor::SetLastUIPressTime(const double InLastUIPressTime)
```

Выполняет присваивание LastUIPressTime из InLastUIPressTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1992–1995

```
1994 Записывает в LastUIPressTime значение InLastUIPressTime
```

<a id="sym-1145333"></a>

## UVREditorInteractor::GetLastUIPressTime

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 1997 · function

```
double UVREditorInteractor::GetLastUIPressTime() const
```

AST · строки 1997–2000

```
1999 Возвращает LastUIPressTime
```

<a id="sym-1145334"></a>

## UVREditorInteractor::SetUIScrollVelocity

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 2002 · function

```
void UVREditorInteractor::SetUIScrollVelocity(const float InUIScrollVelocity)
```

Выполняет присваивание UIScrollVelocity из InUIScrollVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2002–2005

```
2004 Записывает в UIScrollVelocity значение InUIScrollVelocity
```

<a id="sym-1145335"></a>

## UVREditorInteractor::GetUIScrollVelocity

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 2007 · function

```
float UVREditorInteractor::GetUIScrollVelocity() const
```

AST · строки 2007–2010

```
2009 Возвращает UIScrollVelocity
```

<a id="sym-1145336"></a>

## UVREditorInteractor::GetSelectAndMoveTriggerValue

Source/Editor/VREditor/Private/VREditorInteractor.cpp, строка 2012 · function

```
float UVREditorInteractor::GetSelectAndMoveTriggerValue() const
```

AST · строки 2012–2015

```
2014 Возвращает SelectAndMoveTriggerValue
```

<a id="sym-1145337"></a>

## UVREditorMode::UVREditorMode

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 90 · function

```
UVREditorMode::UVREditorMode()
```

AST · строки 90–109

```
90 Инициализирует — : Super(), bWantsToExitMode( false ), bIsFullyInitialized( false ), AppTimeModeEntered( FTimespan::Zero() ), AvatarActor( nullptr ), FlashlightComponent( nullptr ), bIsFlashlightOn( false ), MotionControllerID( 0 ), // @todo vreditor minor: We only support a single controller, and we assume the first controller are the motion controls UISystem( nullptr ), TeleportActor( nullptr ), AutoScalerSystem( nullptr ), WorldInteraction( nullptr ), InteractorClass( UVREditorInteractor::StaticClass() ), TeleporterClass( AVREditorTeleporter::StaticClass() ), bFirstTick( true ), AssetContainer( nullptr )
108 Вызывает SetActive(false)
```

<a id="sym-1145338"></a>

## UVREditorMode::SetHMDDeviceTypeOverride

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 111 · function

```
void UVREditorMode::SetHMDDeviceTypeOverride(FName InOverrideType)
```

AST · строки 111–115

```
113 Вызывает ensureMsgf(!IsActive(), TEXT("HMD device type override should be specified before VR editor mode is entered."))
114 Записывает в HMDDeviceTypeOverride значение InOverrideType
```

<a id="sym-1145339"></a>

## UVREditorMode::Init

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 117 · function

```
void UVREditorMode::Init()
```

AST · строки 117–169

```
119 Вызывает Super::Init()
121 Записывает в bIsFullyInitialized значение false
122 Записывает в bWantsToExitMode значение false
124 Записывает в AppTimeModeEntered значение FTimespan::FromSeconds( FApp::GetCurrentTime() )
127 Вызывает Colors.SetNumZeroed( (int32)EColors::TotalCount )
129 Записывает в Colors[ (int32)EColors::DefaultColor ] значение FLinearColor(0.701f, 0.084f, 0.075f, 1.0f)
130 Записывает в Colors[ (int32)EColors::SelectionColor ] значение FLinearColor(1.0f, 0.467f, 0.0f, 1.f)
131 Записывает в Colors[ (int32)EColors::WorldDraggingColor ] значение FLinearColor(0.106f, 0.487f, 0.106f, 1.0f)
132 Записывает в Colors[ (int32)EColors::UIColor ] значение FLinearColor(0.22f, 0.7f, 0.98f, 1.0f)
133 Записывает в Colors[ (int32)EColors::UISelectionBarColor ] значение FLinearColor( 0.025f, 0.025f, 0.025f, 1.0f )
134 Записывает в Colors[ (int32)EColors::UISelectionBarHoverColor ] значение FLinearColor( 0.1f, 0.1f, 0.1f, 1.0f )
135 Записывает в Colors[ (int32)EColors::UICloseButtonColor ] значение FLinearColor( 0.1f, 0.1f, 0.1f, 1.0f )
136 Записывает в Colors[ (int32)EColors::UICloseButtonHoverColor ] значение FLinearColor( 1.0f, 1.0f, 1.0f, 1.0f )
140 Объявляет — UEditorWorldExtensionCollection* Collection = GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(GetWorld());
141 Вызывает check(Collection != nullptr)
144 Записывает в WorldInteraction значение Cast<UViewportWorldInteraction>(Collection->FindExtension(UViewportWorldInteraction::StaticClass()))
145 Если (WorldInteraction == nullptr)
147   Записывает в WorldInteraction значение NewObject<UViewportWorldInteraction>(Collection)
148   Вызывает check(WorldInteraction != nullptr)
150   Вызывает Collection->AddExtension(WorldInteraction)
151   Записывает в bAddedViewportWorldInteractionExtension значение true
153 Иначе
155   Вызывает WorldInteraction->UseVWInteractions()
158 Вызывает check( WorldInteraction != nullptr )
162 Записывает в AssetContainer значение &LoadAssetContainer()
163 Вызывает check(AssetContainer != nullptr)
166 Вызывает FVREditorStyle::Get()
168 Записывает в bIsFullyInitialized значение true
```

<a id="sym-1145340"></a>

## UVREditorMode::Shutdown

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 185 · function

```
void UVREditorMode::Shutdown()
```

AST · строки 185–198

```
187 Записывает в bIsFullyInitialized значение false
189 Записывает в AvatarActor значение nullptr
190 Записывает в FlashlightComponent значение nullptr
191 Записывает в UISystem значение nullptr
192 Записывает в TeleportActor значение nullptr
193 Записывает в AutoScalerSystem значение nullptr
194 Записывает в WorldInteraction значение nullptr
195 Записывает в AssetContainer значение nullptr
197 Вызывает Super::Shutdown()
```

<a id="sym-1145341"></a>

## UVREditorMode::AllocateInteractors

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 200 · function

```
void UVREditorMode::AllocateInteractors()
```

AST · строки 200–239

```
202 Объявляет — class UVREditorInteractor* LeftHandInteractor = nullptr;
203 Объявляет — class UVREditorInteractor* RightHandInteractor = nullptr;
205 Вызывает InteractorClass.LoadSynchronous()
207 Если (InteractorClass.IsValid())
209   Записывает в LeftHandInteractor значение NewObject<UVREditorInteractor>(GetTransientPackage(), InteractorClass.Get())
210   Записывает в RightHandInteractor значение NewObject<UVREditorInteractor>(GetTransientPackage(), InteractorClass.Get())
213 Если (LeftHandInteractor == nullptr)
215   Записывает в LeftHandInteractor значение NewObject<UVREditorInteractor>()
218 Если (RightHandInteractor == nullptr)
220   Записывает в RightHandInteractor значение NewObject<UVREditorInteractor>()
223 Вызывает check( LeftHandInteractor )
224 Вызывает check( RightHandInteractor )
226 Вызывает Interactors.Add( LeftHandInteractor )
227 Вызывает Interactors.Add( RightHandInteractor )
229 Вызывает LeftHandInteractor->SetControllerHandSide(IMotionController::LeftHandSourceId )
230 Вызывает RightHandInteractor->SetControllerHandSide( IMotionController::RightHandSourceId )
232 Перебор — for (UVREditorInteractor* Interactor : Interactors)
234   Вызывает Interactor->Init( this )
235   Вызывает WorldInteraction->AddInteractor( Interactor )
238 Вызывает WorldInteraction->PairInteractors( LeftHandInteractor, RightHandInteractor )
```

<a id="sym-1145342"></a>

## UVREditorMode::Enter

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 241 · function

```
void UVREditorMode::Enter()
```

AST · строки 241–246

```
243 Вызывает BeginEntry()
244 Вызывает SetupSubsystems()
245 Вызывает FinishEntry()
```

<a id="sym-1145343"></a>

## UE::VREditor::Private::TryGetActiveViewport

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 251 · prototype

```
TSharedPtr<SLevelViewport> UE::VREditor::Private::TryGetActiveViewport()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145394)

Комментарий исходника

```
Defined in VREditorModeBase.cpp.
```

<a id="sym-1145344"></a>

## UVREditorMode::BeginEntry

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 254 · function

```
void UVREditorMode::BeginEntry()
```

AST · строки 254–348

```
256 Объявляет — using namespace UE::VREditor::Private;
258 Объявляет — FSavedEditorState& SavedEditorState = static_cast<FSavedEditorState&>(SavedEditorStateChecked());
260 Записывает в bWantsToExitMode значение false
263 Вызывает WorldInteraction->OnPreWorldInteractionTick().AddUObject(this, &UVREditorMode::PreTick)
264 Вызывает WorldInteraction->OnPostWorldInteractionTick().AddUObject(this, &UVREditorMode::PostTick)
274 Объявляет — const TSharedRef< ILevelEditor >& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor().ToSharedRef();
277 Объявляет — TSharedPtr<SLevelViewport> ExistingActiveLevelViewport = TryGetActiveViewport();
279 Если (ExistingActiveLevelViewport && ExistingActiveLevelViewport->GetCommandList() && FLevelViewportCommands::Get().SetDefaultViewportType)
281   Вызывает ExistingActiveLevelViewport->GetCommandList()->TryExecuteAction( FLevelViewportCommands::Get().SetDefaultViewportType.ToSharedRef())
286   Записывает в ExistingActiveLevelViewport значение TryGetActiveViewport()
289 Если (!ensure(ExistingActiveLevelViewport))
291   Завершает вызов без значения
294 Вызывает ExistingActiveLevelViewport->RemoveAllPreviews(true)
296 Вызывает StartViewport(ExistingActiveLevelViewport)
298 Если (WorldInteraction != nullptr)
300   Вызывает WorldInteraction->SetDefaultOptionalViewportClient(ExistingActiveLevelViewport->GetViewportClient())
303 Если (bActuallyUsingVR)
307   Записывает в SavedEditorState.DragTriggerDistance значение FSlateApplication::Get().GetDragTriggerDistance()
308   Вызывает FSlateApplication::Get().SetDragTriggerDistance(VREd::SlateDragDistanceOverride->GetFloat())
311   Записывает в SavedEditorState.TransformGizmoScale значение WorldInteraction->GetTransformGizmoScale()
312   Вызывает WorldInteraction->SetTransformGizmoScale(GetDefault<UVRModeSettings>()->GizmoScale)
313   Вызывает WorldInteraction->SetShouldSuppressExistingCursor(true)
314   Вызывает WorldInteraction->SetInVR(true)
319 Вызывает FVREditorActionCallbacks::ChangeEditorModes(FBuiltinEditorModes::EM_Default)
320 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
321 Если (LevelEditorModule.GetLevelEditorTabManager())
323   Если (TSharedPtr<SDockTab> SequencerTab = LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FTabId("Sequencer")))
325     Вызывает SequencerTab->RequestCloseTab()
330 Если (AvatarActor == nullptr)
332   Объявляет — const bool bWithSceneComponent = true;
333   Записывает в AvatarActor значение SpawnTransientSceneActor<AVREditorAvatarActor>(TEXT("AvatarActor"), bWithSceneComponent)
334   Вызывает AvatarActor->Init(this)
336   Вызывает WorldInteraction->AddActorToExcludeFromHitTests(AvatarActor)
341 Если (bActuallyUsingVR)
343   Вызывает FSlateNotificationManager::Get().SetAllowNotifications(false)
347 Вызывает GEditor->OnEditorClose().AddUObject(this, &UVREditorMode::OnEditorClosed)
```

<a id="sym-1145345"></a>

## UVREditorMode::SetupSubsystems

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 350 · function

```
void UVREditorMode::SetupSubsystems()
```

AST · строки 350–399

```
356 Вызывает WorldInteraction->SetUseInputPreprocessor( true )
359 Вызывает AllocateInteractors()
361 Если ( bActuallyUsingVR )
364   Вызывает WorldInteraction->ReleaseMouseCursorInteractor()
368 Записывает в UISystem значение NewObject<UVREditorUISystem>()
369 Вызывает UISystem->Init(this)
371 Записывает в PlacementSystem значение NewObject<UVREditorPlacement>()
372 Вызывает PlacementSystem->Init(this)
375 Вызывает TeleporterClass.LoadSynchronous()
377 Если (TeleporterClass.IsValid())
379   Записывает в TeleportActor значение CastChecked<AVREditorTeleporter>( SpawnTransientSceneActor(TeleporterClass.Get(), TEXT( "Teleporter" ), true ) )
382 Если ( !TeleportActor )
384   Записывает в TeleportActor значение SpawnTransientSceneActor<AVREditorTeleporter>( TEXT( "Teleporter" ), true )
387 Вызывает check( TeleportActor )
388 Вызывает TeleportActor->Init( this )
389 Вызывает WorldInteraction->AddActorToExcludeFromHitTests( TeleportActor )
392 Записывает в AutoScalerSystem значение NewObject<UVREditorAutoScaler>()
393 Вызывает AutoScalerSystem->Init( this )
395 Перебор — for (UVREditorInteractor* Interactor : Interactors)
397   Вызывает Interactor->SetupComponent( AvatarActor )
```

<a id="sym-1145346"></a>

## UVREditorMode::FinishEntry

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 401 · function

```
void UVREditorMode::FinishEntry()
```

AST · строки 401–406

```
403 Записывает в bFirstTick значение true
404 Вызывает SetActive(true)
405 Вызывает OnVRModeEntryCompleteEvent.Broadcast()
```

<a id="sym-1145347"></a>

## UVREditorMode::Exit

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 408 · function

```
void UVREditorMode::Exit(const bool bShouldDisableStereo)
```

AST · строки 408–540

```
410 Объявляет — const FSavedEditorState& SavedEditorState = static_cast<const FSavedEditorState&>(SavedEditorStateChecked());
413 Если (TSharedPtr<SLevelViewport> VrViewport = GetVrLevelViewport())
415   Вызывает VrViewport->RemoveAllPreviews(false)
418 Вызывает GEditor->SelectNone(true, true, false)
419 Вызывает GEditor->NoteSelectionChange()
420 Вызывает FVREditorActionCallbacks::ChangeEditorModes(FBuiltinEditorModes::EM_Default)
424 Вызывает DestroyTransientActor(AvatarActor)
425 Записывает в AvatarActor значение nullptr
426 Записывает в FlashlightComponent значение nullptr
430 Если (bActuallyUsingVR)
433   Вызывает FSlateApplication::Get().SetDragTriggerDistance( SavedEditorState.DragTriggerDistance )
436   Вызывает WorldInteraction->SetTransformGizmoScale( SavedEditorState.TransformGizmoScale )
437   Вызывает WorldInteraction->SetShouldSuppressExistingCursor(false)
440 Вызывает CloseViewport( bShouldDisableStereo )
442 Вызывает VREditorLevelViewportWeakPtr.Reset()
443 Вызывает OnVREditingModeExit_Handler.ExecuteIfBound()
447 Объявляет — TSharedPtr<SWindow> VREditorWindow( VREditorWindowWeakPtr.Pin() );
448 Если (VREditorWindow.IsValid())
450   Вызывает VREditorWindow->RequestDestroyWindow()
451   Вызывает VREditorWindow.Reset()
456 Если ( UISystem != nullptr )
458   Вызывает UISystem->Shutdown()
459   Вызывает UISystem->MarkAsGarbage()
460   Записывает в UISystem значение nullptr
463 Если ( PlacementSystem != nullptr )
465   Вызывает PlacementSystem->Shutdown()
466   Вызывает PlacementSystem->MarkAsGarbage()
467   Записывает в PlacementSystem значение nullptr
470 Если ( TeleportActor != nullptr )
472   Вызывает DestroyTransientActor( TeleportActor )
473   Записывает в TeleportActor значение nullptr
476 Если ( AutoScalerSystem != nullptr )
478   Вызывает AutoScalerSystem->Shutdown()
479   Вызывает AutoScalerSystem->MarkAsGarbage()
480   Записывает в AutoScalerSystem значение nullptr
483 Если ( WorldInteraction != nullptr )
485   Вызывает WorldInteraction->SetUseInputPreprocessor( false )
487   Вызывает WorldInteraction->OnHandleKeyInput().RemoveAll( this )
488   Вызывает WorldInteraction->OnPreWorldInteractionTick().RemoveAll( this )
489   Вызывает WorldInteraction->OnPostWorldInteractionTick().RemoveAll( this )
491   Перебор — for (UVREditorInteractor* Interactor : Interactors)
493     Вызывает WorldInteraction->RemoveInteractor( Interactor )
494     Вызывает Interactor->MarkAsGarbage()
496   Вызывает Interactors.Empty()
499   Если ( bActuallyUsingVR )
501     Вызывает WorldInteraction->AddMouseCursorInteractor()
502     Вызывает WorldInteraction->SetInVR(false)
505   Объявляет — UEditorWorldExtensionCollection* Collection = GetOwningCollection();
506   Вызывает check(Collection != nullptr)
508   Если (bAddedViewportWorldInteractionExtension)
510     Вызывает Collection->RemoveExtension(WorldInteraction)
511     Записывает в bAddedViewportWorldInteractionExtension значение false
513   Иначе
515     Вызывает WorldInteraction->UseLegacyInteractions()
518   Записывает в WorldInteraction значение nullptr
521 Если ( bActuallyUsingVR )
523   Вызывает FSlateNotificationManager::Get().SetAllowNotifications( true)
526 Записывает в AssetContainer значение nullptr
529 Вызывает GEditor->OnEditorClose().RemoveAll( this )
531 Объявляет — const bool bIsInPIEOrSimulate = (GEditor->PlayWorld != nullptr) || (GEditor->bIsSimulatingInEditor);
532 Если (bIsInPIEOrSimulate)
534   Вызывает GEditor->RequestEndPlayMap()
537 Записывает в bWantsToExitMode значение false
538 Вызывает SetActive(false)
539 Записывает в bFirstTick значение false
```

<a id="sym-1145348"></a>

## UVREditorMode::OnEditorClosed

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 542 · function

```
void UVREditorMode::OnEditorClosed()
```

AST · строки 542–549

```
544 Если (IsActive())
546   Вызывает Exit( false )
547   Вызывает Shutdown()
```

<a id="sym-1145349"></a>

## UVREditorMode::StartExitingVRMode

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 551 · function

```
void UVREditorMode::StartExitingVRMode()
```

Выполняет присваивание bWantsToExitMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в bWantsToExitMode значение true
```

<a id="sym-1145350"></a>

## UVREditorMode::OnVREditorWindowClosed

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 556 · function

```
void UVREditorMode::OnVREditorWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

Передаёт управление StartExitingVRMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает StartExitingVRMode()
```

<a id="sym-1145351"></a>

## UVREditorMode::PreTick

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 561 · function

```
void UVREditorMode::PreTick(const float DeltaTime)
```

AST · строки 561–590

```
563 Если ( !bIsFullyInitialized || !IsActive() || bWantsToExitMode )
565   Завершает вызов без значения
568 Объявляет — const FSavedEditorState& SavedEditorState = static_cast<const FSavedEditorState&>(SavedEditorStateChecked());
571 Если ( bFirstTick && bActuallyUsingVR )
573   Объявляет — const FTransform RoomToWorld = GetRoomTransform();
574   Объявляет — const FTransform WorldToRoom = RoomToWorld.Inverse();
575   Объявляет — FTransform ViewportToWorld = FTransform( SavedEditorState.ViewRotation, SavedEditorState.ViewLocation );
576   Объявляет — FTransform ViewportToRoom = ( ViewportToWorld * WorldToRoom );
578   Объявляет — FTransform ViewportToRoomYaw = ViewportToRoom;
579   Вызывает ViewportToRoomYaw.SetRotation( FQuat( FRotator( 0.0f, ViewportToRoomYaw.GetRotation().Rotator().Yaw, 0.0f ) ) )
581   Объявляет — FTransform HeadToRoomYaw = GetRoomSpaceHeadTransform();
582   Вызывает HeadToRoomYaw.SetRotation( FQuat( FRotator( 0.0f, HeadToRoomYaw.GetRotation().Rotator().Yaw, 0.0f ) ) )
584   Объявляет — FTransform RoomToWorldYaw = RoomToWorld;
585   Вызывает RoomToWorldYaw.SetRotation( FQuat( FRotator( 0.0f, RoomToWorldYaw.GetRotation().Rotator().Yaw, 0.0f ) ) )
587   Объявляет — FTransform ResultToWorld = ( HeadToRoomYaw.Inverse() * ViewportToRoomYaw ) * RoomToWorldYaw;
588   Вызывает SetRoomTransform( ResultToWorld )
```

<a id="sym-1145352"></a>

## UVREditorMode::PostTick

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 592 · function

```
void UVREditorMode::PostTick(float DeltaTime)
```

AST · строки 592–686

```
594 Если ( !bIsFullyInitialized || !IsActive() || bWantsToExitMode || !VREditorLevelViewportWeakPtr.IsValid() )
596   Завершает вызов без значения
599 Вызывает TickHandle.Broadcast( DeltaTime )
600 Вызывает UISystem->Tick( GetLevelViewportPossessedForVR().GetViewportClient().Get(), DeltaTime )
605 Вызывает AvatarActor->SetActorTransform( GetRoomTransform() )
606 Вызывает AvatarActor->TickManually( DeltaTime )
612 Если (FlashlightComponent)
614   Объявляет — float CurrentFalloffExponent = FlashlightComponent->LightFalloffExponent;
616   Объявляет — float UpdatedFalloffExponent = FMath::Clamp(CurrentFalloffExponent / GetWorldScaleFactor(), 2.0f, 16.0f);
617   Вызывает FlashlightComponent->SetLightFalloffExponent(UpdatedFalloffExponent)
620 Если ( WorldInteraction->HaveHeadTransform() && VREd::ShowHeadVelocity->GetInt() != 0 )
622   Объявляет — const FTransform RoomSpaceHeadToWorld = WorldInteraction->GetRoomSpaceHeadTransform();
623   Объявляет — static FTransform LastRoomSpaceHeadToWorld = RoomSpaceHeadToWorld;
625   Объявляет — const float WorldScaleFactor = WorldInteraction->GetWorldScaleFactor();
626   Объявляет — static float LastWorldScaleFactor = WorldScaleFactor;
628   Объявляет — const float MinInnerRadius = VREd::HeadVelocityMinRadius->GetFloat() * WorldScaleFactor;
629   Объявляет — const float MaxOuterRadius = VREd::HeadVelocityMaxRadius->GetFloat() * WorldScaleFactor;
630   Объявляет — const float MinThickness = VREd::HeadVelocityMinLineThickness->GetFloat() * WorldScaleFactor;
631   Объявляет — const float MaxThickness = VREd::HeadVelocityMaxLineThickness->GetFloat() * WorldScaleFactor;
633   Объявляет — const float MaxLocationVelocity = VREd::HeadLocationMaxVelocity->GetFloat();
634   Объявляет — const float MaxRotationVelocity = VREd::HeadRotationMaxVelocity->GetFloat();
636   Объявляет — const float LocationVelocity = (float) ( LastRoomSpaceHeadToWorld.GetLocation() / LastWorldScaleFactor - RoomSpaceHeadToWorld.GetLocation() / WorldScaleFactor ).Size() / DeltaTime;
638   Объявляет — const float YawVelocity = (float) FMath::Abs( FMath::FindDeltaAngleDegrees( LastRoomSpaceHeadToWorld.GetRotation().Rotator().Yaw, RoomSpaceHeadToWorld.GetRotation().Rotator().Yaw ) ) / DeltaTime;
639   Объявляет — const float PitchVelocity = (float) FMath::Abs( FMath::FindDeltaAngleDegrees( LastRoomSpaceHeadToWorld.GetRotation().Rotator().Pitch, RoomSpaceHeadToWorld.GetRotation().Rotator().Pitch ) ) / DeltaTime;
640   Объявляет — const float RollVelocity = (float) FMath::Abs( FMath::FindDeltaAngleDegrees( LastRoomSpaceHeadToWorld.GetRotation().Rotator().Roll, RoomSpaceHeadToWorld.GetRotation().Rotator().Roll ) ) / DeltaTime;
641   Объявляет — const float RotationVelocity = YawVelocity + PitchVelocity + RollVelocity;
643   Объявляет — static float LastLocationVelocity = LocationVelocity;
644   Объявляет — static float LastRotationVelocity = RotationVelocity;
646   Объявляет — const float SmoothLocationVelocity = FMath::Lerp( LocationVelocity, LastLocationVelocity, VREd::HeadVelocitySmoothing->GetFloat() );
647   Объявляет — const float SmoothRotationVelocity = FMath::Lerp( RotationVelocity, LastRotationVelocity, VREd::HeadVelocitySmoothing->GetFloat() );
649   Записывает в LastLocationVelocity значение SmoothLocationVelocity
650   Записывает в LastRotationVelocity значение SmoothRotationVelocity
652   Записывает в LastRoomSpaceHeadToWorld значение RoomSpaceHeadToWorld
653   Записывает в LastWorldScaleFactor значение WorldScaleFactor
655   Объявляет — const float LocationVelocityAlpha = FMath::Clamp( SmoothLocationVelocity / MaxLocationVelocity, 0.0f, 1.0f );
656   Объявляет — const float RotationVelocityAlpha = FMath::Clamp( SmoothRotationVelocity / MaxRotationVelocity, 0.0f, 1.0f );
658   Объявляет — const FTransform HeadToWorld = WorldInteraction->GetHeadTransform();
661   Объявляет — FVector HeadLocationVelocityOffset = FVector::ZeroVector;
662   Вызывает HeadLocationVelocityOffset.InitFromString( VREd::HeadLocationVelocityOffset->GetString() )
663   Обновляет HeadLocationVelocityOffset операцией *= с WorldScaleFactor
665   Объявляет — const FColor Color = FColor::MakeFromColorTemperature( 6000.0f - LocationVelocityAlpha * 5000.0f );
666   Объявляет — const float Thickness = FMath::Lerp( MinThickness, MaxThickness, LocationVelocityAlpha );
667   Объявляет — const FTransform UIToHeadTransform = FTransform( FRotator( 0.0f, 0.0f, 0.0f ).Quaternion(), HeadLocationVelocityOffset );
668   Объявляет — const FTransform UIToWorld = UIToHeadTransform * HeadToWorld;
669   Вызывает DrawDebug2DDonut( GetWorld(), UIToWorld.ToMatrixNoScale(), MinInnerRadius, FMath::Lerp( MinInnerRadius, MaxOuterRadius, LocationVelocityAlpha ), 64, Color, false, 0.0f, SDPG_World, Thickness )
673   Объявляет — FVector HeadRotationVelocityOffset = FVector::ZeroVector;
674   Вызывает HeadRotationVelocityOffset.InitFromString( VREd::HeadRotationVelocityOffset->GetString() )
675   Обновляет HeadRotationVelocityOffset операцией *= с WorldScaleFactor
677   Объявляет — const FColor Color = FColor::MakeFromColorTemperature( 6000.0f - RotationVelocityAlpha * 5000.0f );
678   Объявляет — const float Thickness = FMath::Lerp( MinThickness, MaxThickness, RotationVelocityAlpha );
679   Объявляет — const FTransform UIToHeadTransform = FTransform( FRotator( 0.0f, 0.0f, 0.0f ).Quaternion(), HeadRotationVelocityOffset );
680   Объявляет — const FTransform UIToWorld = UIToHeadTransform * HeadToWorld;
681   Вызывает DrawDebug2DDonut( GetWorld(), UIToWorld.ToMatrixNoScale(), MinInnerRadius, FMath::Lerp( MinInnerRadius, MaxOuterRadius, RotationVelocityAlpha ), 64, Color, false, 0.0f, SDPG_World, Thickness )
685 Записывает в bFirstTick значение false
```

<a id="sym-1145353"></a>

## UVREditorMode::GetLaserForHand

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 688 · function

```
bool UVREditorMode::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

AST · строки 688–708

```
690 Если (UVREditorInteractor* Interactor = GetHandInteractor(InHand))
692   Объявляет — AVREditorTeleporter* Teleporter = Interactor->GetTeleportActor();
694   Объявляет — const bool bHasLaser = Interactor->GetControllerType() == EControllerType::AssistingLaser || Interactor->GetControllerType() == EControllerType::Laser || (Teleporter && Teleporter->IsAiming());
699   Если (bHasLaser)
701     Записывает в OutLaserStart значение Interactor->GetLaserStart()
702     Записывает в OutLaserEnd значение Interactor->GetLaserEnd()
703     Возвращает true
707 Возвращает false
```

<a id="sym-1145354"></a>

## UVREditorMode::GetRoomTransform

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 710 · function

```
FTransform UVREditorMode::GetRoomTransform() const
```

Возвращает результат WorldInteraction->GetRoomTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает WorldInteraction->GetRoomTransform()
```

<a id="sym-1145355"></a>

## UVREditorMode::SetRoomTransform

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 715 · function

```
void UVREditorMode::SetRoomTransform(const FTransform & NewRoomTransform)
```

Передаёт управление WorldInteraction->SetRoomTransform с аргументами  NewRoomTransform . Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает WorldInteraction->SetRoomTransform( NewRoomTransform )
```

<a id="sym-1145356"></a>

## UVREditorMode::GetRoomSpaceHeadTransform

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 720 · function

```
FTransform UVREditorMode::GetRoomSpaceHeadTransform() const
```

Возвращает результат WorldInteraction->GetRoomSpaceHeadTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–723

```
722 Возвращает WorldInteraction->GetRoomSpaceHeadTransform()
```

<a id="sym-1145357"></a>

## UVREditorMode::GetHeadTransform

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 725 · function

```
FTransform UVREditorMode::GetHeadTransform() const
```

Возвращает результат WorldInteraction->GetHeadTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает WorldInteraction->GetHeadTransform()
```

<a id="sym-1145358"></a>

## UVREditorMode::GetWorldInteraction

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 730 · function

```
const UViewportWorldInteraction & UVREditorMode::GetWorldInteraction() const
```

Границы Ctags · строки 730–733

```
732 Возвращает *WorldInteraction
```

<a id="sym-1145359"></a>

## UVREditorMode::GetWorldInteraction

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 735 · function

```
UViewportWorldInteraction & UVREditorMode::GetWorldInteraction()
```

Границы Ctags · строки 735–738

```
737 Возвращает *WorldInteraction
```

<a id="sym-1145360"></a>

## UVREditorMode::IsFullyInitialized

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 740 · function

```
bool UVREditorMode::IsFullyInitialized() const
```

AST · строки 740–743

```
742 Возвращает bIsFullyInitialized
```

<a id="sym-1145361"></a>

## UVREditorMode::IsShowingRadialMenu

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 745 · function

```
bool UVREditorMode::IsShowingRadialMenu(const UVREditorInteractor * Interactor) const
```

Возвращает результат UISystem->IsShowingRadialMenu с аргументами Interactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает UISystem->IsShowingRadialMenu(Interactor)
```

<a id="sym-1145362"></a>

## UVREditorMode::SetGameView

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 750 · function

```
void UVREditorMode::SetGameView(bool bGameView)
```

AST · строки 750–760

```
752 Если (TSharedPtr<SLevelViewport> Viewport = VREditorLevelViewportWeakPtr.Pin())
757   Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
758   Вызывает ViewportClient.EngineShowFlags.SetEditor(!bGameView)
```

<a id="sym-1145363"></a>

## UVREditorMode::IsInGameView

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 762 · function

```
bool UVREditorMode::IsInGameView() const
```

AST · строки 762–771

```
764 Если (TSharedPtr<SLevelViewport> Viewport = VREditorLevelViewportWeakPtr.Pin())
766   Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
767   Возвращает ViewportClient.EngineShowFlags.Editor == 0
770 Возвращает false
```

<a id="sym-1145364"></a>

## UVREditorMode::GetWorldScaleFactor

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 773 · function

```
float UVREditorMode::GetWorldScaleFactor() const
```

Возвращает результат WorldInteraction->GetWorldScaleFactor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает WorldInteraction->GetWorldScaleFactor()
```

<a id="sym-1145365"></a>

## UVREditorMode::ToggleFlashlight

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 778 · function

```
void UVREditorMode::ToggleFlashlight(UVREditorInteractor * Interactor)
```

AST · строки 778–804

```
780 Объявляет — UVREditorInteractor* MotionControllerInteractor = Cast<UVREditorInteractor>( Interactor );
781 Если ( MotionControllerInteractor )
783   Если ( FlashlightComponent == nullptr )
785     Записывает в FlashlightComponent значение NewObject<USpotLightComponent>( AvatarActor )
786     Вызывает AvatarActor->AddOwnedComponent( FlashlightComponent )
787     Вызывает FlashlightComponent->RegisterComponent()
788     Вызывает FlashlightComponent->SetMobility( EComponentMobility::Movable )
789     Вызывает FlashlightComponent->SetCastShadows( false )
790     Записывает в FlashlightComponent->bUseInverseSquaredFalloff значение false
792     Вызывает FlashlightComponent->SetLightFalloffExponent( 8.0f )
793     Вызывает FlashlightComponent->SetIntensity( 20.0f )
794     Вызывает FlashlightComponent->SetOuterConeAngle( 25.0f )
795     Вызывает FlashlightComponent->SetInnerConeAngle( 25.0f )
799   Объявляет — const FAttachmentTransformRules AttachmentTransformRules = FAttachmentTransformRules( EAttachmentRule::KeepRelative, true );
800   Вызывает FlashlightComponent->AttachToComponent( MotionControllerInteractor->GetMotionControllerComponent(), AttachmentTransformRules )
801   Записывает в bIsFlashlightOn значение !bIsFlashlightOn
802   Вызывает FlashlightComponent->SetVisibility( bIsFlashlightOn )
```

<a id="sym-1145366"></a>

## UVREditorMode::CycleTransformGizmoHandleType

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 806 · function

```
void UVREditorMode::CycleTransformGizmoHandleType()
```

AST · строки 806–816

```
808 Объявляет — EGizmoHandleTypes NewGizmoType = (EGizmoHandleTypes)( (uint8)WorldInteraction->GetCurrentGizmoType() + 1 );
810 Если ( NewGizmoType > EGizmoHandleTypes::Scale )
812   Записывает в NewGizmoType значение EGizmoHandleTypes::All
815 Вызывает WorldInteraction->SetGizmoHandleType( NewGizmoType )
```

<a id="sym-1145367"></a>

## UVREditorMode::GetHMDDeviceType

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 818 · function

```
FName UVREditorMode::GetHMDDeviceType() const
```

AST · строки 818–826

```
820 Если (HMDDeviceTypeOverride != NAME_None)
822   Возвращает HMDDeviceTypeOverride
825 Возвращает GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetSystemName() : FName()
```

<a id="sym-1145368"></a>

## UVREditorMode::GetColor

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 828 · function

```
FLinearColor UVREditorMode::GetColor(const EColors Color) const
```

AST · строки 828–831

```
830 Возвращает Colors[ (int32)Color ]
```

<a id="sym-1145369"></a>

## UVREditorMode::GetDefaultVRNearClipPlane

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 833 · function

```
float UVREditorMode::GetDefaultVRNearClipPlane() const
```

Возвращает результат VREd::DefaultVRNearClipPlane->GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает VREd::DefaultVRNearClipPlane->GetFloat()
```

<a id="sym-1145370"></a>

## UVREditorMode::RefreshVREditorSequencer

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 838 · function

```
void UVREditorMode::RefreshVREditorSequencer(class ISequencer * InCurrentSequencer)
```

AST · строки 838–846

```
840 Записывает в CurrentSequencer значение InCurrentSequencer
842 Если (bActuallyUsingVR && UISystem != nullptr)
844   Вызывает GetUISystem().UpdateSequencerUI()
```

<a id="sym-1145371"></a>

## UVREditorMode::RefreshActorPreviewWidget

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 848 · function

```
void UVREditorMode::RefreshActorPreviewWidget(TSharedRef<SWidget> InWidget,int32 Index,AActor * Actor,bool bIsPanelDetached)
```

AST · строки 848–862

```
850 Если (bActuallyUsingVR && UISystem != nullptr)
852   Если (bIsPanelDetached)
854     Вызывает GetUISystem().UpdateDetachedActorPreviewUI(InWidget, Index)
856   Иначе
858     Вызывает GetUISystem().UpdateActorPreviewUI(InWidget, Index, Actor)
```

<a id="sym-1145372"></a>

## UVREditorMode::UpdateExternalUMGUI

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 864 · function

```
void UVREditorMode::UpdateExternalUMGUI(const FVREditorFloatingUICreationContext & CreationContext)
```

AST · строки 864–870

```
866 Если (bActuallyUsingVR && UISystem != nullptr)
868   Вызывает GetUISystem().UpdateExternalUMGUI(CreationContext)
```

<a id="sym-1145373"></a>

## UVREditorMode::UpdateExternalSlateUI

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 872 · function

```
void UVREditorMode::UpdateExternalSlateUI(TSharedRef<SWidget> InWidget,FName Name,FVector2D InSize)
```

AST · строки 872–878

```
874 Если (bActuallyUsingVR && UISystem != nullptr)
876   Вызывает GetUISystem().UpdateExternalSlateUI(InWidget, Name, InSize)
```

<a id="sym-1145374"></a>

## UVREditorMode::GetCurrentSequencer

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 880 · function

```
class:ISequencer * UVREditorMode::GetCurrentSequencer()
```

AST · строки 880–883

```
882 Возвращает CurrentSequencer
```

<a id="sym-1145375"></a>

## UVREditorMode::IsHandAimingTowardsCapsule

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 885 · function

```
bool UVREditorMode::IsHandAimingTowardsCapsule(UViewportInteractor * Interactor,const FTransform & CapsuleTransform,FVector CapsuleStart,const FVector CapsuleEnd,const float CapsuleRadius,const float MinDistanceToCapsule,const FVector CapsuleFrontDirection,const float MinDotForAimingAtCapsule) const
```

AST · строки 885–947

```
887 Объявляет — bool bIsAimingTowards = false;
888 Объявляет — const float WorldScaleFactor = GetWorldScaleFactor();
890 Объявляет — FVector LaserPointerStart, LaserPointerEnd;
891 Если ( Interactor->GetLaserPointer( /* Out */ LaserPointerStart, /* Out */ LaserPointerEnd ) )
893   Объявляет — const FVector LaserPointerStartInCapsuleSpace = CapsuleTransform.InverseTransformPosition( LaserPointerStart );
894   Объявляет — const FVector LaserPointerEndInCapsuleSpace = CapsuleTransform.InverseTransformPosition( LaserPointerEnd );
896   Объявляет — FVector ClosestPointOnLaserPointer, ClosestPointOnUICapsule;
897   Вызывает FMath::SegmentDistToSegment( LaserPointerStartInCapsuleSpace, LaserPointerEndInCapsuleSpace, CapsuleStart, CapsuleEnd, /* Out */ ClosestPointOnLaserPointer, /* Out */ ClosestPointOnUICapsule )
903   Объявляет — const bool bIsClosestPointInsideCapsule = ( ClosestPointOnLaserPointer - ClosestPointOnUICapsule ).Size() <= CapsuleRadius;
905   Объявляет — const FVector TowardLaserPointerVector = ( ClosestPointOnLaserPointer - ClosestPointOnUICapsule ).GetSafeNormal();
908   Обновляет ClosestPointOnUICapsule операцией += с TowardLaserPointerVector * CapsuleRadius
910   Ветка препроцессора — #if 0 // @todo vreditor debug
912     Объявляет — const float RenderCapsuleLength = (float) ( CapsuleEnd - CapsuleStart ).Size() + CapsuleRadius * 2.0f;
914     Ветка препроцессора — #if 0
916       Вызывает DrawDebugCapsule( GetWorld(), CapsuleTransform.TransformPosition( CapsuleStart + ( CapsuleEnd - CapsuleStart ) * 0.5f ), RenderCapsuleLength * 0.5f, CapsuleRadius, CapsuleTransform.GetRotation() * FRotator( 90.0f, 0, 0 ).Quaternion(), FColor::Green, false, 0.0f )
919     Вызывает DrawDebugLine( GetWorld(), CapsuleTransform.TransformPosition( ClosestPointOnLaserPointer ), CapsuleTransform.TransformPosition( ClosestPointOnUICapsule ), FColor::Green, false, 0.0f )
920     Вызывает DrawDebugSphere( GetWorld(), CapsuleTransform.TransformPosition( ClosestPointOnLaserPointer ), 1.5f * WorldScaleFactor, 32, FColor::Red, false, 0.0f )
921     Вызывает DrawDebugSphere( GetWorld(), CapsuleTransform.TransformPosition( ClosestPointOnUICapsule ), 1.5f * WorldScaleFactor, 32, FColor::Green, false, 0.0f )
926   Если ( bIsClosestPointInsideCapsule || ( ClosestPointOnUICapsule - ClosestPointOnLaserPointer ).Size() <= MinDistanceToCapsule )
929     Объявляет — const FVector LaserPointerDirectionInCapsuleSpace = ( LaserPointerEndInCapsuleSpace - LaserPointerStartInCapsuleSpace ).GetSafeNormal();
931     Ветка препроцессора — #if 0 // @todo vreditor debug
933       Вызывает DrawDebugLine( GetWorld(), CapsuleTransform.TransformPosition( FVector::ZeroVector ), CapsuleTransform.TransformPosition( CapsuleFrontDirection * 5.0f ), FColor::Yellow, false, 0.0f )
934       Вызывает DrawDebugLine( GetWorld(), CapsuleTransform.TransformPosition( FVector::ZeroVector ), CapsuleTransform.TransformPosition( -LaserPointerDirectionInCapsuleSpace * 5.0f ), FColor::Purple, false, 0.0f )
938     Объявляет — const float Dot = (float) FVector::DotProduct( CapsuleFrontDirection, -LaserPointerDirectionInCapsuleSpace );
939     Если ( Dot >= MinDotForAimingAtCapsule )
941       Записывает в bIsAimingTowards значение true
946 Возвращает bIsAimingTowards
```

<a id="sym-1145376"></a>

## UVREditorMode::GetHandInteractor

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 949 · function

```
UVREditorInteractor * UVREditorMode::GetHandInteractor(const EControllerHand ControllerHand) const
```

AST · строки 949–960

```
951 Перебор — for (UVREditorInteractor* Interactor : Interactors)
953   Если (Interactor->GetControllerSide() == ControllerHand)
955     Возвращает Interactor
959 Возвращает nullptr
```

<a id="sym-1145377"></a>

## UVREditorMode::SnapSelectedActorsToGround

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 962 · function

```
void UVREditorMode::SnapSelectedActorsToGround()
```

AST · строки 962–976

```
964 Объявляет — TSharedPtr<SLevelViewport> LevelEditorViewport = StaticCastSharedPtr<SLevelViewport>(WorldInteraction->GetDefaultOptionalViewportClient()->GetEditorViewportWidget());
965 Если (LevelEditorViewport.IsValid())
967   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
968   Объявляет — const FLevelEditorCommands& Commands = LevelEditorModule.GetLevelEditorCommands();
969   Объявляет — const TSharedPtr< FUICommandList >& CommandList = LevelEditorViewport->GetParentLevelEditor().Pin()->GetLevelEditorActions();
971   Вызывает CommandList->ExecuteAction(Commands.SnapBottomCenterBoundsToFloor.ToSharedRef())
974   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1145378"></a>

## UVREditorMode::GetSavedEditorState

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 978 · function

```
const UVREditorMode::FSavedEditorState & UVREditorMode::GetSavedEditorState() const
```

Границы Ctags · строки 978–982

```
980 Объявляет — const FSavedEditorState& SavedEditorState = static_cast<const FSavedEditorState&>(SavedEditorStateChecked());
981 Возвращает SavedEditorState
```

<a id="sym-1145379"></a>

## UVREditorMode::SaveSequencerSettings

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 984 · function

```
void UVREditorMode::SaveSequencerSettings(bool bInKeyAllEnabled,EAutoChangeMode InAutoChangeMode,const class USequencerSettings & InSequencerSettings)
```

AST · строки 984–989

```
986 Объявляет — FSavedEditorState& SavedEditorState = static_cast<FSavedEditorState&>(SavedEditorStateChecked());
987 Записывает в SavedEditorState.bKeyAllEnabled значение bInKeyAllEnabled
988 Записывает в SavedEditorState.AutoChangeMode значение InAutoChangeMode
```

<a id="sym-1145380"></a>

## UVREditorMode::TransitionWorld

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 991 · function

```
void UVREditorMode::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

AST · строки 991–996

```
993 Вызывает Super::TransitionWorld(NewWorld, TransitionState)
995 Вызывает UISystem->TransitionWorld(NewWorld, TransitionState)
```

<a id="sym-1145381"></a>

## UVREditorMode::RestoreWorldToMeters

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 999 · function

```
void UVREditorMode::RestoreWorldToMeters()
```

AST с фрагментами · строки 999–1007

```
1001 Объявляет — const FSavedEditorState& SavedEditorState = static_cast<const FSavedEditorState&>(SavedEditorStateChecked());
1003 Объявляет — const float DefaultWorldToMeters = VREd::DefaultWorldToMeters->GetFloat();
1004 Записывает в GetWorld()->GetWorldSettings()->WorldToMeters значение DefaultWorldToMeters != 0.0f ? DefaultWorldToMeters : SavedEditorState.WorldToMetersScale
1005 Объявляет — ENGINE_API extern float GNewWorldToMetersScale;
1006 Записывает в GNewWorldToMetersScale значение 0.0f
```

<a id="sym-1145382"></a>

## UVREditorMode::CreateMotionControllerMesh

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1009 · function

```
UStaticMeshComponent * UVREditorMode::CreateMotionControllerMesh(AActor * OwningActor,USceneComponent * AttachmentToComponent,UStaticMesh * OptionalControllerMesh)
```

AST · строки 1009–1030

```
1011 Объявляет — UStaticMesh* ControllerMesh = OptionalControllerMesh;
1013 Если (ControllerMesh == nullptr)
1015   Если (GetHMDDeviceType() == FName(TEXT("SteamVR")))
1017     Записывает в ControllerMesh значение AssetContainer->VivePreControllerMesh
1019   Иначе
1019     Если (GetHMDDeviceType() == FName(TEXT("OculusHMD")))
1021       Записывает в ControllerMesh значение AssetContainer->OculusControllerMesh
1023     Иначе
1025       Записывает в ControllerMesh значение AssetContainer->GenericControllerMesh
1029 Возвращает CreateMesh(OwningActor, ControllerMesh, AttachmentToComponent)
```

<a id="sym-1145383"></a>

## UVREditorMode::CreateMesh

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1032 · function

```
UStaticMeshComponent * UVREditorMode::CreateMesh(AActor * OwningActor,const FString & MeshName,USceneComponent * AttachmentToComponent)
```

AST · строки 1032–1037

```
1034 Объявляет — UStaticMesh* Mesh = LoadObject<UStaticMesh>(nullptr, *MeshName);
1035 Вызывает check(Mesh != nullptr)
1036 Возвращает CreateMesh(OwningActor, Mesh, AttachmentToComponent)
```

<a id="sym-1145384"></a>

## UVREditorMode::CreateMesh

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1039 · function

```
UStaticMeshComponent * UVREditorMode::CreateMesh(AActor * OwningActor,UStaticMesh * Mesh,USceneComponent * AttachmentToComponent)
```

AST · строки 1039–1055

```
1041 Объявляет — UStaticMeshComponent* CreatedMeshComponent = NewObject<UStaticMeshComponent>(OwningActor);
1042 Вызывает OwningActor->AddOwnedComponent(CreatedMeshComponent)
1043 Если (AttachmentToComponent != nullptr)
1045   Вызывает CreatedMeshComponent->SetupAttachment(AttachmentToComponent)
1048 Вызывает CreatedMeshComponent->RegisterComponent()
1050 Вызывает CreatedMeshComponent->SetStaticMesh(Mesh)
1051 Вызывает CreatedMeshComponent->SetMobility(EComponentMobility::Movable)
1052 Вызывает CreatedMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
1053 Вызывает CreatedMeshComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
1054 Возвращает CreatedMeshComponent
```

<a id="sym-1145385"></a>

## UVREditorMode::GetAssetContainer

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1057 · function

```
const UVREditorAssetContainer & UVREditorMode::GetAssetContainer() const
```

Границы Ctags · строки 1057–1060

```
1059 Возвращает *AssetContainer
```

<a id="sym-1145386"></a>

## UVREditorMode::LoadAssetContainer

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1062 · function

```
UVREditorAssetContainer & UVREditorMode::LoadAssetContainer()
```

Границы Ctags · строки 1062–1067

```
1064 Объявляет — UVREditorAssetContainer* AssetContainer = LoadObject<UVREditorAssetContainer>(nullptr, UVREditorMode::AssetContainerPath);
1065 Вызывает checkf(AssetContainer, TEXT("Failed to load ViewportInteractionAssetContainer (%s). See log for reason."), UVREditorMode::AssetContainerPath)
1066 Возвращает *AssetContainer
```

<a id="sym-1145387"></a>

## UVREditorMode::PlaySound

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1069 · function

```
void UVREditorMode::PlaySound(USoundBase * SoundBase,const FVector & InWorldLocation,const float InVolume)
```

AST · строки 1069–1076

```
1071 Если (IsActive() && bIsFullyInitialized && GEditor != nullptr && GEditor->CanPlayEditorSound())
1073   Объявляет — const float Volume = InVolume*VREd::SFXMultiplier->GetFloat();
1074   Вызывает UGameplayStatics::PlaySoundAtLocation(GetWorld(), SoundBase, InWorldLocation, Volume)
```

<a id="sym-1145388"></a>

## UVREditorMode::IsAimingTeleport

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1078 · function

```
bool UVREditorMode::IsAimingTeleport() const
```

Возвращает результат TeleportActor->IsAiming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает TeleportActor->IsAiming()
```

<a id="sym-1145389"></a>

## UVREditorMode::ToggleDebugMode

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1084 · function

```
void UVREditorMode::ToggleDebugMode()
```

AST · строки 1084–1093

```
1086 Записывает в UVREditorMode::bDebugModeEnabled значение !UVREditorMode::bDebugModeEnabled
1087 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
1088 Объявляет — UVREditorMode* VRMode = VREditorModule.GetVRMode();
1089 Если (VRMode != nullptr)
1091   Вызывает VRMode->OnToggleDebugMode().Broadcast(UVREditorMode::bDebugModeEnabled)
```

<a id="sym-1145390"></a>

## UVREditorMode::IsDebugModeEnabled

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1096 · function

```
bool UVREditorMode::IsDebugModeEnabled()
```

AST · строки 1096–1099

```
1098 Возвращает UVREditorMode::bDebugModeEnabled
```

<a id="sym-1145391"></a>

## UVREditorMode::GetTeleportActor

Source/Editor/VREditor/Private/VREditorMode.cpp, строка 1101 · function

```
class:AVREditorTeleporter * UVREditorMode::GetTeleportActor()
```

AST · строки 1101–1104

```
1103 Возвращает TeleportActor
```

<a id="sym-1145392"></a>

## UVREditorModeBase::Init

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 27 · function

```
void UVREditorModeBase::Init()
```

AST · строки 27–38

```
29 Вызывает Super::Init()
32 Записывает в GEnableVREditorHacks значение true
34 Если (!SavedEditorStatePtr)
36   Записывает в SavedEditorStatePtr значение CreateSavedState()
```

<a id="sym-1145393"></a>

## UVREditorModeBase::Shutdown

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 40 · function

```
void UVREditorModeBase::Shutdown()
```

AST · строки 40–46

```
43 Записывает в GEnableVREditorHacks значение false
45 Вызывает Super::Shutdown()
```

<a id="sym-1145394"></a>

## UE::VREditor::Private::TryGetActiveViewport

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 51 · function

```
TSharedPtr<SLevelViewport> UE::VREditor::Private::TryGetActiveViewport()
```

AST · строки 51–61

```
53 Объявляет — const TSharedRef<ILevelEditor>& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor().ToSharedRef();
54 Объявляет — TSharedPtr<IAssetViewport> ActiveViewport = LevelEditor->GetActiveViewportInterface();
55 Если (!ActiveViewport)
57   Возвращает nullptr
60 Возвращает StaticCastSharedRef<SLevelViewport>(ActiveViewport->AsWidget())
```

<a id="sym-1145395"></a>

## UVREditorModeBase::Enter

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 65 · function

```
void UVREditorModeBase::Enter()
```

AST · строки 65–90

```
67 Объявляет — using namespace UE::VREditor::Private;
69 Объявляет — TSharedPtr<SLevelViewport> ActiveLevelViewport = TryGetActiveViewport();
71 Если (ActiveLevelViewport && ActiveLevelViewport->GetCommandList() && FLevelViewportCommands::Get().SetDefaultViewportType)
73   Вызывает ActiveLevelViewport->GetCommandList()->TryExecuteAction( FLevelViewportCommands::Get().SetDefaultViewportType.ToSharedRef())
78   Записывает в ActiveLevelViewport значение TryGetActiveViewport()
81 Если (!ensure(ActiveLevelViewport))
83   Завершает вызов без значения
86 Вызывает ActiveLevelViewport->RemoveAllPreviews(true)
87 Вызывает StartViewport(ActiveLevelViewport)
89 Вызывает OnVRModeEntryCompleteEvent.Broadcast()
```

<a id="sym-1145396"></a>

## UVREditorModeBase::Exit

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 93 · function

```
void UVREditorModeBase::Exit(bool bShouldDisableStereo)
```

AST · строки 93–97

```
95 Вызывает CloseViewport(bShouldDisableStereo)
96 Вызывает VREditorLevelViewportWeakPtr.Reset()
```

<a id="sym-1145397"></a>

## UVREditorModeBase::GetLevelViewportPossessedForVR

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 100 · function

```
const SLevelViewport & UVREditorModeBase::GetLevelViewportPossessedForVR() const
```

Границы Ctags · строки 100–104

```
102 Вызывает check(VREditorLevelViewportWeakPtr.IsValid())
103 Возвращает *VREditorLevelViewportWeakPtr.Pin()
```

<a id="sym-1145398"></a>

## UVREditorModeBase::GetLevelViewportPossessedForVR

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 107 · function

```
SLevelViewport & UVREditorModeBase::GetLevelViewportPossessedForVR()
```

Границы Ctags · строки 107–111

```
109 Вызывает check(VREditorLevelViewportWeakPtr.IsValid())
110 Возвращает *VREditorLevelViewportWeakPtr.Pin()
```

<a id="sym-1145399"></a>

## UVREditorModeBase::StartViewport

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 114 · function

```
void UVREditorModeBase::StartViewport(TSharedPtr<SLevelViewport> Viewport)
```

AST · строки 114–197

```
116 Вызывает check(Viewport)
118 Записывает в VREditorLevelViewportWeakPtr значение Viewport
120 Объявляет — FBaseSavedEditorState& SavedEditorState = SavedEditorStateChecked();
121 Объявляет — FLevelEditorViewportClient& VRViewportClient = Viewport->GetLevelViewportClient();
125 Записывает в SavedEditorState.ViewportType значение VRViewportClient.GetViewportType()
126 Вызывает VRViewportClient.SetViewportType(LVT_Perspective)
133 Записывает в SavedEditorState.ViewLocation значение VRViewportClient.GetViewLocation()
134 Записывает в SavedEditorState.ViewRotation значение VRViewportClient.GetViewRotation()
138 Записывает в SavedEditorState.bLockedPitch значение VRViewportClient.GetCameraController()->GetConfig().bLockedPitch
139 Если (bActuallyUsingVR)
141   Записывает в VRViewportClient.GetCameraController()->AccessConfig().bLockedPitch значение true
145 Вызывает VRViewportClient.SetVREditView(true)
147 Записывает в SavedEditorState.bRealTime значение VRViewportClient.IsRealtime()
148 Вызывает VRViewportClient.SetRealtime(true)
150 Записывает в SavedEditorState.ShowFlags значение VRViewportClient.EngineShowFlags
153 Записывает в VRViewportClient.bAlwaysShowModeWidgetAfterSelectionChanges значение false
156 Записывает в SavedEditorState.NearClipPlane значение GNearClippingPlane
158 Вызывает SetNearClipPlaneGlobals(VREd::DefaultVRNearClipPlane->GetFloat())
160 Записывает в SavedEditorState.bOnScreenMessages значение GAreScreenMessagesEnabled
161 Записывает в GAreScreenMessagesEnabled значение false
164 Объявляет — const float DefaultWorldToMeters = VREd::DefaultWorldToMeters->GetFloat();
165 Объявляет — const float SavedWorldToMeters = DefaultWorldToMeters != 0.0f ? DefaultWorldToMeters : VRViewportClient.GetWorld()->GetWorldSettings()->WorldToMeters;
166 Записывает в SavedEditorState.WorldToMetersScale значение SavedWorldToMeters
168 Если (bActuallyUsingVR)
170   Записывает в SavedEditorState.TrackingOrigin значение GEngine->XRSystem->GetTrackingOrigin()
171   Вызывает GEngine->XRSystem->SetTrackingOrigin(EHMDTrackingOrigin::LocalFloor)
175 Записывает в GCurrentLevelEditingViewportClient значение &VRViewportClient
178 Записывает в SavedEditorState.bCinematicControlViewport значение VRViewportClient.AllowsCinematicControl()
179 Вызывает VRViewportClient.SetAllowCinematicControl(false)
181 Записывает в VRViewportClient.bEnableFading значение false
182 Записывает в VRViewportClient.bEnableColorScaling значение false
183 Вызывает VRViewportClient.Invalidate(true)
185 Если (bActuallyUsingVR)
187   Если (!Viewport->IsImmersive())
190     Объявляет — const bool bWantImmersive = true;
191     Объявляет — const bool bAllowAnimation = false;
192     Вызывает Viewport->MakeImmersive(bWantImmersive, bAllowAnimation)
195   Вызывает EnableStereo()
```

<a id="sym-1145400"></a>

## UVREditorModeBase::CloseViewport

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 199 · function

```
void UVREditorModeBase::CloseViewport(const bool bShouldDisableStereo)
```

AST с фрагментами · строки 199–248

```
201 Объявляет — FBaseSavedEditorState& SavedEditorState = SavedEditorStateChecked();
203 Если (bActuallyUsingVR && bShouldDisableStereo)
205   Вызывает DisableStereo()
208 Если (TSharedPtr<SLevelViewport> VREditorLevelViewport = GetVrLevelViewport())
210   Если ( bShouldDisableStereo && bActuallyUsingVR )
213     Объявляет — const bool bWantImmersive = false;
214     Объявляет — const bool bAllowAnimation = false;
215     Вызывает VREditorLevelViewport->MakeImmersive(bWantImmersive, bAllowAnimation)
218   Объявляет — FLevelEditorViewportClient& VRViewportClient = VREditorLevelViewport->GetLevelViewportClient();
221   Вызывает VRViewportClient.SetViewportType(SavedEditorState.ViewportType)
222   Записывает в VRViewportClient.GetCameraController()->AccessConfig().bLockedPitch значение SavedEditorState.bLockedPitch
223   Записывает в VRViewportClient.bAlwaysShowModeWidgetAfterSelectionChanges значение SavedEditorState.bAlwaysShowModeWidgetAfterSelectionChanges
224   Записывает в VRViewportClient.EngineShowFlags значение SavedEditorState.ShowFlags
225   Вызывает VRViewportClient.SetVREditView(false)
226   Вызывает VRViewportClient.SetAllowCinematicControl(SavedEditorState.bCinematicControlViewport)
227   Записывает в VRViewportClient.bEnableFading значение true
228   Записывает в VRViewportClient.bEnableColorScaling значение true
229   Вызывает VRViewportClient.Invalidate(true)
231   Вызывает VRViewportClient.SetRealtime(SavedEditorState.bRealTime)
233   Вызывает SetNearClipPlaneGlobals(SavedEditorState.NearClipPlane)
235   Записывает в GAreScreenMessagesEnabled значение SavedEditorState.bOnScreenMessages
237   Если (bActuallyUsingVR)
239     Вызывает GEngine->XRSystem->SetTrackingOrigin(SavedEditorState.TrackingOrigin)
243   Объявляет — const float DefaultWorldToMeters = VREd::DefaultWorldToMeters->GetFloat();
244   Записывает в GetWorld()->GetWorldSettings()->WorldToMeters значение DefaultWorldToMeters != 0.0f ? DefaultWorldToMeters : SavedEditorState.WorldToMetersScale
245   Объявляет — ENGINE_API extern float GNewWorldToMetersScale;
246   Записывает в GNewWorldToMetersScale значение 0.0f
```

<a id="sym-1145401"></a>

## UVREditorModeBase::StereoViewportSetup

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 251 · function

```
void UVREditorModeBase::StereoViewportSetup(TSharedRef<SLevelViewport> Viewport)
```

AST · строки 251–269

```
253 Вызывает Viewport->EnableStereoRendering(true)
254 Вызывает Viewport->SetRenderDirectlyToWindow(true)
256 Если (TSharedPtr<SViewport> ViewportWidget = Viewport->GetViewportWidget().Pin(); ensure(ViewportWidget))
258   Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.ToSharedRef();
259   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(ViewportWidgetRef);
260   Объявляет — TSharedPtr<ISlateViewport> SlateViewport = ViewportWidgetRef->GetViewportInterface().Pin();
261   Если (ensure(ParentWindow) && ensure(SlateViewport))
266     Вызывает ParentWindow->SetViewport(SlateViewport.ToSharedRef())
```

<a id="sym-1145402"></a>

## UVREditorModeBase::StereoViewportShutdown

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 272 · function

```
void UVREditorModeBase::StereoViewportShutdown(TSharedRef<SLevelViewport> Viewport)
```

AST · строки 272–290

```
274 Вызывает Viewport->EnableStereoRendering(false)
275 Вызывает Viewport->SetRenderDirectlyToWindow(false)
277 Если (TSharedPtr<SViewport> ViewportWidget = Viewport->GetViewportWidget().Pin(); ensure(ViewportWidget))
279   Объявляет — TSharedRef<SViewport> ViewportWidgetRef = ViewportWidget.ToSharedRef();
280   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(ViewportWidgetRef);
281   Объявляет — TSharedPtr<ISlateViewport> SlateViewport = ViewportWidgetRef->GetViewportInterface().Pin();
282   Если (ensure(ParentWindow) && ensure(SlateViewport))
287     Вызывает ParentWindow->UnsetViewport(SlateViewport.ToSharedRef())
```

<a id="sym-1145403"></a>

## UVREditorModeBase::EnableStereo

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 293 · function

```
void UVREditorModeBase::EnableStereo()
```

AST · строки 293–304

```
295 Если (TSharedPtr<SLevelViewport> Viewport = GetVrLevelViewport(); ensure(Viewport))
297   Вызывает StereoViewportSetup(Viewport.ToSharedRef())
300 Если (GEngine->XRSystem)
302   Вызывает GEngine->StereoRenderingDevice->EnableStereo(true)
```

<a id="sym-1145404"></a>

## UVREditorModeBase::DisableStereo

Source/Editor/VREditor/Private/VREditorModeBase.cpp, строка 307 · function

```
void UVREditorModeBase::DisableStereo()
```

AST · строки 307–318

```
309 Если (GEngine->XRSystem)
311   Вызывает GEngine->StereoRenderingDevice->EnableStereo(false)
314 Если (TSharedPtr<SLevelViewport> Viewport = GetVrLevelViewport(); ensure(Viewport))
316   Вызывает StereoViewportShutdown(Viewport.ToSharedRef())
```

<a id="sym-1145405"></a>

## FVREditorModeManager::FVREditorModeManager

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 32 · function

```
FVREditorModeManager::FVREditorModeManager()
```

AST · строки 32–49

```
32 Инициализирует — : CurrentVREditorMode( nullptr ), bEnableVRRequest( false ), HMDWornState( EHMDWornState::Unknown ), bAddedViewportWorldInteractionExtension( false )
38 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
39 Если (AssetRegistry.IsLoadingAssets())
41   Вызывает AssetRegistry.OnFilesLoaded().AddRaw(this, &FVREditorModeManager::HandleAssetFilesLoaded)
43 Иначе
45   Вызывает HandleAssetFilesLoaded()
48 Вызывает FEditorDelegates::OnEditorPreExit.AddRaw(this, &FVREditorModeManager::HandleEditorPreExit)
```

<a id="sym-1145406"></a>

## FVREditorModeManager::~FVREditorModeManager

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 51 · function

```
FVREditorModeManager::~FVREditorModeManager()
```

AST · строки 51–70

```
53 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(AssetRegistryConstants::ModuleName))
55   Если (IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet())
57     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
58     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
59     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
63 Если (IsValid(CurrentVREditorMode))
65   Вызывает CurrentVREditorMode->OnVRModeEntryComplete().RemoveAll(this)
66   Записывает в CurrentVREditorMode значение nullptr
69 Вызывает FEditorDelegates::OnEditorPreExit.RemoveAll(this)
```

<a id="sym-1145407"></a>

## FVREditorModeManager::Tick

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 72 · function

```
void FVREditorModeManager::Tick(const float DeltaTime)
```

AST · строки 72–108

```
75 Объявляет — IHeadMountedDisplay * const HMD = GEngine != nullptr && GEngine->XRSystem.IsValid() ? GEngine->XRSystem->GetHMDDevice() : nullptr;
76 Если (GetDefault<UVRModeSettings>()->bEnableAutoVREditMode && HMD && FPlatformApplicationMisc::IsThisApplicationForeground())
80   Объявляет — const EHMDWornState::Type LatestHMDWornState = HMD->GetHMDWornState();
81   Если (HMDWornState != LatestHMDWornState)
83     Записывает в HMDWornState значение LatestHMDWornState
84     Если (HMDWornState == EHMDWornState::Worn && CurrentVREditorMode == nullptr)
86       Вызывает EnableVREditor( true, false )
88     Иначе
88       Если (HMDWornState == EHMDWornState::NotWorn && CurrentVREditorMode != nullptr)
90         Вызывает EnableVREditor( false, false )
95 Если (CurrentVREditorMode != nullptr && CurrentVREditorMode->WantsToExitMode())
98   Объявляет — const bool bShouldDisableStereo = true;
99   Вызывает CloseVREditor( bShouldDisableStereo )
103 Если (bEnableVRRequest)
105   Вызывает EnableVREditor(true, false)
106   Записывает в bEnableVRRequest значение false
```

<a id="sym-1145408"></a>

## FVREditorModeManager::IsTickable

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 110 · function

```
bool FVREditorModeManager::IsTickable() const
```

AST · строки 110–114

```
112 Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
113 Возвращает CurrentProject != nullptr
```

<a id="sym-1145409"></a>

## FVREditorModeManager::EnableVREditor

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 116 · function

```
void FVREditorModeManager::EnableVREditor(const bool bEnable,const bool bForceWithoutHMD)
```

AST · строки 116–133

```
119 Объявляет — const bool bIsEnabled = IsValid(CurrentVREditorMode);
120 Если (bEnable != bIsEnabled)
122   Если ( bEnable && ( IsVREditorAvailable() || bForceWithoutHMD ))
124     Вызывает StartVREditorMode(bForceWithoutHMD)
126   Иначе
126     Если ( !bEnable )
129       Объявляет — const bool bShouldDisableStereo = true;
130       Вызывает CloseVREditor( bShouldDisableStereo )
```

<a id="sym-1145410"></a>

## FVREditorModeManager::IsVREditorActive

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 135 · function

```
bool FVREditorModeManager::IsVREditorActive() const
```

AST · строки 135–138

```
137 Возвращает CurrentVREditorMode != nullptr && CurrentVREditorMode->IsActive()
```

<a id="sym-1145411"></a>

## FVREditorModeManager::IsVREditorAvailable

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 140 · function

```
bool FVREditorModeManager::IsVREditorAvailable() const
```

AST · строки 140–165

```
142 Если (!GetDefault<UVRModeSettings>()->ModeClass.LoadSynchronous())
144   Возвращает false
147 Если (GEditor->IsPlayingSessionInEditor())
149   Возвращает false
152 Если (!GEngine->XRSystem.IsValid())
154   Возвращает false
157 Объявляет — const TSharedRef<ILevelEditor>& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor").GetFirstLevelEditor().ToSharedRef();
158 Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditor->GetActiveViewportInterface();
159 Если (!ActiveLevelViewport.IsValid())
161   Возвращает false
164 Возвращает GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->IsHMDConnected()
```

<a id="sym-1145412"></a>

## FVREditorModeManager::IsVREditorButtonActive

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 167 · function

```
bool FVREditorModeManager::IsVREditorButtonActive() const
```

AST · строки 167–171

```
169 Объявляет — const bool bAnyModeAvailable = CachedModeClassPaths.Num() > 0;
170 Возвращает bAnyModeAvailable
```

<a id="sym-1145413"></a>

## FVREditorModeManager::GetCurrentVREditorMode

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 174 · function

```
UVREditorModeBase * FVREditorModeManager::GetCurrentVREditorMode()
```

AST · строки 174–177

```
176 Возвращает CurrentVREditorMode
```

<a id="sym-1145414"></a>

## FVREditorModeManager::AddReferencedObjects

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 179 · function

```
void FVREditorModeManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  CurrentVREditorMode . Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Collector.AddReferencedObject( CurrentVREditorMode )
```

<a id="sym-1145415"></a>

## FVREditorModeManager::HandleModeEntryComplete

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 184 · function

```
void FVREditorModeManager::HandleModeEntryComplete()
```

AST · строки 184–191

```
187 Если (CurrentVREditorMode->IsActuallyUsingVR())
189   Вызывает OnVREditingModeEnterHandle.Broadcast()
```

<a id="sym-1145416"></a>

## FVREditorModeManager::StartVREditorMode

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 193 · function

```
void FVREditorModeManager::StartVREditorMode(const bool bForceWithoutHMD)
```

AST · строки 193–240

```
195 Если (!IsEngineExitRequested())
197   Объявляет — UVREditorModeBase* VRMode = nullptr;
199   Объявляет — UWorld* World = GEditor->bIsSimulatingInEditor ? GEditor->PlayWorld : GWorld;
200   Объявляет — UEditorWorldExtensionCollection* ExtensionCollection = GEditor->GetEditorWorldExtensionsManager()->GetEditorWorldExtensions(World);
201   Вызывает check(ExtensionCollection != nullptr)
204   Объявляет — const TSoftClassPtr<UVREditorModeBase> ModeClassSoft = GetDefault<UVRModeSettings>()->ModeClass;
205   Вызывает ModeClassSoft.LoadSynchronous()
206   Вызывает check(ModeClassSoft.IsValid())
208   Записывает в VRMode значение NewObject<UVREditorModeBase>(World, ModeClassSoft.Get())
209   Вызывает check(VRMode != nullptr)
210   Вызывает VRMode->OnVRModeEntryComplete().AddRaw(this, &FVREditorModeManager::HandleModeEntryComplete)
211   Вызывает ExtensionCollection->AddExtension(VRMode)
212   Записывает в CurrentVREditorMode значение VRMode
217   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>( "LevelEditor" );
218   Вызывает LevelEditor.OnMapChanged().AddRaw( this, &FVREditorModeManager::OnMapChanged )
221   Вызывает VRMode->SetActuallyUsingVR( !bForceWithoutHMD )
222   Вызывает VRMode->Enter()
226   Если (FEngineAnalytics::IsAvailable())
228     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.InitVREditorMode"), FAnalyticsEventAttribute(TEXT("Enterprise"), IProjectManager::Get().IsEnterpriseProject()))
231     Если (CurrentVREditorMode && CurrentVREditorMode->IsActuallyUsingVR())
233       Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
234       Объявляет — FString HMDName = GEditor->XRSystem->GetSystemName().ToString();
235       Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("HMDDevice"), HMDName))
236       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.EnterVRMode"), Attributes)
```

<a id="sym-1145417"></a>

## FVREditorModeManager::CloseVREditor

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 242 · function

```
void FVREditorModeManager::CloseVREditor(const bool bShouldDisableStereo)
```

AST · строки 242–272

```
244 Объявляет — FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>( "LevelEditor" );
245 Если ( LevelEditor != nullptr )
247   Вызывает LevelEditor->OnMapChanged().RemoveAll( this )
250 Если ( CurrentVREditorMode != nullptr )
252   Вызывает CurrentVREditorMode->Exit( bShouldDisableStereo )
254   Объявляет — UEditorWorldExtensionCollection* Collection = CurrentVREditorMode->GetOwningCollection();
255   Вызывает check(Collection != nullptr)
256   Вызывает Collection->RemoveExtension(CurrentVREditorMode)
258   Если (CurrentVREditorMode->IsActuallyUsingVR())
261     Если (FEngineAnalytics::IsAvailable())
263       Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.ExitVRMode"))
266     Вызывает OnVREditingModeExitHandle.Broadcast()
269   Вызывает CurrentVREditorMode->MarkAsGarbage()
270   Записывает в CurrentVREditorMode значение nullptr
```

<a id="sym-1145418"></a>

## FVREditorModeManager::SetDirectWorldToMeters

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 274 · function

```
void FVREditorModeManager::SetDirectWorldToMeters(const float NewWorldToMeters)
```

AST с фрагментами · строки 274–279

```
276 Записывает в GWorld->GetWorldSettings()->WorldToMeters значение NewWorldToMeters
277 Объявляет — ENGINE_API extern float GNewWorldToMetersScale;
278 Записывает в GNewWorldToMetersScale значение 0.0f
```

<a id="sym-1145419"></a>

## FVREditorModeManager::OnMapChanged

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 281 · function

```
void FVREditorModeManager::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 281–294

```
283 Если ( CurrentVREditorMode && CurrentVREditorMode->IsActive() )
286   Объявляет — const bool bShouldDisableStereo = false;
287   Вызывает CloseVREditor( bShouldDisableStereo )
288   Если (MapChangeType != EMapChangeType::SaveMap)
290     Записывает в bEnableVRRequest значение true
293 Записывает в CurrentVREditorMode значение nullptr
```

<a id="sym-1145420"></a>

## FVREditorModeManager::GetConcreteModeClasses

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 296 · function

```
void FVREditorModeManager::GetConcreteModeClasses(TArray<UClass * > & OutModeClasses) const
```

AST · строки 296–305

```
298 Перебор — for (const FTopLevelAssetPath& ClassPath : CachedModeClassPaths)
300   Если (UClass* Class = TryGetConcreteModeClass(ClassPath))
302     Вызывает OutModeClasses.Add(Class)
```

<a id="sym-1145421"></a>

## FVREditorModeManager::TryGetConcreteModeClass

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 307 · function

```
UClass * FVREditorModeManager::TryGetConcreteModeClass(const FTopLevelAssetPath & ClassPath) const
```

AST · строки 307–319

```
309 Объявляет — TSoftClassPtr<UVREditorModeBase> SoftClass = TSoftClassPtr<UVREditorModeBase>(FSoftObjectPath(ClassPath));
310 Если (UClass* Class = SoftClass.LoadSynchronous())
312   Если (!Class->HasAnyClassFlags(CLASS_Abstract) && (Class->GetAuthoritativeClass() == Class))
314     Возвращает Class
318 Возвращает nullptr
```

<a id="sym-1145422"></a>

## FVREditorModeManager::GetModeClassPaths

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 321 · function

```
void FVREditorModeManager::GetModeClassPaths(TSet<FTopLevelAssetPath> & OutModeClasses) const
```

AST · строки 321–328

```
323 Объявляет — TArray<FTopLevelAssetPath> BaseModeClasses;
324 Вызывает BaseModeClasses.Add(UVREditorModeBase::StaticClass()->GetClassPathName())
326 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
327 Вызывает AssetRegistry.GetDerivedClassNames(BaseModeClasses, TSet<FTopLevelAssetPath>(), OutModeClasses)
```

<a id="sym-1145423"></a>

## FVREditorModeManager::UpdateCachedModeClassPaths

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 330 · function

```
void FVREditorModeManager::UpdateCachedModeClassPaths()
```

AST · строки 330–359

```
332 Объявляет — TSet<FTopLevelAssetPath> UpdatedModeClassPaths;
333 Вызывает GetModeClassPaths(UpdatedModeClassPaths)
336 Цикл — for (TSet<FTopLevelAssetPath>::TIterator It = UpdatedModeClassPaths.CreateIterator(); It; ++It)
338   Если (!TryGetConcreteModeClass(*It))
340     Вызывает It.RemoveCurrent()
345 Объявляет — TSet<FTopLevelAssetPath> Union = CachedModeClassPaths.Union(UpdatedModeClassPaths);
346 Перебор — for (const FTopLevelAssetPath& Path : Union)
348   Если (!CachedModeClassPaths.Contains(Path))
350     Вызывает OnModeClassAdded.Broadcast(Path)
352   Иначе
352     Если (!UpdatedModeClassPaths.Contains(Path))
354       Вызывает OnModeClassRemoved.Broadcast(Path)
358 Записывает в CachedModeClassPaths значение MoveTemp(UpdatedModeClassPaths)
```

<a id="sym-1145424"></a>

## FVREditorModeManager::HandleAssetFilesLoaded

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 361 · function

```
void FVREditorModeManager::HandleAssetFilesLoaded()
```

AST · строки 361–368

```
363 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
364 Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
365 Вызывает AssetRegistry.OnAssetsAdded().AddRaw(this, &FVREditorModeManager::HandleAssetAddedOrRemoved)
366 Вызывает AssetRegistry.OnAssetsRemoved().AddRaw(this, &FVREditorModeManager::HandleAssetAddedOrRemoved)
367 Вызывает UpdateCachedModeClassPaths()
```

<a id="sym-1145425"></a>

## FVREditorModeManager::HandleAssetAddedOrRemoved

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 370 · function

```
void FVREditorModeManager::HandleAssetAddedOrRemoved(TConstArrayView<FAssetData> NewAssetData)
```

Передаёт управление UpdateCachedModeClassPaths без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает UpdateCachedModeClassPaths()
```

<a id="sym-1145426"></a>

## FVREditorModeManager::HandleEditorPreExit

Source/Editor/VREditor/Private/VREditorModeManager.cpp, строка 375 · function

```
void FVREditorModeManager::HandleEditorPreExit()
```

AST · строки 375–383

```
377 Если (IsVREditorActive())
379   Объявляет — const bool bEnable_false = false;
380   Объявляет — const bool bForceWithoutHMD_false = false;
381   Вызывает EnableVREditor(bEnable_false, bForceWithoutHMD_false)
```

<a id="sym-1145427"></a>

## FVREditorModeManager::FVREditorModeManager

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 24 · prototype

```
FVREditorModeManager::FVREditorModeManager()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145405)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145428"></a>

## FVREditorModeManager::~FVREditorModeManager

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 27 · prototype

```
FVREditorModeManager::~FVREditorModeManager()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145406)

Комментарий исходника

```
Default destructor
```

<a id="sym-1145429"></a>

## FVREditorModeManager::Tick

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 30 · prototype

```
void FVREditorModeManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145407)

Комментарий исходника

```
FTickableEditorObject overrides
```

<a id="sym-1145430"></a>

## FVREditorModeManager::IsTickable

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 31 · prototype

```
bool FVREditorModeManager::IsTickable() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145408)

<a id="sym-1145431"></a>

## FVREditorModeManager::GetStatId

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 32 · function

```
TStatId FVREditorModeManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FVREditorModeManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FVREditorModeManager, STATGROUP_Tickables)
```

<a id="sym-1145432"></a>

## FVREditorModeManager::EnableVREditor

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 38 · prototype

```
void FVREditorModeManager::EnableVREditor(const bool bEnable,const bool bForceWithoutHMD)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145409)

Комментарий исходника

```
Start or stop the VR Editor
```

<a id="sym-1145433"></a>

## FVREditorModeManager::IsVREditorActive

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 41 · prototype

```
bool FVREditorModeManager::IsVREditorActive() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145410)

Комментарий исходника

```
If the VR Editor is currently running
```

<a id="sym-1145434"></a>

## FVREditorModeManager::IsVREditorAvailable

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 44 · prototype

```
bool FVREditorModeManager::IsVREditorAvailable() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145411)

Комментарий исходника

```
If the VR Editor is currently available
```

<a id="sym-1145435"></a>

## FVREditorModeManager::IsVREditorButtonActive

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 47 · prototype

```
bool FVREditorModeManager::IsVREditorButtonActive() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145412)

Комментарий исходника

```
If the VR Editor button active
```

<a id="sym-1145436"></a>

## FVREditorModeManager::GetCurrentVREditorMode

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 50 · prototype

```
UVREditorModeBase * FVREditorModeManager::GetCurrentVREditorMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145413)

Комментарий исходника

```
Gets the current VR Editor mode that was enabled
```

<a id="sym-1145437"></a>

## FVREditorModeManager::AddReferencedObjects

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 53 · prototype

```
void FVREditorModeManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145414)

Комментарий исходника

```
FGCObject
```

<a id="sym-1145438"></a>

## FVREditorModeManager::GetReferencerName

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 54 · function

```
FString FVREditorModeManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FVREditorModeManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("FVREditorModeManager")
```

<a id="sym-1145439"></a>

## FVREditorModeManager::OnVREditingModeEnter

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 61 · function

```
FOnVREditingModeEnter & FVREditorModeManager::OnVREditingModeEnter()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnVREditingModeEnterHandle
```

<a id="sym-1145440"></a>

## FVREditorModeManager::OnVREditingModeExit

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 64 · function

```
FOnVREditingModeExit & FVREditorModeManager::OnVREditingModeExit()
```

Границы Ctags · строки 64–64

```
64 Возвращает OnVREditingModeExitHandle
```

<a id="sym-1145441"></a>

## FVREditorModeManager::GetConcreteModeClasses

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 69 · prototype

```
void FVREditorModeManager::GetConcreteModeClasses(TArray<UClass * > & OutModeClasses) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145420)

Комментарий исходника

```
Loads each cached UVREditorModeBase-derived class path, checking and appending
only those which are suitable for use (not abstract, etc.) to the provided array.
```

<a id="sym-1145442"></a>

## FVREditorModeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 71 · prototype

```
FVREditorModeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FModeClassAdded,const FTopLevelAssetPath &)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FModeClassAdded,const FTopLevelAssetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1145443"></a>

## FVREditorModeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 74 · prototype

```
FVREditorModeManager::DECLARE_MULTICAST_DELEGATE_OneParam(FModeClassRemoved,const FTopLevelAssetPath &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FModeClassRemoved,const FTopLevelAssetPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1145444"></a>

## FVREditorModeManager::TryGetConcreteModeClass

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 78 · prototype

```
UClass * FVREditorModeManager::TryGetConcreteModeClass(const FTopLevelAssetPath & ClassPath) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145421)

<a id="sym-1145445"></a>

## FVREditorModeManager::GetModeClassPaths

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 81 · prototype

```
void FVREditorModeManager::GetModeClassPaths(TSet<FTopLevelAssetPath> & OutModeClassPaths) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145422)

Комментарий исходника

```
Queries the asset registry for asset paths of all classes derived from UVREditorModeBase.
```

<a id="sym-1145446"></a>

## FVREditorModeManager::UpdateCachedModeClassPaths

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 84 · prototype

```
void FVREditorModeManager::UpdateCachedModeClassPaths()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145423)

Комментарий исходника

```
Stores the results of GetModeClassPaths() into CachedModeClassPaths.
```

<a id="sym-1145447"></a>

## FVREditorModeManager::HandleAssetFilesLoaded

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 89 · prototype

```
void FVREditorModeManager::HandleAssetFilesLoaded()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145424)

<a id="sym-1145448"></a>

## FVREditorModeManager::HandleAssetAddedOrRemoved

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 90 · prototype

```
void FVREditorModeManager::HandleAssetAddedOrRemoved(TConstArrayView<FAssetData> NewAssetData)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145425)

<a id="sym-1145449"></a>

## FVREditorModeManager::HandleModeEntryComplete

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 98 · prototype

```
void FVREditorModeManager::HandleModeEntryComplete()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145415)

<a id="sym-1145450"></a>

## FVREditorModeManager::StartVREditorMode

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 101 · prototype

```
void FVREditorModeManager::StartVREditorMode(const bool bForceWithoutHMD)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145416)

Комментарий исходника

```
Saves the WorldToMeters and enters the mode belonging to GWorld
```

<a id="sym-1145451"></a>

## FVREditorModeManager::CloseVREditor

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 104 · prototype

```
void FVREditorModeManager::CloseVREditor(const bool bShouldDisableStereo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145417)

Комментарий исходника

```
Closes the current VR Editor if any and sets the WorldToMeters to back to the one from before entering the VR mode
```

<a id="sym-1145452"></a>

## FVREditorModeManager::SetDirectWorldToMeters

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 107 · prototype

```
void FVREditorModeManager::SetDirectWorldToMeters(const float NewWorldToMeters)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145418)

Комментарий исходника

```
Directly set the GWorld WorldToMeters
```

<a id="sym-1145453"></a>

## FVREditorModeManager::OnMapChanged

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 110 · prototype

```
void FVREditorModeManager::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145419)

Комментарий исходника

```
On level changed
```

<a id="sym-1145454"></a>

## FVREditorModeManager::HandleEditorPreExit

Source/Editor/VREditor/Private/VREditorModeManager.h, строка 113 · prototype

```
void FVREditorModeManager::HandleEditorPreExit()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145426)

Комментарий исходника

```
Ensure we shut down cleanly early in editor shutdown.
```

<a id="sym-1145455"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogVREditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1145456"></a>

## FVREditorModule::FVREditorModule

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 35 · function

```
FVREditorModule::FVREditorModule()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1145457"></a>

## FVREditorModule::StartupModule

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 40 · prototype

```
void FVREditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145478)

Комментарий исходника

```
FModuleInterface overrides
```

<a id="sym-1145458"></a>

## FVREditorModule::ShutdownModule

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 41 · prototype

```
void FVREditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145480)

<a id="sym-1145459"></a>

## FVREditorModule::PostLoadCallback

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 42 · prototype

```
void FVREditorModule::PostLoadCallback()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145481)

<a id="sym-1145460"></a>

## FVREditorModule::SupportsDynamicReloading

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 43 · function

```
bool FVREditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1145461"></a>

## FVREditorModule::IsVREditorEnabled

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 49 · prototype

```
bool FVREditorModule::IsVREditorEnabled() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145482)

Комментарий исходника

```
IVREditorModule overrides
```

<a id="sym-1145462"></a>

## FVREditorModule::IsVREditorAvailable

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 50 · prototype

```
bool FVREditorModule::IsVREditorAvailable() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145483)

<a id="sym-1145463"></a>

## FVREditorModule::IsVREditorButtonActive

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 51 · prototype

```
bool FVREditorModule::IsVREditorButtonActive() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145484)

<a id="sym-1145464"></a>

## FVREditorModule::EnableVREditor

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 52 · prototype

```
void FVREditorModule::EnableVREditor(const bool bEnable,const bool bForceWithoutHMD)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145485)

<a id="sym-1145465"></a>

## FVREditorModule::IsVREditorModeActive

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 53 · prototype

```
bool FVREditorModule::IsVREditorModeActive()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145486)

<a id="sym-1145466"></a>

## FVREditorModule::GetVRModeBase

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 54 · prototype

```
UVREditorModeBase * FVREditorModule::GetVRModeBase()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145487)

<a id="sym-1145467"></a>

## FVREditorModule::GetVRMode

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 56 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorMode * FVREditorModule::GetVRMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145488)

<a id="sym-1145468"></a>

## FVREditorModule::UpdateExternalUMGUI

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 57 · prototype

```
void FVREditorModule::UpdateExternalUMGUI(const FVREditorFloatingUICreationContext & CreationContext)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145490)

<a id="sym-1145469"></a>

## FVREditorModule::UpdateActorPreview

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 59 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FVREditorModule::UpdateActorPreview(TSharedRef<SWidget> InWidget,int32 Index,AActor * Actor,bool bIsPanelDetached=false)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145489)

<a id="sym-1145470"></a>

## FVREditorModule::UpdateExternalSlateUI

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 60 · prototype

```
void FVREditorModule::UpdateExternalSlateUI(TSharedRef<SWidget> InSlateWidget,FName Name,FVector2D InSize)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145491)

<a id="sym-1145471"></a>

## FVREditorModule::GetRadialMenuExtender

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 61 · function

```
TSharedPtr<FExtender> FVREditorModule::GetRadialMenuExtender()
```

AST · строки 61–64

```
63 Возвращает RadialMenuExtender
```

<a id="sym-1145472"></a>

## FVREditorModule::ToggleForceVRMode

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 67 · prototype

```
void FVREditorModule::ToggleForceVRMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145492)

<a id="sym-1145473"></a>

## FVREditorModule::OnVREditingModeEnter

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 70 · function

```
FOnVREditingModeEnter & FVREditorModule::OnVREditingModeEnter()
```

Возвращает результат ModeManager->OnVREditingModeEnter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–70

```
70 Возвращает ModeManager->OnVREditingModeEnter()
```

<a id="sym-1145474"></a>

## FVREditorModule::OnVREditingModeExit

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 73 · function

```
FOnVREditingModeExit & FVREditorModule::OnVREditingModeExit()
```

Возвращает результат ModeManager->OnVREditingModeExit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает ModeManager->OnVREditingModeExit()
```

<a id="sym-1145475"></a>

## FVREditorModule::ExtendToolbarMenu

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 76 · prototype

```
void FVREditorModule::ExtendToolbarMenu()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145493)

<a id="sym-1145476"></a>

## FVREditorModule::HandleModeClassAdded

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 77 · prototype

```
void FVREditorModule::HandleModeClassAdded(const FTopLevelAssetPath & ClassPath)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145504)

<a id="sym-1145477"></a>

## FVREditorModule::AssignModeClassAndSave

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 78 · prototype

```
void FVREditorModule::AssignModeClassAndSave(const FTopLevelAssetPath & ClassPath)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145505)

<a id="sym-1145478"></a>

## FVREditorModule::StartupModule

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 96 · function

```
void FVREditorModule::StartupModule()
```

AST · строки 96–125

```
98 Вызывает LLM_SCOPE_BYNAME(TEXT("VREditor"))
100 Записывает в RadialMenuExtender значение MakeShareable(new FExtender())
102 Записывает в ModeManager значение MakeUnique<FVREditorModeManager>()
103 Вызывает ModeManager->OnModeClassAdded.AddRaw(this, &FVREditorModule::HandleModeClassAdded)
106 Записывает в DeferredInitDelegate значение FCoreDelegates::OnBeginFrame.AddLambda( [this]() { ExtendToolbarMenu(); // Cache pointer to VR Mode settings section, registered elsewhere. ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings"); if (TSharedPtr<ISettingsContainer> EditorContainer = SettingsModule.GetContainer("Editor")) { if (TSharedPtr<ISettingsCategory> GeneralCategory = EditorContainer->GetCategory("General")) { WeakSettingsSection = GeneralCategory->GetSection("VR Mode"); } } // Must happen last; this implicitly deallocates this lambda's captures. FCoreDelegates::OnBeginFrame.Remove(DeferredInitDelegate); } )
```

<a id="sym-1145479"></a>

## FVREditorModule::StartupModule::__anonefc8baa90102

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 108 · function

```
FVREditorModule::StartupModule::__anonefc8baa90102()
```

Лямбда AST · строки 108–123

```
107 Захват лямбды — [this]
109 Вызывает ExtendToolbarMenu()
112 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
113 Если (TSharedPtr<ISettingsContainer> EditorContainer = SettingsModule.GetContainer("Editor"))
115   Если (TSharedPtr<ISettingsCategory> GeneralCategory = EditorContainer->GetCategory("General"))
117     Записывает в WeakSettingsSection значение GeneralCategory->GetSection("VR Mode")
122 Вызывает FCoreDelegates::OnBeginFrame.Remove(DeferredInitDelegate)
```

<a id="sym-1145480"></a>

## FVREditorModule::ShutdownModule

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 127 · function

```
void FVREditorModule::ShutdownModule()
```

AST с фрагментами · строки 127–139

```
129 Вызывает UToolMenus::UnregisterOwner(this)
131 Если (GIsEditor)
133   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVREditorStyle::Shutdown();
135   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
138 Вызывает ModeManager.Reset()
```

<a id="sym-1145481"></a>

## FVREditorModule::PostLoadCallback

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 141 · function

```
void FVREditorModule::PostLoadCallback()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1145482"></a>

## FVREditorModule::IsVREditorEnabled

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 145 · function

```
bool FVREditorModule::IsVREditorEnabled() const
```

Возвращает результат ModeManager->IsVREditorActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает ModeManager->IsVREditorActive()
```

<a id="sym-1145483"></a>

## FVREditorModule::IsVREditorAvailable

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 150 · function

```
bool FVREditorModule::IsVREditorAvailable() const
```

Возвращает результат ModeManager->IsVREditorAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает ModeManager->IsVREditorAvailable()
```

<a id="sym-1145484"></a>

## FVREditorModule::IsVREditorButtonActive

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 155 · function

```
bool FVREditorModule::IsVREditorButtonActive() const
```

Возвращает результат ModeManager->IsVREditorButtonActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает ModeManager->IsVREditorButtonActive()
```

<a id="sym-1145485"></a>

## FVREditorModule::EnableVREditor

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 160 · function

```
void FVREditorModule::EnableVREditor(const bool bEnable,const bool bForceWithoutHMD)
```

Передаёт управление ModeManager->EnableVREditor с аргументами  bEnable, bForceWithoutHMD . Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает ModeManager->EnableVREditor( bEnable, bForceWithoutHMD )
```

<a id="sym-1145486"></a>

## FVREditorModule::IsVREditorModeActive

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 165 · function

```
bool FVREditorModule::IsVREditorModeActive()
```

AST · строки 165–169

```
168 Возвращает GetVRMode() && ModeManager->IsVREditorActive()
```

<a id="sym-1145487"></a>

## FVREditorModule::GetVRModeBase

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 171 · function

```
UVREditorModeBase * FVREditorModule::GetVRModeBase()
```

Возвращает результат ModeManager->GetCurrentVREditorMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает ModeManager->GetCurrentVREditorMode()
```

<a id="sym-1145488"></a>

## FVREditorModule::GetVRMode

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 178 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorMode * FVREditorModule::GetVRMode()
```

AST · строки 178–182

```
180 Объявляет — UVREditorModeBase* ModeBase = GetVRModeBase();
181 Возвращает Cast<UVREditorMode>(ModeBase)
```

<a id="sym-1145489"></a>

## FVREditorModule::UpdateActorPreview

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 184 · function

```
void FVREditorModule::UpdateActorPreview(TSharedRef<SWidget> InWidget,int32 Index,AActor * Actor,bool bIsPanelDetached)
```

AST · строки 184–187

```
186 Вызывает GetVRMode()->RefreshActorPreviewWidget(InWidget, Index, Actor, bIsPanelDetached)
```

<a id="sym-1145490"></a>

## FVREditorModule::UpdateExternalUMGUI

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 189 · function

```
void FVREditorModule::UpdateExternalUMGUI(const FVREditorFloatingUICreationContext & CreationContext)
```

AST · строки 189–192

```
191 Вызывает GetVRMode()->UpdateExternalUMGUI(CreationContext)
```

<a id="sym-1145491"></a>

## FVREditorModule::UpdateExternalSlateUI

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 194 · function

```
void FVREditorModule::UpdateExternalSlateUI(TSharedRef<SWidget> InSlateWidget,FName Name,FVector2D InSize)
```

AST · строки 194–197

```
196 Вызывает GetVRMode()->UpdateExternalSlateUI(InSlateWidget, Name, InSize)
```

<a id="sym-1145492"></a>

## FVREditorModule::ToggleForceVRMode

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 200 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FVREditorModule::ToggleForceVRMode()
```

AST · строки 200–205

```
202 Объявляет — const bool bForceWithoutHMD = true;
203 Объявляет — FVREditorModule& Self = FModuleManager::GetModuleChecked< FVREditorModule >( TEXT( "VREditor" ) );
204 Вызывает Self.EnableVREditor( !Self.IsVREditorEnabled(), bForceWithoutHMD )
```

<a id="sym-1145493"></a>

## FVREditorModule::ExtendToolbarMenu

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 207 · function

```
void FVREditorModule::ExtendToolbarMenu()
```

AST · строки 207–346

```
209 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
211 Объявляет — UToolMenu* EditorToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AssetsToolBar");
212 Если (!ensure(EditorToolbarMenu))
214   Завершает вызов без значения
217 Объявляет — FToolMenuSection* EditorToolbarSection = EditorToolbarMenu->FindSection("Content");
218 Если (!EditorToolbarSection)
220   Завершает вызов без значения
224 Вызывает EditorToolbarSection->AddEntry(FToolMenuEntry::InitToolBarButton( FLevelEditorCommands::Get().ToggleVR, LOCTEXT("ToggleVR", "VR Mode") ))
230 Объявляет — static const FName OptionsToolMenuName = "VrEditor.ToggleVrOptions";
232 Вызывает EditorToolbarSection->AddEntry(FToolMenuEntry::InitComboButton( "ToggleVrOptionsMenu", FUIAction(), FOnGetContent::CreateLambda([]() { return UToolMenus::Get()->GenerateWidget(OptionsToolMenuName, FToolMenuContext()); }), TAttribute<FText>(), LOCTEXT("ToggleVrOptions_ComboSplit_Tooltip", "Configure VR Editor Mode"), TAttribute<FSlateIcon>(), true ))
243 Объявляет — UToolMenu* OptionsMenu = UToolMenus::Get()->RegisterMenu(OptionsToolMenuName);
246 Объявляет — FToolMenuSection& StatusSection = OptionsMenu->AddSection("Status");
247 Вызывает StatusSection.AddDynamicEntry("StatusEntry", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InSection) { const bool bHasHMDDevice = GEngine->XRSystem && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->IsHMDConnected(); const FText HmdAvailableText = LOCTEXT("ToggleVrOptions_Status_HmdAvailable", "Headset available ({XrVersionString})"); const FText HmdNotAvailableText = LOCTEXT("ToggleVrOptions_Status_HmdNotAvailable", "No headset available"); const FText StatusText = bHasHMDDevice ? FText::FormatNamed(HmdAvailableText, TEXT("XrVersionString"), FText::FromString(GEngine->XRSystem->GetVersionString())) : HmdNotAvailableText; InSection.AddEntry(FToolMenuEntry::InitWidget( "HeadsetStatus", SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(StatusText) ], FText::GetEmpty() )); }))
275 Вызывает OptionsMenu->AddDynamicSection("DynamicModesSection", FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Modes", LOCTEXT("ToggleVrOptions_ModesSection_Label", "Modes")); TSoftClassPtr<UVREditorModeBase> CurrentModeClassSoft = GetDefault<UVRModeSettings>()->ModeClass; UClass* CurrentModeClass = CurrentModeClassSoft.LoadSynchronous(); TArray<UClass*> ModeClasses; ModeManager->GetConcreteModeClasses(ModeClasses); Algo::Sort(ModeClasses, [](const UClass* Lhs, const UClass* Rhs) { return Lhs->GetDisplayNameText().CompareTo(Rhs->GetDisplayNameText()) < 0; }); if (!ModeClasses.Contains(CurrentModeClass)) { FToolUIAction UnavailableModeAction; UnavailableModeAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; }); UnavailableModeAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext&) { return ECheckBoxState::Checked; }); Section.AddMenuEntry("UnavailableMode", CurrentModeClassSoft.IsNull() ? LOCTEXT("NullModeClass", "(Unset)") : FText::AsCultureInvariant(CurrentModeClassSoft.ToString()), TAttribute<FText>(), TAttribute<FSlateIcon>(), UnavailableModeAction, EUserInterfaceActionType::RadioButton); } for (UClass* Mode : ModeClasses) { FToolUIAction SelectModeAction; SelectModeAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [this, Mode] (const FToolMenuContext&) { AssignModeClassAndSave(Mode->GetClassPathName()); }); SelectModeAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [](const FToolMenuContext&) { return true; }); SelectModeAction.GetActionCheckState = FToolMenuGetActionCheckState::CreateLambda( [Mode](const FToolMenuContext&) { return Mode == GetDefault<UVRModeSettings>()->ModeClass.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); Section.AddMenuEntry(Mode->GetFName(), Mode->GetDisplayNameText(), FText::AsCultureInvariant(Mode->GetClassPathName().ToString()), TAttribute<FSlateIcon>(), SelectModeAction, EUserInterfaceActionType::RadioButton); } }))
335 Объявляет — FToolMenuSection& SettingsMenuSection = OptionsMenu->AddSection("Settings");
337 Вызывает SettingsMenuSection.AddSeparator("SettingsStartSeparator")
339 Вызывает SettingsMenuSection.AddMenuEntry( "EditorSettings", LOCTEXT("ToggleVrOptions_EditorSettings_Label", "Settings..."), LOCTEXT("ToggleVrOptions_EditorSettings_Tooltip", "Jump to the VR Editor Mode section in the Editor Preferences"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings"), FUIAction(FExecuteAction::CreateLambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "VR Mode"); })) )
```

<a id="sym-1145494"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90202

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 235 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90202()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Возвращает UToolMenus::Get()->GenerateWidget(OptionsToolMenuName, FToolMenuContext())
```

<a id="sym-1145495"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90302

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 249 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90302(FToolMenuSection& InSection)
```

Лямбда AST · строки 249–272

```
248 Захват лямбды — []
250 Объявляет — const bool bHasHMDDevice = GEngine->XRSystem && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->IsHMDConnected();
254 Объявляет — const FText HmdAvailableText = LOCTEXT("ToggleVrOptions_Status_HmdAvailable", "Headset available ({XrVersionString})");
255 Объявляет — const FText HmdNotAvailableText = LOCTEXT("ToggleVrOptions_Status_HmdNotAvailable", "No headset available");
257 Объявляет — const FText StatusText = bHasHMDDevice ? FText::FormatNamed(HmdAvailableText, TEXT("XrVersionString"), FText::FromString(GEngine->XRSystem->GetVersionString())) : HmdNotAvailableText;
261 Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget( "HeadsetStatus", SNew(SBox) .Padding(FMargin(16.0f, 3.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(StatusText) ], FText::GetEmpty() ))
```

<a id="sym-1145496"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 277 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402(UToolMenu* InMenu)
```

Лямбда AST · строки 277–333

```
276 Захват лямбды — [this]
278 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Modes", LOCTEXT("ToggleVrOptions_ModesSection_Label", "Modes"));
280 Объявляет — TSoftClassPtr<UVREditorModeBase> CurrentModeClassSoft = GetDefault<UVRModeSettings>()->ModeClass;
281 Объявляет — UClass* CurrentModeClass = CurrentModeClassSoft.LoadSynchronous();
283 Объявляет — TArray<UClass*> ModeClasses;
284 Вызывает ModeManager->GetConcreteModeClasses(ModeClasses)
286 Вызывает Algo::Sort(ModeClasses, [](const UClass* Lhs, const UClass* Rhs) { return Lhs->GetDisplayNameText().CompareTo(Rhs->GetDisplayNameText()) < 0; })
292 Если (!ModeClasses.Contains(CurrentModeClass))
294   Объявляет — FToolUIAction UnavailableModeAction;
295   Записывает в UnavailableModeAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([](const FToolMenuContext&) { return false; })
296   Записывает в UnavailableModeAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext&) { return ECheckBoxState::Checked; })
298   Вызывает Section.AddMenuEntry("UnavailableMode", CurrentModeClassSoft.IsNull() ? LOCTEXT("NullModeClass", "(Unset)") : FText::AsCultureInvariant(CurrentModeClassSoft.ToString()), TAttribute<FText>(), TAttribute<FSlateIcon>(), UnavailableModeAction, EUserInterfaceActionType::RadioButton)
306 Перебор — for (UClass* Mode : ModeClasses)
308   Объявляет — FToolUIAction SelectModeAction;
309   Записывает в SelectModeAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [this, Mode] (const FToolMenuContext&) { AssignModeClassAndSave(Mode->GetClassPathName()); })
315   Записывает в SelectModeAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda( [](const FToolMenuContext&) { return true; })
320   Записывает в SelectModeAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda( [Mode](const FToolMenuContext&) { return Mode == GetDefault<UVRModeSettings>()->ModeClass.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
326   Вызывает Section.AddMenuEntry(Mode->GetFName(), Mode->GetDisplayNameText(), FText::AsCultureInvariant(Mode->GetClassPathName().ToString()), TAttribute<FSlateIcon>(), SelectModeAction, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1145497"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90502

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 288 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90502(const UClass* Lhs, const UClass* Rhs)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — []
289 Возвращает Lhs->GetDisplayNameText().CompareTo(Rhs->GetDisplayNameText()) < 0
```

<a id="sym-1145498"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90602

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 295 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90602(const FToolMenuContext&)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает false
```

<a id="sym-1145499"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90702

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 296 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90702(const FToolMenuContext&)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — []
296 Возвращает ECheckBoxState::Checked
```

<a id="sym-1145500"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90802

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 312 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90802(const FToolMenuContext&)
```

Лямбда AST · строки 312–314

```
310 Захват лямбды — [this, Mode]
313 Вызывает AssignModeClassAndSave(Mode->GetClassPathName())
```

<a id="sym-1145501"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90902

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 317 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90902(const FToolMenuContext&)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — []
318 Возвращает true
```

<a id="sym-1145502"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90a02

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 322 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90402::__anonefc8baa90a02(const FToolMenuContext&)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [Mode]
323 Возвращает Mode == GetDefault<UVRModeSettings>()->ModeClass.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1145503"></a>

## FVREditorModule::ExtendToolbarMenu::__anonefc8baa90b02

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 344 · function

```
FVREditorModule::ExtendToolbarMenu::__anonefc8baa90b02()
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — []
344 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "VR Mode")
```

<a id="sym-1145504"></a>

## FVREditorModule::HandleModeClassAdded

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 348 · function

```
void FVREditorModule::HandleModeClassAdded(const FTopLevelAssetPath & ClassPath)
```

AST · строки 348–355

```
351 Если (GetDefault<UVRModeSettings>()->ModeClass.IsNull())
353   Вызывает AssignModeClassAndSave(ClassPath)
```

<a id="sym-1145505"></a>

## FVREditorModule::AssignModeClassAndSave

Source/Editor/VREditor/Private/VREditorModule.cpp, строка 357 · function

```
void FVREditorModule::AssignModeClassAndSave(const FTopLevelAssetPath & ClassPath)
```

AST · строки 357–373

```
359 Объявляет — UVRModeSettings* Settings = GetMutableDefault<UVRModeSettings>();
360 Записывает в Settings->ModeClass значение FSoftObjectPath(ClassPath)
362 Если (FProperty* ModeClassProperty = FindFProperty<FProperty>(Settings->GetClass(), GET_MEMBER_NAME_CHECKED(UVRModeSettings, ModeClass)))
365   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(ModeClassProperty, EPropertyChangeType::ValueSet);
366   Вызывает Settings->PostEditChangeProperty(PropertyUpdateStruct)
369 Если (TSharedPtr<ISettingsSection> SettingsSection = WeakSettingsSection.Pin())
371   Вызывает SettingsSection->Save()
```

<a id="sym-1145506"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/VREditor/Private/VREditorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVREditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1145507"></a>

## UVREditorPlacement::UVREditorPlacement

Source/Editor/VREditor/Private/VREditorPlacement.cpp, строка 51 · function

```
UVREditorPlacement::UVREditorPlacement()
```

AST · строки 51–56

```
51 Инициализирует — : Super(), VRMode( nullptr ), ViewportWorldInteraction(nullptr)
55 Пустое тело функции.
```

<a id="sym-1145508"></a>

## UVREditorPlacement::Init

Source/Editor/VREditor/Private/VREditorPlacement.cpp, строка 58 · function

```
void UVREditorPlacement::Init(UVREditorMode * InVRMode)
```

AST · строки 58–65

```
60 Записывает в VRMode значение InVRMode
61 Записывает в ViewportWorldInteraction значение &InVRMode->GetWorldInteraction()
63 Вызывает ViewportWorldInteraction->OnStopDragging().AddUObject( this, &UVREditorPlacement::StopDragging )
64 Вызывает ViewportWorldInteraction->OnWorldScaleChanged().AddUObject( this, &UVREditorPlacement::UpdateNearClipPlaneOnScaleChange )
```

<a id="sym-1145509"></a>

## UVREditorPlacement::Shutdown

Source/Editor/VREditor/Private/VREditorPlacement.cpp, строка 67 · function

```
void UVREditorPlacement::Shutdown()
```

AST · строки 67–76

```
69 Вызывает FEditorDelegates::OnAssetDragStarted.RemoveAll( this )
70 Вызывает ViewportWorldInteraction->OnStopDragging().RemoveAll( this )
71 Вызывает ViewportWorldInteraction->OnWorldScaleChanged().RemoveAll( this )
73 Записывает в PlacingMaterialOrTextureAsset значение nullptr
74 Записывает в FloatingUIAssetDraggedFrom значение nullptr
75 Записывает в VRMode значение nullptr
```

<a id="sym-1145510"></a>

## UVREditorPlacement::StopDragging

Source/Editor/VREditor/Private/VREditorPlacement.cpp, строка 78 · function

```
void UVREditorPlacement::StopDragging(UViewportInteractor * Interactor)
```

AST · строки 78–103

```
80 Если (FloatingUIAssetDraggedFrom != nullptr)
83   Объявляет — const bool bShouldShow = true;
84   Объявляет — const bool bSpawnInFront = false;
85   Объявляет — const bool bDragFromOpen = false;
86   Объявляет — const bool bPlaySound = false;
87   Вызывает VRMode->GetUISystem().ShowEditorUIPanel(FloatingUIAssetDraggedFrom, Cast<UVREditorInteractor>(Interactor->GetOtherInteractor()), bShouldShow, bSpawnInFront, bDragFromOpen, bPlaySound)
88   Записывает в FloatingUIAssetDraggedFrom значение nullptr
91 Объявляет — const EViewportInteractionDraggingMode InteractorDraggingMode = Interactor->GetDraggingMode();
93 Если (Interactor->GetDraggingMode() == EViewportInteractionDraggingMode::TransformablesFreely)
95   Вызывает VRMode->OnPlacePreviewActor().Broadcast(false)
96   Вызывает GEditor->NoteSelectionChange()
97   Объявляет — UVREditorInteractor* MotionController = Cast<UVREditorInteractor>(Interactor);
98   Если (VRMode->GetUISystem().GetUIInteractor() == MotionController)
100     Вызывает MotionController->TryOverrideControllerType(EControllerType::Unknown)
```

<a id="sym-1145511"></a>

## UVREditorPlacement::UpdateNearClipPlaneOnScaleChange

Source/Editor/VREditor/Private/VREditorPlacement.cpp, строка 105 · function

```
void UVREditorPlacement::UpdateNearClipPlaneOnScaleChange(const float NewWorldToMetersScale)
```

AST · строки 105–111

```
108 Объявляет — const float DefaultWorldToMetersScale = VRMode->GetSavedEditorState().WorldToMetersScale;
110 Вызывает SetNearClipPlaneGlobals(FMath::Min((VRMode->GetDefaultVRNearClipPlane()) * (NewWorldToMetersScale / DefaultWorldToMetersScale), VRMode->GetSavedEditorState().NearClipPlane))
```

<a id="sym-1145512"></a>

## UVREditorPlacement::UVREditorPlacement

Source/Editor/VREditor/Private/VREditorPlacement.h, строка 32 · prototype

```
UVREditorPlacement::UVREditorPlacement()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145507)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145513"></a>

## UVREditorPlacement::Init

Source/Editor/VREditor/Private/VREditorPlacement.h, строка 35 · prototype

```
void UVREditorPlacement::Init(UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145508)

Комментарий исходника

```
Registers to events and sets initial values
```

<a id="sym-1145514"></a>

## UVREditorPlacement::Shutdown

Source/Editor/VREditor/Private/VREditorPlacement.h, строка 38 · prototype

```
void UVREditorPlacement::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145509)

Комментарий исходника

```
Removes registered event
```

<a id="sym-1145515"></a>

## UVREditorPlacement::StopDragging

Source/Editor/VREditor/Private/VREditorPlacement.h, строка 43 · prototype

```
void UVREditorPlacement::StopDragging(UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145510)

Комментарий исходника

```
When an interactor stops dragging
```

<a id="sym-1145516"></a>

## UVREditorPlacement::UpdateNearClipPlaneOnScaleChange

Source/Editor/VREditor/Private/VREditorPlacement.h, строка 46 · prototype

```
void UVREditorPlacement::UpdateNearClipPlaneOnScaleChange(const float NewWorldToMetersScale)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145511)

Комментарий исходника

```
When the world scale changes, update the near clip plane
```

<a id="sym-1145517"></a>

## FVREditorStyle::Shutdown

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 33 · function

```
void FVREditorStyle::Shutdown()
```

AST · строки 33–41

```
35 Если (VREditorStyleInstance.IsValid())
37   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*VREditorStyleInstance)
38   Вызывает ensure(VREditorStyleInstance.IsUnique())
39   Вызывает VREditorStyleInstance.Reset()
```

<a id="sym-1145518"></a>

## FVREditorStyle::GetStyleSetName

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 43 · function

```
FName FVREditorStyle::GetStyleSetName()
```

AST · строки 43–47

```
45 Объявляет — static FName StyleSetName(TEXT("VREditorStyle"));
46 Возвращает StyleSetName
```

<a id="sym-1145519"></a>

## FVREditorStyle::GetSecondaryStyleSetName

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 49 · function

```
FName FVREditorStyle::GetSecondaryStyleSetName()
```

AST · строки 49–53

```
51 Объявляет — static FName StyleSetName(TEXT("VRRadialStyle"));
52 Возвращает StyleSetName
```

<a id="sym-1145520"></a>

## FVREditorStyle::GetNumpadStyleSetName

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 55 · function

```
FName FVREditorStyle::GetNumpadStyleSetName()
```

AST · строки 55–59

```
57 Объявляет — static FName StyleSetName(TEXT("VRNumpadRadialStyle"));
58 Возвращает StyleSetName
```

<a id="sym-1145521"></a>

## FVREditorStyle::Create

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 68 · function

```
TSharedRef<FSlateStyleSet> FVREditorStyle::Create()
```

AST · строки 68–239

```
70 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet(FVREditorStyle::GetStyleSetName()));
72 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
73 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
76 Объявляет — const FButtonStyle NormalButton = FAppStyle::GetWidgetStyle<FButtonStyle>("Menu.Button");
77 Вызывает Style->Set("VREditorStyle.Button", FButtonStyle(NormalButton) .SetNormal(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.1f, 0.1f, 0.1f))))
79 Вызывает Style->Set("VREditorStyle.CollapsedButton", FButtonStyle(NormalButton) .SetNormal(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.1f, 0.1f, 0.1f))))
82 Объявляет — const FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
83 Вызывает Style->Set("VREditorStyle.Label", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 7)))
87 Объявляет — FFontOutlineSettings HeadingOutline;
88 Записывает в HeadingOutline.OutlineColor значение FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)
89 Записывает в HeadingOutline.OutlineSize значение 1
90 Объявляет — FSlateFontInfo HeadlineFont = DEFAULT_FONT("Regular", 10);
91 Записывает в HeadlineFont.OutlineSettings значение HeadingOutline
93 Вызывает Style->Set("VREditorStyle.Heading", FTextBlockStyle(NormalText) .SetFont(HeadlineFont) .SetColorAndOpacity(FLinearColor::White))
98 Объявляет — FFontOutlineSettings HelperOutline;
99 Записывает в HelperOutline.OutlineColor значение FLinearColor( 0.2f, 0.2f, 0.2f, 0.5f )
100 Записывает в HelperOutline.OutlineSize значение 3
101 Объявляет — FSlateFontInfo HelperFont = DEFAULT_FONT( "Regular", 24 );
102 Записывает в HelperFont.OutlineSettings значение HelperOutline
104 Вызывает Style->Set( "VREditorStyle.HelperText", FTextBlockStyle( NormalText ) .SetFont( HelperFont ) .SetColorAndOpacity( FLinearColor::White ) )
108 Объявляет — FCheckBoxStyle VRMenuCheckBoxStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::Transparent)) .SetUncheckedHoveredImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::Transparent)) .SetUncheckedPressedImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::Transparent)) .SetCheckedImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::White)) .SetCheckedHoveredImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::White)) .SetCheckedPressedImage(IMAGE_BRUSH("Icons/VREditor/T_Radial_Checkbox", Icon64x64, FLinearColor::White));
117 Вызывает Style->Set("VREditorStyle.Check", VRMenuCheckBoxStyle)
118 Вызывает Style->Set("VRRadialStyle.Check", VRMenuCheckBoxStyle)
120 Вызывает Style->Set("VREditorStyle.CheckBox", VRMenuCheckBoxStyle)
121 Вызывает Style->Set("VRRadialStyle.CheckBox", VRMenuCheckBoxStyle)
123 Объявляет — const FCheckBoxStyle RadioButtonStyle = FAppStyle::GetWidgetStyle<FCheckBoxStyle>("Menu.RadioButton");
124 Вызывает Style->Set("VREditorStyle.RadioButton", FCheckBoxStyle(RadioButtonStyle))
125 Вызывает Style->Set("VRRadialStyle.RadioButton", FCheckBoxStyle(RadioButtonStyle))
127 Объявляет — const FCheckBoxStyle ToggleButton = FAppStyle::GetWidgetStyle<FCheckBoxStyle>("Menu.ToggleButton");
128 Вызывает Style->Set("VREditorStyle.ToggleButton", FCheckBoxStyle(ToggleButton))
129 Вызывает Style->Set("VRRadialStyle.ToggleButton", FCheckBoxStyle(ToggleButton))
131 Объявляет — const FTextBlockStyle KeybindingStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("Menu.Keybinding");
132 Вызывает Style->Set("VREditorStyle.Keybinding", FTextBlockStyle(KeybindingStyle))
133 Вызывает Style->Set("VRRadialStyle.Keybinding", FTextBlockStyle(KeybindingStyle))
135 Вызывает Style->Set("VREditorStyle.AlignActors", new IMAGE_BRUSH("Icons/UMG/Alignment/Horizontal_Left", Icon16x16))
137 Вызывает Style->Set("VRRadialStyle.Button", FButtonStyle(NormalButton) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()))
140 Вызывает Style->Set("VRRadialStyle.CollapsedButton", FButtonStyle(NormalButton) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()))
144 Объявляет — FFontOutlineSettings RadialOutline;
145 Записывает в RadialOutline.OutlineColor значение FLinearColor(0.1f, 0.1f, 0.1f, 1.0f)
146 Записывает в RadialOutline.OutlineSize значение 1
148 Объявляет — FSlateFontInfo RadialFont = DEFAULT_FONT("Regular", 8);
149 Записывает в RadialFont.OutlineSettings значение RadialOutline
150 Вызывает Style->Set("VRRadialStyle.Label", FTextBlockStyle(NormalText) .SetFont(RadialFont) .SetColorAndOpacity(FLinearColor::White))
154 Вызывает Style->Set("VRRadialStyle.InactiveFont", FSlateFontInfo(RadialFont))
156 Объявляет — FSlateFontInfo ActiveRadialFont = DEFAULT_FONT("Regular", 10);
157 Объявляет — FFontOutlineSettings ActiveRadialOutline;
158 Записывает в ActiveRadialOutline.OutlineColor значение FLinearColor::Black
159 Записывает в ActiveRadialOutline.OutlineSize значение 1
160 Записывает в ActiveRadialFont.OutlineSettings значение ActiveRadialOutline
161 Вызывает Style->Set("VRRadialStyle.ActiveFont", FSlateFontInfo(ActiveRadialFont))
163 Объявляет — FSlateFontInfo NumpadRadialFont = DEFAULT_FONT("Regular", 24);
164 Записывает в NumpadRadialFont.OutlineSettings значение RadialOutline
165 Вызывает Style->Set("VRNumpadRadialStyle.Label", FTextBlockStyle(NormalText) .SetFont(NumpadRadialFont) .SetColorAndOpacity(FLinearColor::White))
168 Вызывает Style->Set("VRNumpadRadialStyle.Button", FButtonStyle(NormalButton) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()))
172 Вызывает Style->Set("VREditorStyle.EditMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Edit", Icon512x512))
173 Вызывает Style->Set("VREditorStyle.SnapMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Snapping", Icon512x512))
174 Вызывает Style->Set("VREditorStyle.GizmoMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Gizmo", Icon512x512))
175 Вызывает Style->Set("VREditorStyle.ModesMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Modes", Icon512x512))
176 Вызывает Style->Set("VREditorStyle.ToolsMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Tools", Icon512x512))
177 Вызывает Style->Set("VREditorStyle.WindowsMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Windows", Icon512x512))
178 Вызывает Style->Set("VREditorStyle.ActionsMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Actions", Icon512x512))
180 Вызывает Style->Set("VREditorStyle.ActorsMode", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Actors", Icon512x512))
181 Вызывает Style->Set("VREditorStyle.FoliageMode", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Foliage", Icon512x512))
182 Вызывает Style->Set("VREditorStyle.LandscapeMode", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Landscape", Icon512x512))
183 Вызывает Style->Set("VREditorStyle.MeshPaintMode", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Mesh_Paint", Icon512x512))
185 Вызывает Style->Set("VREditorStyle.Copy", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Copy", Icon512x512))
186 Вызывает Style->Set("VREditorStyle.Cut", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Cut", Icon512x512))
187 Вызывает Style->Set("VREditorStyle.Paste", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Paste", Icon512x512))
188 Вызывает Style->Set("VREditorStyle.Delete", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Delete", Icon512x512))
189 Вызывает Style->Set("VREditorStyle.Duplicate", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Duplicate", Icon512x512))
190 Вызывает Style->Set("VREditorStyle.SnapToFloor", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Snaps", Icon512x512))
191 Вызывает Style->Set("VREditorStyle.DeselectAll", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Deselect_All", Icon512x512))
193 Вызывает Style->Set("VREditorStyle.Flashlight", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Flashlight", Icon512x512))
194 Вызывает Style->Set("VREditorStyle.Screenshot", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Screenshot", Icon512x512))
195 Вызывает Style->Set("VREditorStyle.Simulate", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Simulate", Icon512x512))
196 Вызывает Style->Set("VREditorStyle.Pause", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Pause", Icon512x512))
197 Вызывает Style->Set("VREditorStyle.Play", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Play", Icon512x512))
198 Вызывает Style->Set("VREditorStyle.Resume", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Resume", Icon512x512))
199 Вызывает Style->Set("VREditorStyle.SaveSimulation", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Save_Actors", Icon512x512))
201 Вызывает Style->Set("VREditorStyle.Translate", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Translate", Icon512x512))
202 Вызывает Style->Set("VREditorStyle.Rotate", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Rotate", Icon512x512))
203 Вызывает Style->Set("VREditorStyle.Scale", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Scale", Icon512x512))
204 Вызывает Style->Set("VREditorStyle.Universal", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Universal", Icon512x512))
205 Вызывает Style->Set("VREditorStyle.WorldSpace", new IMAGE_BRUSH("Icons/VREditor/T_Radial_World_Space", Icon512x512))
206 Вызывает Style->Set("VREditorStyle.LocalSpace", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Local_Space", Icon512x512))
208 Вызывает Style->Set("VREditorStyle.AlignActors", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Align_Actors", Icon512x512))
209 Вызывает Style->Set("VREditorStyle.SetTargets", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Set_Targets", Icon512x512))
210 Вызывает Style->Set("VREditorStyle.GridNum", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Grid_Num", Icon512x512))
211 Вызывает Style->Set("VREditorStyle.TranslateSnap", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Translate_Snap", Icon512x512))
212 Вызывает Style->Set("VREditorStyle.AngleNum", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Angle_Num", Icon512x512))
213 Вызывает Style->Set("VREditorStyle.RotateSnap", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Rotate_Snap", Icon512x512))
214 Вызывает Style->Set("VREditorStyle.ScaleNum", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Scale_Num", Icon512x512))
215 Вызывает Style->Set("VREditorStyle.ScaleSnap", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Scale_Snap", Icon512x512))
217 Вызывает Style->Set("VREditorStyle.ContentBrowser", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Content_Browser", Icon512x512))
218 Вызывает Style->Set("VREditorStyle.Details", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Details", Icon512x512))
219 Вызывает Style->Set("VREditorStyle.ModesPanel", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Modes_Panel", Icon512x512))
220 Вызывает Style->Set("VREditorStyle.Sequencer", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Sequencer", Icon512x512))
221 Вызывает Style->Set("VREditorStyle.WorldOutliner", new IMAGE_BRUSH("Icons/VREditor/T_Radial_World_Outliner", Icon512x512))
222 Вызывает Style->Set("VREditorStyle.WorldSettings", new IMAGE_BRUSH("Icons/VREditor/T_Radial_World_Settings", Icon512x512))
224 Вызывает Style->Set("VREditorStyle.SequencerPlay", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Play", Icon512x512))
225 Вызывает Style->Set("VREditorStyle.SequencerStop", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Stop", Icon512x512))
226 Вызывает Style->Set("VREditorStyle.SequencerReverse", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Reverse", Icon512x512))
227 Вызывает Style->Set("VREditorStyle.Scrub", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Scrub", Icon512x512))
228 Вызывает Style->Set("VREditorStyle.PlayFromStart", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Start", Icon512x512))
229 Вызывает Style->Set("VREditorStyle.ToggleLooping", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Seq_Loop", Icon512x512))
231 Вызывает Style->Set("VREditorStyle.Home", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Home_v1", Icon512x512))
232 Вызывает Style->Set("VREditorStyle.OneLevel", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Home_v2", Icon512x512))
233 Вызывает Style->Set("VREditorStyle.TwoLevel", new IMAGE_BRUSH("Icons/VREditor/T_Radial_Home_v3", Icon512x512))
235 Вызывает Style->Set("VREditorStyle.SystemMenu", new IMAGE_BRUSH("Icons/VREditor/T_Radial_VR_Icon", Icon512x512))
236 Вызывает Style->Set("VREditorStyle.ExitVRMode", new IMAGE_BRUSH("Icons/VREditor/T_Radial_VR_Icon", Icon512x512))
238 Возвращает Style
```

<a id="sym-1145522"></a>

## FVREditorStyle::ReloadTextures

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 241 · function

```
void FVREditorStyle::ReloadTextures()
```

AST · строки 241–244

```
243 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1145523"></a>

## FVREditorStyle::Get

Source/Editor/VREditor/Private/VREditorStyle.cpp, строка 246 · function

```
const ISlateStyle & FVREditorStyle::Get()
```

Границы Ctags · строки 246–254

```
248 Если (!VREditorStyleInstance.IsValid())
250   Записывает в VREditorStyleInstance значение Create()
251   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*VREditorStyleInstance)
253 Возвращает *VREditorStyleInstance
```

<a id="sym-1145524"></a>

## UVREditorWidgetComponent::UVREditorWidgetComponent

Source/Editor/VREditor/Private/VREditorWidgetComponent.cpp, строка 13 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVREditorWidgetComponent::UVREditorWidgetComponent()
```

AST · строки 13–44

```
14 Инициализирует — : Super(), DrawingPolicy(EVREditorWidgetDrawingPolicy::Always), bIsHovering(false), bHasEverDrawn(false)
19 Записывает в bSelectable значение false
20 Вызывает SetCastShadow(false)
22 Если (UNLIKELY(IsRunningDedicatedServer()) || HasAnyFlags(RF_ClassDefaultObject))
24   Завершает вызов без значения
27 Если (!IsRunningCommandlet())
29   Если (IVREditorModule::IsAvailable())
31     Объявляет — IVREditorModule& VRModule = IVREditorModule::Get();
33     Если (UVREditorMode* VRMode = VRModule.GetVRMode())
35       Объявляет — const UVREditorAssetContainer& VRAssetContainer = VRMode->GetAssetContainer();
37       Записывает в TranslucentMaterial значение VRAssetContainer.WidgetMaterial
38       Записывает в TranslucentMaterial_OneSided значение VRAssetContainer.WidgetMaterial
```

<a id="sym-1145525"></a>

## UVREditorWidgetComponent::ShouldDrawWidget

Source/Editor/VREditor/Private/VREditorWidgetComponent.cpp, строка 47 · function

```
bool UVREditorWidgetComponent::ShouldDrawWidget() const
```

AST · строки 47–57

```
49 Если ( DrawingPolicy == EVREditorWidgetDrawingPolicy::Always || (DrawingPolicy == EVREditorWidgetDrawingPolicy::Hovering && bIsHovering) || !bHasEverDrawn )
53   Возвращает Super::ShouldDrawWidget()
56 Возвращает false
```

<a id="sym-1145526"></a>

## UVREditorWidgetComponent::DrawWidgetToRenderTarget

Source/Editor/VREditor/Private/VREditorWidgetComponent.cpp, строка 59 · function

```
void UVREditorWidgetComponent::DrawWidgetToRenderTarget(float DeltaTime)
```

AST · строки 59–64

```
61 Записывает в bHasEverDrawn значение true
63 Вызывает Super::DrawWidgetToRenderTarget(DeltaTime)
```

<a id="sym-1145527"></a>

## UVREditorWidgetComponent::UVREditorWidgetComponent

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 27 · prototype

```
UVREditorWidgetComponent::UVREditorWidgetComponent()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145524)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1145528"></a>

## UVREditorWidgetComponent::SetDrawingPolicy

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 29 · function

```
void UVREditorWidgetComponent::SetDrawingPolicy(EVREditorWidgetDrawingPolicy Value)
```

Выполняет присваивание DrawingPolicy из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в DrawingPolicy значение Value
```

<a id="sym-1145529"></a>

## UVREditorWidgetComponent::GetDrawingPolicy

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 30 · function

```
EVREditorWidgetDrawingPolicy UVREditorWidgetComponent::GetDrawingPolicy() const
```

AST · строки 30–30

```
30 Возвращает DrawingPolicy
```

<a id="sym-1145530"></a>

## UVREditorWidgetComponent::SetIsHovering

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 32 · function

```
void UVREditorWidgetComponent::SetIsHovering(bool Value)
```

Выполняет присваивание bIsHovering из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bIsHovering значение Value
```

<a id="sym-1145531"></a>

## UVREditorWidgetComponent::GetIsHovering

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 33 · function

```
bool UVREditorWidgetComponent::GetIsHovering() const
```

AST · строки 33–33

```
33 Возвращает bIsHovering
```

<a id="sym-1145532"></a>

## UVREditorWidgetComponent::ShouldDrawWidget

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 36 · prototype

```
bool UVREditorWidgetComponent::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145525)

<a id="sym-1145533"></a>

## UVREditorWidgetComponent::DrawWidgetToRenderTarget

Source/Editor/VREditor/Private/VREditorWidgetComponent.h, строка 38 · prototype

```
void UVREditorWidgetComponent::DrawWidgetToRenderTarget(float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145526)

<a id="sym-1145534"></a>

## UVRModeSettings::UVRModeSettings

Source/Editor/VREditor/Private/VRModeSettings.cpp, строка 12 · function

```
UVRModeSettings::UVRModeSettings()
```

Границы Ctags · строки 12–17

```
16 Пустое тело функции.
```

<a id="sym-1145535"></a>

## UVRModeSettings::PostEditChangeProperty

Source/Editor/VREditor/Private/VRModeSettings.cpp, строка 20 · function

```
void UVRModeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 20–39

```
22 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Super::PostEditChangeProperty(PropertyChangedEvent);
24 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UVRModeSettings, bEnableAutoVREditMode) && bEnableAutoVREditMode == true)
30 Объявляет — FSuppressableWarningDialog::FSetupInfo SetupInfo(LOCTEXT("VRModeEntry_Message", "VR Mode enables you to work on your project in virtual reality using motion controllers. This feature is still under development, so you may experience bugs or crashes while using it."), LOCTEXT("VRModeEntry_Title", "Entering VR Mode - Experimental"), "Warning_VRModeEntry", GEditorSettingsIni);
33 Записывает в SetupInfo.ConfirmText значение LOCTEXT("VRModeEntry_ConfirmText", "Continue")
34 Записывает в SetupInfo.CancelText значение LOCTEXT("VRModeEntry_CancelText", "Cancel")
35 Записывает в SetupInfo.bDefaultToSuppressInTheFuture значение true
36 Объявляет — FSuppressableWarningDialog VRModeEntryWarning(SetupInfo);
37 Записывает в bEnableAutoVREditMode значение (VRModeEntryWarning.ShowModal() != FSuppressableWarningDialog::Cancel) ? true : false
```

<a id="sym-1145536"></a>

## UVRScoutingInteractor::UVRScoutingInteractor

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UVRScoutingInteractor::UVRScoutingInteractor()
```

AST · строки 24–28

```
24 Инициализирует — : Super(), FlyingIndicatorComponent(nullptr)
27 Пустое тело функции.
```

<a id="sym-1145537"></a>

## UVRScoutingInteractor::GetSlideDelta_Implementation

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 30 · function

```
float UVRScoutingInteractor::GetSlideDelta_Implementation() const
```

AST · строки 30–33

```
32 Возвращает 0.0f
```

<a id="sym-1145538"></a>

## UVRScoutingInteractor::SetupComponent_Implementation

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 35 · function

```
void UVRScoutingInteractor::SetupComponent_Implementation(AActor * OwningActor)
```

AST · строки 35–55

```
37 Вызывает Super::SetupComponent_Implementation(OwningActor)
39 Вызывает CreateEditorInput()
43 Записывает в FlyingIndicatorComponent значение NewObject<UStaticMeshComponent>(OwningActor)
44 Вызывает OwningActor->AddOwnedComponent(FlyingIndicatorComponent)
45 Вызывает FlyingIndicatorComponent->SetupAttachment(HandMeshComponent)
47 Вызывает FlyingIndicatorComponent->RegisterComponent()
49 Вызывает FlyingIndicatorComponent->SetMobility(EComponentMobility::Movable)
50 Вызывает FlyingIndicatorComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
51 Вызывает FlyingIndicatorComponent->SetCollisionResponseToAllChannels(ECollisionResponse::ECR_Ignore)
52 Вызывает FlyingIndicatorComponent->SetVisibility(false)
53 Вызывает FlyingIndicatorComponent->SetCastShadow(false)
```

<a id="sym-1145539"></a>

## UVRScoutingInteractor::Shutdown_Implementation

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 57 · function

```
void UVRScoutingInteractor::Shutdown_Implementation()
```

AST · строки 57–63

```
59 Вызывает Super::Shutdown_Implementation()
61 Записывает в FlyingIndicatorComponent значение nullptr
62 Вызывает RemoveEditorInput()
```

<a id="sym-1145540"></a>

## UVRScoutingInteractor::SetGizmoMode

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 65 · function

```
void UVRScoutingInteractor::SetGizmoMode(EGizmoHandleTypes InGizmoMode)
```

AST · строки 65–68

```
67 Вызывает FVREditorActionCallbacks::SetGizmoMode(&GetVRMode(), InGizmoMode)
```

<a id="sym-1145541"></a>

## UVRScoutingInteractor::GetGizmoMode

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 70 · function

```
EGizmoHandleTypes UVRScoutingInteractor::GetGizmoMode() const
```

AST · строки 70–73

```
72 Возвращает FVREditorActionCallbacks::GetGizmoMode(&GetVRMode())
```

<a id="sym-1145542"></a>

## UVRScoutingInteractor::GetSelectedActors

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 75 · function

```
TArray<AActor * > UVRScoutingInteractor::GetSelectedActors()
```

AST · строки 75–95

```
77 Ветка препроцессора — #if WITH_EDITOR
78   Если (GEditor != nullptr)
80     Объявляет — TArray<AActor*> SelectedActors;
81     Вызывает SelectedActors.Reserve(GEditor->GetSelectedActorCount())
83     Цикл — for (auto It = GEditor->GetSelectedActorIterator(); It; ++It)
85       Если (AActor* Actor = Cast<AActor>(*It))
87         Вызывает SelectedActors.Emplace(Actor)
91     Возвращает SelectedActors
94 Возвращает TArray<AActor*>()
```

<a id="sym-1145543"></a>

## UVRScoutingInteractor::CreateEditorInput

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 97 · function

```
void UVRScoutingInteractor::CreateEditorInput()
```

AST · строки 97–101

```
99 Записывает в EditorOnlyInputComponent значение NewObject<UInputComponent>(this, UInputSettings::GetDefaultInputComponentClass(), TEXT("VScoutInputComponent0"), RF_Transient)
100 Вызывает UInputDelegateBinding::BindInputDelegates(GetClass(), EditorOnlyInputComponent, this)
```

<a id="sym-1145544"></a>

## UVRScoutingInteractor::RemoveEditorInput

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 103 · function

```
void UVRScoutingInteractor::RemoveEditorInput()
```

AST · строки 103–112

```
105 Вызывает ensure(!bReceivesEditorInput)
107 Если (EditorOnlyInputComponent)
109   Вызывает EditorOnlyInputComponent->DestroyComponent()
111 Записывает в EditorOnlyInputComponent значение nullptr
```

<a id="sym-1145545"></a>

## UVRScoutingInteractor::SetReceivesEditorInput

Source/Editor/VREditor/Private/VRScoutingInteractor.cpp, строка 114 · function

```
void UVRScoutingInteractor::SetReceivesEditorInput(bool bInValue)
```

AST · строки 114–125

```
116 Записывает в bReceivesEditorInput значение bInValue
117 Если (bReceivesEditorInput)
119   Вызывает CreateEditorInput()
121 Иначе
123   Вызывает RemoveEditorInput()
```

<a id="sym-1145546"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/VREditor/Public/IVREditorModule.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVREditingModeEnter)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVREditingModeEnter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1145547"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/VREditor/Public/IVREditorModule.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVREditingModeExit)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVREditingModeExit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1145548"></a>

## IVREditorModule::OnVREditingModeEnter

Source/Editor/VREditor/Public/IVREditorModule.h, строка 22 · prototype

```
FOnVREditingModeEnter & IVREditorModule::OnVREditingModeEnter()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145549"></a>

## IVREditorModule::OnVREditingModeExit

Source/Editor/VREditor/Public/IVREditorModule.h, строка 25 · prototype

```
FOnVREditingModeExit & IVREditorModule::OnVREditingModeExit()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145550"></a>

## IVREditorModule::Get

Source/Editor/VREditor/Public/IVREditorModule.h, строка 33 · function

```
IVREditorModule & IVREditorModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::LoadModuleChecked< IVREditorModule >( "VREditor" )
```

<a id="sym-1145551"></a>

## IVREditorModule::IsAvailable

Source/Editor/VREditor/Public/IVREditorModule.h, строка 43 · function

```
bool IVREditorModule::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded( "VREditor" )
```

<a id="sym-1145552"></a>

## IVREditorModule::IsVREditorEnabled

Source/Editor/VREditor/Public/IVREditorModule.h, строка 53 · prototype

```
bool IVREditorModule::IsVREditorEnabled() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145553"></a>

## IVREditorModule::IsVREditorAvailable

Source/Editor/VREditor/Public/IVREditorModule.h, строка 61 · prototype

```
bool IVREditorModule::IsVREditorAvailable() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145554"></a>

## IVREditorModule::IsVREditorButtonActive

Source/Editor/VREditor/Public/IVREditorModule.h, строка 68 · prototype

```
bool IVREditorModule::IsVREditorButtonActive() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145555"></a>

## IVREditorModule::EnableVREditor

Source/Editor/VREditor/Public/IVREditorModule.h, строка 77 · prototype

```
void IVREditorModule::EnableVREditor(const bool bEnable,const bool bForceWithoutHMD=false)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145556"></a>

## IVREditorModule::IsVREditorModeActive

Source/Editor/VREditor/Public/IVREditorModule.h, строка 85 · prototype

```
bool IVREditorModule::IsVREditorModeActive()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145557"></a>

## IVREditorModule::GetVRMode

Source/Editor/VREditor/Public/IVREditorModule.h, строка 93 · prototype

```
class:UVREditorMode * IVREditorModule::GetVRMode()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145558"></a>

## IVREditorModule::GetVRModeBase

Source/Editor/VREditor/Public/IVREditorModule.h, строка 96 · prototype

```
class:UVREditorModeBase * IVREditorModule::GetVRModeBase()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145559"></a>

## IVREditorModule::UpdateActorPreview

Source/Editor/VREditor/Public/IVREditorModule.h, строка 104 · prototype

```
void IVREditorModule::UpdateActorPreview(TSharedRef<class SWidget> InWidget,int32 Index,AActor * Actor=nullptr,bool bIsDetached=false)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145560"></a>

## IVREditorModule::UpdateExternalUMGUI

Source/Editor/VREditor/Public/IVREditorModule.h, строка 114 · prototype

```
void IVREditorModule::UpdateExternalUMGUI(const struct FVREditorFloatingUICreationContext & CreationContext)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145561"></a>

## IVREditorModule::UpdateExternalSlateUI

Source/Editor/VREditor/Public/IVREditorModule.h, строка 123 · prototype

```
void IVREditorModule::UpdateExternalSlateUI(TSharedRef<SWidget> InSlateWidget,FName Name,FVector2D InSize=FVector2D::ZeroVector)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145562"></a>

## IVREditorModule::GetRadialMenuExtender

Source/Editor/VREditor/Public/IVREditorModule.h, строка 127 · prototype

```
TSharedPtr<class FExtender> IVREditorModule::GetRadialMenuExtender()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1145563"></a>

## AVREditorTeleporter::AVREditorTeleporter

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 33 · prototype

```
UE_API AVREditorTeleporter::AVREditorTeleporter()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144902)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1145564"></a>

## AVREditorTeleporter::Init

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 37 · prototype

```
UE_API void AVREditorTeleporter::Init(class UVREditorMode * InMode)
```

Явное объявление · строки 37–37

```
37 Событие AVREditorTeleporter::Init допускает переопределение в Blueprint. Нативная точка реализации — Init_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1145.md#sym-1144903)

<a id="sym-1145565"></a>

## AVREditorTeleporter::Shutdown

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 41 · prototype

```
UE_API void AVREditorTeleporter::Shutdown()
```

Явное объявление · строки 41–41

```
41 Событие AVREditorTeleporter::Shutdown допускает переопределение в Blueprint. Нативная точка реализации — Shutdown_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1145.md#sym-1144904)

<a id="sym-1145566"></a>

## AVREditorTeleporter::IsAiming

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 45 · prototype

```
UE_API bool AVREditorTeleporter::IsAiming() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144905)

Комментарий исходника

```
Whether we are currently aiming to teleport.
```

<a id="sym-1145567"></a>

## AVREditorTeleporter::IsTeleporting

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 48 · prototype

```
UE_API bool AVREditorTeleporter::IsTeleporting() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144906)

<a id="sym-1145568"></a>

## AVREditorTeleporter::GetVRMode

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 51 · prototype

```
UE_API class UVREditorMode * AVREditorTeleporter::GetVRMode() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144907)

<a id="sym-1145569"></a>

## AVREditorTeleporter::StartTeleport

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 55 · prototype

```
UE_API void AVREditorTeleporter::StartTeleport()
```

Явное объявление · строки 55–55

```
55 Событие AVREditorTeleporter::StartTeleport допускает переопределение в Blueprint. Нативная точка реализации — StartTeleport_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1145.md#sym-1144909)

<a id="sym-1145570"></a>

## AVREditorTeleporter::TeleportDone

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 59 · prototype

```
UE_API void AVREditorTeleporter::TeleportDone()
```

Явное объявление · строки 59–59

```
59 Событие AVREditorTeleporter::TeleportDone допускает переопределение в Blueprint. Нативная точка реализации — TeleportDone_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1145.md#sym-1144916)

<a id="sym-1145571"></a>

## AVREditorTeleporter::SetVisibility

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 63 · prototype

```
UE_API void AVREditorTeleporter::SetVisibility(const bool bVisible)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144919)

Комментарий исходника

```
Hide or show the teleporter visuals
```

<a id="sym-1145572"></a>

## AVREditorTeleporter::SetColor

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 67 · prototype

```
UE_API void AVREditorTeleporter::SetColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144920)

Комментарий исходника

```
Sets the color for the teleporter visuals
```

<a id="sym-1145573"></a>

## AVREditorTeleporter::GetSlideDelta

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 71 · prototype

```
UE_API float AVREditorTeleporter::GetSlideDelta(UVREditorInteractor * Interactor,const bool Axis)
```

Явное объявление · строки 71–71

```
71 Событие AVREditorTeleporter::GetSlideDelta допускает переопределение в Blueprint. Нативная точка реализации — GetSlideDelta_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1145.md#sym-1144925)

<a id="sym-1145574"></a>

## AVREditorTeleporter::Tick

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 76 · prototype

```
UE_API void AVREditorTeleporter::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144908)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-1145575"></a>

## AVREditorTeleporter::IsEditorOnly

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 77 · function

```
bool AVREditorTeleporter::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-1145576"></a>

## AVREditorTeleporter::StartAiming

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 85 · prototype

```
UE_API void AVREditorTeleporter::StartAiming(class UViewportInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144910)

Комментарий исходника

```
Functions we call to handle teleporting in navigation mode
```

<a id="sym-1145577"></a>

## AVREditorTeleporter::StopAiming

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 89 · prototype

```
UE_API void AVREditorTeleporter::StopAiming()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144911)

Комментарий исходника

```
Cancel teleport aiming mode without doing the teleport
```

<a id="sym-1145578"></a>

## AVREditorTeleporter::DoTeleport

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 93 · prototype

```
UE_API void AVREditorTeleporter::DoTeleport()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144912)

Комментарий исходника

```
Do and finalize teleport.
```

<a id="sym-1145579"></a>

## AVREditorTeleporter::GetInteractorTryingTeleport

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 99 · prototype

```
UE_API UViewportInteractor * AVREditorTeleporter::GetInteractorTryingTeleport() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144913)

Комментарий исходника

```
Get the actor we're currently trying to teleport with.
Valid during aiming and teleporting.
```

<a id="sym-1145580"></a>

## AVREditorTeleporter::OnPreviewInputAction

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 102 · prototype

```
UE_API void AVREditorTeleporter::OnPreviewInputAction(class FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144914)

Комментарий исходника

```
Called when the user presses a button on their motion controller device
```

<a id="sym-1145581"></a>

## AVREditorTeleporter::Teleport

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 106 · prototype

```
UE_API void AVREditorTeleporter::Teleport(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144915)

Комментарий исходника

```
Move the roomspace using lerp towards the new location
```

<a id="sym-1145582"></a>

## AVREditorTeleporter::UpdateTeleportAim

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 109 · prototype

```
UE_API void AVREditorTeleporter::UpdateTeleportAim(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144917)

Комментарий исходника

```
Updating aiming with teleport to end of laser and pulling and pushing
```

<a id="sym-1145583"></a>

## AVREditorTeleporter::UpdatePushPullTeleporter

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 112 · prototype

```
UE_API FVector AVREditorTeleporter::UpdatePushPullTeleporter(class UVREditorInteractor * VREditorInteractor,const FVector & LaserPointerStart,const FVector & LaserPointerEnd,const bool bEnablePushPull=true)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144918)

Комментарий исходника

```
Helper function to push and pull the teleporter along the laser
```

<a id="sym-1145584"></a>

## AVREditorTeleporter::UpdateVisuals

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 115 · prototype

```
UE_API void AVREditorTeleporter::UpdateVisuals(const FVector & NewLocation)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144921)

Комментарий исходника

```
Figures out the new transforms for all the visuals based on the new location and the transforms of the HMD and motioncontrollers
```

<a id="sym-1145585"></a>

## AVREditorTeleporter::Show

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 118 · prototype

```
UE_API void AVREditorTeleporter::Show(const bool bShow)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144922)

Комментарий исходника

```
If we want to start showing or hiding the meshes
```

<a id="sym-1145586"></a>

## AVREditorTeleporter::UpdateFadingState

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 120 · prototype

```
UE_API void AVREditorTeleporter::UpdateFadingState(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144923)

<a id="sym-1145587"></a>

## AVREditorTeleporter::CalculateAnimatedScaleFactor

Source/Editor/VREditor/Public/Teleporter/VREditorTeleporter.h, строка 123 · prototype

```
UE_API float AVREditorTeleporter::CalculateAnimatedScaleFactor() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144924)

Комментарий исходника

```
Calculated the scale for animation
```

<a id="sym-1145588"></a>

## AVREditorFloatingUI::AVREditorFloatingUI

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 84 · prototype

```
AVREditorFloatingUI::AVREditorFloatingUI(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144983)

Комментарий исходника

```
Default constructor which sets up safe defaults
```

<a id="sym-1145589"></a>

## AVREditorFloatingUI::SetSlateWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 87 · prototype

```
void AVREditorFloatingUI::SetSlateWidget(class UVREditorUISystem & InitOwner,const VREditorPanelID & InID,const TSharedRef<SWidget> & InitSlateWidget,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144985)

Комментарий исходника

```
Creates a FVREditorFloatingUI using a Slate widget, and sets up safe defaults
```

<a id="sym-1145590"></a>

## AVREditorFloatingUI::SetSlateWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 88 · prototype

```
void AVREditorFloatingUI::SetSlateWidget(const TSharedRef<SWidget> & InitSlateWidget)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144986)

<a id="sym-1145591"></a>

## AVREditorFloatingUI::SetUMGWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 91 · prototype

```
void AVREditorFloatingUI::SetUMGWidget(class UVREditorUISystem & InitOwner,const VREditorPanelID & InID,class TSubclassOf<class UUserWidget> InitUserWidgetClass,const FIntPoint InitResolution,const float InitScale,const EDockedTo InitDockedTo)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144987)

Комментарий исходника

```
Creates a FVREditorFloatingUI using a UMG user widget, and sets up safe defaults
```

<a id="sym-1145592"></a>

## AVREditorFloatingUI::TickManually

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 93 · prototype

```
void AVREditorFloatingUI::TickManually(float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144988)

<a id="sym-1145593"></a>

## AVREditorFloatingUI::IsUIVisible

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 96 · function

```
bool AVREditorFloatingUI::IsUIVisible() const
```

Возвращает результат bShouldBeVisible.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает bShouldBeVisible.GetValue()
```

<a id="sym-1145594"></a>

## AVREditorFloatingUI::ShowUI

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 102 · prototype

```
void AVREditorFloatingUI::ShowUI(const bool bShow,const bool bAllowFading=true,const float InitFadeDelay=0.0f,const bool bInClearWidgetOnHide=false)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144998)

Комментарий исходника

```
Shows or hides the UI (also enables collision, and performs a transition effect)
```

<a id="sym-1145595"></a>

## AVREditorFloatingUI::SetResolution

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 105 · prototype

```
void AVREditorFloatingUI::SetResolution(const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144999)

Комментарий исходника

```
Sets the resolution of this floating UI panel and resets the window mesh accordingly.
```

<a id="sym-1145596"></a>

## AVREditorFloatingUI::GetWidgetComponent

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 108 · function

```
class:UVREditorWidgetComponent * AVREditorFloatingUI::GetWidgetComponent()
```

AST · строки 108–111

```
110 Возвращает WidgetComponent
```

<a id="sym-1145597"></a>

## AVREditorFloatingUI::GetMeshComponent

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 114 · function

```
class:UStaticMeshComponent * AVREditorFloatingUI::GetMeshComponent()
```

AST · строки 114–117

```
116 Возвращает WindowMeshComponent
```

<a id="sym-1145598"></a>

## AVREditorFloatingUI::GetSize

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 120 · prototype

```
FVector2D AVREditorFloatingUI::GetSize() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1145000)

Комментарий исходника

```
Returns the actual size of the UI in either axis, after scaling has been applied.  Does not take into animation or world scaling
```

<a id="sym-1145599"></a>

## AVREditorFloatingUI::GetScale

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 123 · prototype

```
float AVREditorFloatingUI::GetScale() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145001)

Комментарий исходника

```
Gets the scale
```

<a id="sym-1145600"></a>

## AVREditorFloatingUI::SetScale

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 126 · prototype

```
void AVREditorFloatingUI::SetScale(const float NewSize,const bool bScaleWidget=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145002)

Комментарий исходника

```
Sets a new size for the UI
```

<a id="sym-1145601"></a>

## AVREditorFloatingUI::SetWidgetComponentScale

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 129 · prototype

```
void AVREditorFloatingUI::SetWidgetComponentScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145003)

Комментарий исходника

```
Set the widget scale
```

<a id="sym-1145602"></a>

## AVREditorFloatingUI::SetTransform

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 132 · prototype

```
void AVREditorFloatingUI::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144991)

Комментарий исходника

```
Sets the UI transform
```

<a id="sym-1145603"></a>

## AVREditorFloatingUI::BeginDestroy

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 135 · prototype

```
void AVREditorFloatingUI::BeginDestroy()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144992)

Комментарий исходника

```
AActor overrides
```

<a id="sym-1145604"></a>

## AVREditorFloatingUI::Destroyed

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 136 · prototype

```
void AVREditorFloatingUI::Destroyed()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144989)

<a id="sym-1145605"></a>

## AVREditorFloatingUI::CleanupWidgetReferences

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 138 · prototype

```
void AVREditorFloatingUI::CleanupWidgetReferences()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144990)

<a id="sym-1145606"></a>

## AVREditorFloatingUI::IsEditorOnly

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 140 · function

```
bool AVREditorFloatingUI::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–143

```
142 Возвращает true
```

<a id="sym-1145607"></a>

## AVREditorFloatingUI::GetOwner

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 147 · function

```
UVREditorUISystem & AVREditorFloatingUI::GetOwner()
```

Границы Ctags · строки 147–151

```
149 Вызывает check( Owner != nullptr )
150 Возвращает *Owner
```

<a id="sym-1145608"></a>

## AVREditorFloatingUI::GetOwner

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 154 · function

```
const UVREditorUISystem & AVREditorFloatingUI::GetOwner() const
```

Границы Ctags · строки 154–158

```
156 Вызывает check( Owner != nullptr )
157 Возвращает *Owner
```

<a id="sym-1145609"></a>

## AVREditorFloatingUI::GetUserWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 162 · function

```
T * AVREditorFloatingUI::GetUserWidget() const
```

AST · строки 162–165

```
164 Возвращает CastChecked<T>( UserWidget )
```

<a id="sym-1145610"></a>

## AVREditorFloatingUI::GetUserWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 168 · prototype

```
UUserWidget * AVREditorFloatingUI::GetUserWidget()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144996)

Комментарий исходника

```
Gets the current user widget of this floating UI, return nullptr if using slate widget
```

<a id="sym-1145611"></a>

## AVREditorFloatingUI::GetInitialScale

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 171 · prototype

```
float AVREditorFloatingUI::GetInitialScale() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144997)

Комментарий исходника

```
Gets the initial size of this UI
```

<a id="sym-1145612"></a>

## AVREditorFloatingUI::SetupWidgetComponent

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 174 · prototype

```
void AVREditorFloatingUI::SetupWidgetComponent()
```

[Разбор связанной реализации](symbols-1145.md#sym-1144984)

Комментарий исходника

```
Called to finish setting everything up, after a widget has been assigned
```

<a id="sym-1145613"></a>

## AVREditorFloatingUI::GetID

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 177 · prototype

```
VREditorPanelID AVREditorFloatingUI::GetID() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145004)

Комментарий исходника

```
Gets the ID of this panel.
```

<a id="sym-1145614"></a>

## AVREditorFloatingUI::GetSlateWidget

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 180 · prototype

```
TSharedPtr<SWidget> AVREditorFloatingUI::GetSlateWidget() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145005)

Комментарий исходника

```
Gets the current slate widget.
```

<a id="sym-1145615"></a>

## AVREditorFloatingUI::SetWindowMesh

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 183 · prototype

```
void AVREditorFloatingUI::SetWindowMesh(class UStaticMesh * InWindowMesh)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145006)

Комментарий исходника

```
Set mesh on window mesh component.
```

<a id="sym-1145616"></a>

## AVREditorFloatingUI::CalculateAnimatedScale

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 192 · prototype

```
FVector AVREditorFloatingUI::CalculateAnimatedScale() const
```

[Разбор связанной реализации](symbols-1145.md#sym-1144994)

Комментарий исходника

```
Returns a scale to use for this widget that takes into account animation
```

<a id="sym-1145617"></a>

## AVREditorFloatingUI::SetCollision

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 195 · prototype

```
void AVREditorFloatingUI::SetCollision(const ECollisionEnabled::Type InCollisionType,const ECollisionResponse InCollisionResponse,const ECollisionChannel InCollisionChannel)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144995)

Комментарий исходника

```
Set collision on components
```

<a id="sym-1145618"></a>

## AVREditorFloatingUI::UpdateFadingState

Source/Editor/VREditor/Public/UI/VREditorFloatingUI.h, строка 200 · prototype

```
void AVREditorFloatingUI::UpdateFadingState(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1145.md#sym-1144993)

Комментарий исходника

```
Called after spawning, and every Tick, to update opacity of the widget
```

<a id="sym-1145619"></a>

## FVRButton::GENERATED_USTRUCT_BODY

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 53 · prototype

```
FVRButton::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1145620"></a>

## FVRButton::FVRButton

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 77 · function

```
FVRButton::FVRButton()
```

AST · строки 77–85

```
78 Инициализирует — : ButtonWidget(nullptr), AnimationDirection(EVREditorAnimationState::None), OriginalRelativeScale(FVector::ZeroVector), CurrentScale(1.0f), MinScale(1.0f), MaxScale(1.10f), ScaleRate(2.0f)
85 Пустое тело функции.
```

<a id="sym-1145621"></a>

## FVRButton::FVRButton

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 87 · function

```
FVRButton::FVRButton(class UVREditorWidgetComponent * InButtonWidget,FVector InOriginalScale,EVREditorAnimationState InAnimationDirection=EVREditorAnimationState::None,float InCurrentScale=1.0f,float InMinScale=1.0f,float InMaxScale=1.25f,float InScaleRate=2.0f)
```

AST · строки 87–96

```
89 Инициализирует — : ButtonWidget(InButtonWidget), AnimationDirection(InAnimationDirection), OriginalRelativeScale(InOriginalScale), CurrentScale(InCurrentScale), MinScale(InMinScale), MaxScale(InMaxScale), ScaleRate(InScaleRate)
96 Пустое тело функции.
```

<a id="sym-1145622"></a>

## UVREditorUISystem::UVREditorUISystem

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 112 · prototype

```
UVREditorUISystem::UVREditorUISystem()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145055)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145623"></a>

## UVREditorUISystem::Init

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 115 · prototype

```
void UVREditorUISystem::Init(class UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145056)

Комментарий исходника

```
Initializes default values for the UISystem and creates the UI panels
```

<a id="sym-1145624"></a>

## UVREditorUISystem::UpdateInteractors

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 117 · prototype

```
void UVREditorUISystem::UpdateInteractors()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145057)

<a id="sym-1145625"></a>

## UVREditorUISystem::Shutdown

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 120 · prototype

```
void UVREditorUISystem::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145058)

Комментарий исходника

```
Shuts down the UISystem whenever the mode is exited
```

<a id="sym-1145626"></a>

## UVREditorUISystem::Tick

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 123 · prototype

```
void UVREditorUISystem::Tick(class FEditorViewportClient * ViewportClient,const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145062)

Комментарий исходника

```
Called by VREditorMode to update us every frame
```

<a id="sym-1145627"></a>

## UVREditorUISystem::Render

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 126 · prototype

```
void UVREditorUISystem::Render(const class FSceneView * SceneView,class FViewport * Viewport,class FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145063)

Комментарий исходника

```
Called by VREditorMode to draw debug graphics every frame
```

<a id="sym-1145628"></a>

## UVREditorUISystem::GetOwner

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 129 · function

```
class:UVREditorMode & UVREditorUISystem::GetOwner()
```

Границы Ctags · строки 129–132

```
131 Возвращает *VRMode
```

<a id="sym-1145629"></a>

## UVREditorUISystem::GetOwner

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 135 · function

```
const class UVREditorMode & UVREditorUISystem::GetOwner() const
```

Границы Ctags · строки 135–138

```
137 Возвращает *VRMode
```

<a id="sym-1145630"></a>

## UVREditorUISystem::IsShowingEditorUIPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 141 · prototype

```
bool UVREditorUISystem::IsShowingEditorUIPanel(const VREditorPanelID & InPanelID) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145066)

Комментарий исходника

```
Returns true if the specified editor UI panel is currently visible
```

<a id="sym-1145631"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 144 · prototype

```
void UVREditorUISystem::ShowEditorUIPanel(const UWidgetComponent * WidgetComponent,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront=false,const bool bDragFromOpen=false,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145067)

Комментарий исходника

```
Sets whether the specified editor UI panel should be visible.  Any other UI floating off this hand will be dismissed when showing it.
```

<a id="sym-1145632"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 145 · prototype

```
void UVREditorUISystem::ShowEditorUIPanel(const VREditorPanelID & InPanelID,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront=false,const bool bDragFromOpen=false,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145068)

<a id="sym-1145633"></a>

## UVREditorUISystem::ShowEditorUIPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 146 · prototype

```
void UVREditorUISystem::ShowEditorUIPanel(AVREditorFloatingUI * Panel,UVREditorInteractor * Interactor,const bool bShouldShow,const bool bSpawnInFront=false,const bool bDragFromOpen=false,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145069)

<a id="sym-1145634"></a>

## UVREditorUISystem::IsShowingRadialMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 149 · prototype

```
bool UVREditorUISystem::IsShowingRadialMenu(const UVREditorInteractor * Interactor) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145070)

Комментарий исходника

```
Returns true if the radial menu is visible on this hand
```

<a id="sym-1145635"></a>

## UVREditorUISystem::TryToSpawnRadialMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 152 · prototype

```
void UVREditorUISystem::TryToSpawnRadialMenu(UVREditorInteractor * Interactor,const bool bForceRefresh,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145071)

Комментарий исходника

```
Tries to spawn the radial menu (if the specified hand isn't doing anything else)
```

<a id="sym-1145636"></a>

## UVREditorUISystem::HideRadialMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 155 · prototype

```
void UVREditorUISystem::HideRadialMenu(const bool bPlaySound=true,const bool bAllowFading=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145072)

Комментарий исходника

```
Hides the radial menu if the specified hand is showing it
```

<a id="sym-1145637"></a>

## UVREditorUISystem::StartDraggingDockUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 158 · prototype

```
void UVREditorUISystem::StartDraggingDockUI(class AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145075)

Комментарий исходника

```
Start dragging a dock window on the hand
```

<a id="sym-1145638"></a>

## UVREditorUISystem::MakeDockableUITransformOnLaser

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 161 · prototype

```
FTransform UVREditorUISystem::MakeDockableUITransformOnLaser(AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145073)

Комментарий исходника

```
Makes up a transform for a dockable UI when dragging it with a laser at the specified distance from the laser origin
```

<a id="sym-1145639"></a>

## UVREditorUISystem::MakeDockableUITransform

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 164 · prototype

```
FTransform UVREditorUISystem::MakeDockableUITransform(AVREditorDockableWindow * InitDraggingDockUI,UVREditorInteractor * Interactor,const float DockSelectDistance)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145074)

Комментарий исходника

```
Makes up a transform for a dockable UI when dragging it that includes the original offset from the laser's impact point
```

<a id="sym-1145640"></a>

## UVREditorUISystem::GetDraggingDockUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 167 · prototype

```
class:AVREditorDockableWindow * UVREditorUISystem::GetDraggingDockUI() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145076)

Комментарий исходника

```
Returns the current dragged dock window, nullptr if none
```

<a id="sym-1145641"></a>

## UVREditorUISystem::StopDraggingDockUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 170 · prototype

```
void UVREditorUISystem::StopDraggingDockUI(UVREditorInteractor * VREditorInteractor,const bool bPlaySound=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145077)

Комментарий исходника

```
Resets all values to stop dragging the current dock window
```

<a id="sym-1145642"></a>

## UVREditorUISystem::IsDraggingDockUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 173 · prototype

```
bool UVREditorUISystem::IsDraggingDockUI()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145078)

Комментарий исходника

```
Are we currently dragging a dock window
```

<a id="sym-1145643"></a>

## UVREditorUISystem::IsInteractorDraggingDockUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 175 · prototype

```
bool UVREditorUISystem::IsInteractorDraggingDockUI(const UVREditorInteractor * Interactor) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145079)

<a id="sym-1145644"></a>

## UVREditorUISystem::IsDraggingPanelFromOpen

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 178 · prototype

```
bool UVREditorUISystem::IsDraggingPanelFromOpen() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145080)

Комментарий исходника

```
If a panel was opened and dragged with the UI interactor
```

<a id="sym-1145645"></a>

## UVREditorUISystem::TogglePanelsVisibility

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 181 · prototype

```
void UVREditorUISystem::TogglePanelsVisibility()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145081)

Комментарий исходника

```
Hides and unhides all the editor UI panels
```

<a id="sym-1145646"></a>

## UVREditorUISystem::GetMaxDockWindowSize

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 184 · prototype

```
float UVREditorUISystem::GetMaxDockWindowSize() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145082)

Комментарий исходника

```
Get the maximum dock window size
```

<a id="sym-1145647"></a>

## UVREditorUISystem::GetMinDockWindowSize

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 187 · prototype

```
float UVREditorUISystem::GetMinDockWindowSize() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145083)

Комментарий исходника

```
Get the minimum dock window size
```

<a id="sym-1145648"></a>

## UVREditorUISystem::TogglePanelVisibility

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 190 · prototype

```
void UVREditorUISystem::TogglePanelVisibility(const VREditorPanelID & InPanelID)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145088)

Комментарий исходника

```
Toggles the visibility of the panel, if the panel is in room space it will be hidden and docked to nothing
```

<a id="sym-1145649"></a>

## UVREditorUISystem::GetRadialMenuFloatingUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 193 · prototype

```
class:AVREditorRadialFloatingUI * UVREditorUISystem::GetRadialMenuFloatingUI() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145111)

Комментарий исходника

```
Returns the radial widget so other classes, like the interactors, can access its functionality
```

<a id="sym-1145650"></a>

## UVREditorUISystem::FindWidgetOfType

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 200 · prototype

```
const TSharedRef<SWidget> & UVREditorUISystem::FindWidgetOfType(const TSharedRef<SWidget> & Content,FName WidgetType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145098)

Комментарий исходника

```
Finds a widget with a given name inside the Content argument 
@param Content The widget to begin searching in
@param The FName of the widget type to find.
```

<a id="sym-1145651"></a>

## UVREditorUISystem::FindAllWidgetsOfType

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 207 · prototype

```
const bool UVREditorUISystem::FindAllWidgetsOfType(TArray<TSharedRef<SWidget>> & FoundWidgets,const TSharedRef<SWidget> & Content,FName WidgetType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145099)

Комментарий исходника

```
Finds a widget with a given name inside the Content argument
@param Content The widget to begin searching in
@param The FName of the widget type to find.
```

<a id="sym-1145652"></a>

## UVREditorUISystem::UpdateSequencerUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 210 · prototype

```
void UVREditorUISystem::UpdateSequencerUI()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145113)

Комментарий исходника

```
Function to force an update of the Sequencer UI based on a change
```

<a id="sym-1145653"></a>

## UVREditorUISystem::UpdateActorPreviewUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 213 · prototype

```
void UVREditorUISystem::UpdateActorPreviewUI(TSharedRef<SWidget> InWidget,int32 Index,AActor * InActor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145114)

Комментарий исходника

```
Function to force an update of the Actor Preview UI based on a change
```

<a id="sym-1145654"></a>

## UVREditorUISystem::UpdateDetachedActorPreviewUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 216 · prototype

```
void UVREditorUISystem::UpdateDetachedActorPreviewUI(TSharedRef<SWidget> InWidget,int32 Index)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145115)

Комментарий исходника

```
Function to force an update of the Actor Preview UI based on a change when the preview is detached from the actor
```

<a id="sym-1145655"></a>

## UVREditorUISystem::UpdateExternalUMGUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 218 · prototype

```
void UVREditorUISystem::UpdateExternalUMGUI(const struct FVREditorFloatingUICreationContext & CreationContext)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145116)

<a id="sym-1145656"></a>

## UVREditorUISystem::UpdateExternalSlateUI

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 220 · prototype

```
void UVREditorUISystem::UpdateExternalSlateUI(TSharedRef<SWidget> InWidget,FName Name,FVector2D InSize)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145117)

<a id="sym-1145657"></a>

## UVREditorUISystem::TransitionWorld

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 223 · prototype

```
void UVREditorUISystem::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145118)

Комментарий исходника

```
Transition the user widgets to a new world
```

<a id="sym-1145658"></a>

## UVREditorUISystem::GetRadialMenuHandler

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 225 · function

```
UVRRadialMenuHandler * UVREditorUISystem::GetRadialMenuHandler()
```

AST · строки 225–228

```
227 Возвращает RadialMenuHandler
```

<a id="sym-1145659"></a>

## UVREditorUISystem::OnHoverBeginEffect

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 231 · prototype

```
void UVREditorUISystem::OnHoverBeginEffect(UVREditorWidgetComponent * Button)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145100)

Комментарий исходника

```
Called when a laser or simulated mouse hover enters a button
```

<a id="sym-1145660"></a>

## UVREditorUISystem::OnHoverEndEffect

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 233 · prototype

```
void UVREditorUISystem::OnHoverEndEffect(UVREditorWidgetComponent * Button)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145102)

Комментарий исходника

```
Called when a laser or simulated mouse hover leaves a button
```

<a id="sym-1145661"></a>

## UVREditorUISystem::SequencerOpenendFromRadialMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 236 · prototype

```
void UVREditorUISystem::SequencerOpenendFromRadialMenu(const bool bInOpenedFromRadialMenu=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145104)

Комментарий исходника

```
Set if sequencer was opened from the radial menu
```

<a id="sym-1145662"></a>

## UVREditorUISystem::CanScalePanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 239 · prototype

```
bool UVREditorUISystem::CanScalePanel() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145105)

Комментарий исходника

```
If a dockable window can be scaled
```

<a id="sym-1145663"></a>

## UVREditorUISystem::GetUIInteractor

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 242 · prototype

```
class:UVREditorInteractor * UVREditorUISystem::GetUIInteractor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145106)

Комментарий исходника

```
Get the interactor that holds the radial menu
```

<a id="sym-1145664"></a>

## UVREditorUISystem::GetPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 257 · prototype

```
AVREditorFloatingUI * UVREditorUISystem::GetPanel(const VREditorPanelID & InPanelID) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145107)

Комментарий исходника

```
Get UI panel Actor from the passed ID
```

<a id="sym-1145665"></a>

## UVREditorUISystem::OnPreviewInputAction

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 262 · prototype

```
void UVREditorUISystem::OnPreviewInputAction(class FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145059)

Комментарий исходника

```
Called to "preview" an input event to get a first chance at it.
```

<a id="sym-1145666"></a>

## UVREditorUISystem::OnVRAction

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 266 · prototype

```
void UVREditorUISystem::OnVRAction(class FEditorViewportClient & ViewportClient,UViewportInteractor * Interactor,const struct FViewportActionKeyInput & Action,bool & bOutIsInputCaptured,bool & bWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145060)

Комментарий исходника

```
Called when the user presses a button on their motion controller device
```

<a id="sym-1145667"></a>

## UVREditorUISystem::OnVRHoverUpdate

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 270 · prototype

```
void UVREditorUISystem::OnVRHoverUpdate(UViewportInteractor * Interactor,FVector & HoverImpactPoint,bool & bWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145061)

Комментарий исходника

```
Called every frame to update hover state
```

<a id="sym-1145668"></a>

## UVREditorUISystem::CreateUIs

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 273 · prototype

```
void UVREditorUISystem::CreateUIs()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145064)

Комментарий исходника

```
Testing Slate UI
```

<a id="sym-1145669"></a>

## UVREditorUISystem::IsProxyTabSupported

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 276 · prototype

```
void UVREditorUISystem::IsProxyTabSupported(FTabId TabId,bool & bOutIsTabSupported)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145084)

Комментарий исходника

```
Called by proxy tab manager to ask us whether we support the specified tab ID.  bOutIsTabSupported defaults to true.
```

<a id="sym-1145670"></a>

## UVREditorUISystem::OnProxyTabLaunched

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 282 · prototype

```
void UVREditorUISystem::OnProxyTabLaunched(TSharedPtr<SDockTab> NewTab)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145085)

Комментарий исходника

```
Called when the injected proxy tab manager reports a new tab has been launched, 
signaling an asset editor has been launched, but really it could be any major global tab.
```

<a id="sym-1145671"></a>

## UVREditorUISystem::OnAttentionDrawnToTab

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 285 · prototype

```
void UVREditorUISystem::OnAttentionDrawnToTab(TSharedPtr<SDockTab> NewTab)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145086)

Комментарий исходника

```
Called when the injected proxy tab manager reports needing to draw attention to a tab.
```

<a id="sym-1145672"></a>

## UVREditorUISystem::ShowAssetEditor

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 288 · prototype

```
void UVREditorUISystem::ShowAssetEditor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145087)

Комментарий исходника

```
Show the asset editor if it's not currently visible.
```

<a id="sym-1145673"></a>

## UVREditorUISystem::OnAssetEditorOpened

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 291 · prototype

```
void UVREditorUISystem::OnAssetEditorOpened(UObject * Asset)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145065)

Комментарий исходника

```
Called when an asset editor opens an asset while in VR Editor Mode.
```

<a id="sym-1145674"></a>

## UVREditorUISystem::DockableAreaRestored

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 294 · prototype

```
void UVREditorUISystem::DockableAreaRestored()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145089)

Комментарий исходника

```
Can be used when the tab manager is restoring a dockable tab area
```

<a id="sym-1145675"></a>

## UVREditorUISystem::CreateVRColorPicker

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 297 · prototype

```
void UVREditorUISystem::CreateVRColorPicker(const TSharedRef<SColorPicker> & ColorPicker)
```

Комментарий исходника

```
Creates a VR-specific color picker. Gets bound to SColorPicker's creation override delegate
```

<a id="sym-1145676"></a>

## UVREditorUISystem::DestroyVRColorPicker

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 300 · prototype

```
void UVREditorUISystem::DestroyVRColorPicker()
```

Комментарий исходника

```
Hides the VR-specific color picker. Gets bound to SColorPicker's destruction override delegate
```

<a id="sym-1145677"></a>

## UVREditorUISystem::MakeUniformGridMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 303 · prototype

```
void UVREditorUISystem::MakeUniformGridMenu(const TSharedRef<FMultiBox> & MultiBox,const TSharedRef<SMultiBoxWidget> & MultiBoxWidget,int32 Columns)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145090)

Комментарий исходника

```
Makes a uniform grid widget from the menu information contained in a MultiBox and MultiBoxWidget
```

<a id="sym-1145678"></a>

## UVREditorUISystem::MakeRadialBoxMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 305 · prototype

```
void UVREditorUISystem::MakeRadialBoxMenu(const TSharedRef<FMultiBox> & MultiBox,const TSharedRef<SMultiBoxWidget> & MultiBoxWidget,float RadiusRatioOverride,FName ButtonTypeOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145095)

Комментарий исходника

```
Makes a radial box widget from the menu information contained in a MultiBox and MultiBoxWidget
```

<a id="sym-1145679"></a>

## UVREditorUISystem::AddHoverableButton

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 308 · prototype

```
TSharedRef<SWidget> UVREditorUISystem::AddHoverableButton(TSharedRef<SWidget> & BlockWidget,FName ButtonType,TSharedRef<SOverlay> & TestOverlay)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145091)

Комментарий исходника

```
Adds a hoverable button of a given type to an overlay, using menu data from a BlockWidget
```

<a id="sym-1145680"></a>

## UVREditorUISystem::SetButtonFormatting

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 310 · prototype

```
TSharedRef<SWidget> UVREditorUISystem::SetButtonFormatting(TSharedRef<SWidget> & BlockWidget,float WrapSize)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145092)

Комментарий исходника

```
Sets the text wrap size of the text block element nested in a BlockWidget
```

<a id="sym-1145681"></a>

## UVREditorUISystem::BuildRadialMenuWidget

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 313 · prototype

```
void UVREditorUISystem::BuildRadialMenuWidget()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145096)

Комментарий исходника

```
Builds the radial menu Slate widget
```

<a id="sym-1145682"></a>

## UVREditorUISystem::BuildNumPadWidget

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 315 · prototype

```
void UVREditorUISystem::BuildNumPadWidget()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145097)

Комментарий исходника

```
Builds the numpad Slate widget
```

<a id="sym-1145683"></a>

## UVREditorUISystem::SwapRadialMenu

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 317 · prototype

```
void UVREditorUISystem::SwapRadialMenu()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145112)

Комментарий исходника

```
Swaps the content of the radial menu between the radial menu and the numpad
```

<a id="sym-1145684"></a>

## UVREditorUISystem::HandleEditorModeChanged

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 323 · prototype

```
void UVREditorUISystem::HandleEditorModeChanged(const FEditorModeID & EditorModeID,bool IsEnabled)
```

Комментарий исходника

```
Handles being notified when any editor mode changes to see if any VR Editor UI needs to change.
@param Mode The mode that changed.
@param IsEnabled true if the mode is enabled, otherwise false.
```

<a id="sym-1145685"></a>

## UVREditorUISystem::ResetAll

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 326 · prototype

```
void UVREditorUISystem::ResetAll()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145108)

Комментарий исходника

```
Reset function that puts you back in placement mode, closes all UIs, etc.
```

<a id="sym-1145686"></a>

## UVREditorUISystem::CheckForVRDragDrop

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 329 · prototype

```
bool UVREditorUISystem::CheckForVRDragDrop()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145109)

Комментарий исходника

```
The VR Editor UI System's rules for when drag drop should be checked for
```

<a id="sym-1145687"></a>

## UVREditorUISystem::ShouldPreviewPanel

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 332 · prototype

```
bool UVREditorUISystem::ShouldPreviewPanel()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145110)

Комментарий исходника

```
Preview the UI panel's location if spawning with the UI interactor, else spawn immediately
```

<a id="sym-1145688"></a>

## UVREditorUISystem::ToggledDebugMode

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 335 · prototype

```
void UVREditorUISystem::ToggledDebugMode(bool bDebugModeEnabled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145119)

Комментарий исходника

```
When VR Mode debug was toggled.
```

<a id="sym-1145689"></a>

## UVREditorUISystem::OnCloseAssetEditor

Source/Editor/VREditor/Public/UI/VREditorUISystem.h, строка 337 · prototype

```
void UVREditorUISystem::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145120)

<a id="sym-1145690"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 19 · prototype

```
DECLARE_DELEGATE_FourParams(FOnRadialMenuGenerated,FMenuBuilder &,TSharedPtr<FUICommandList>,UVREditorMode *,float &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRadialMenuGenerated,FMenuBuilder &,TSharedPtr<FUICommandList>,UVREditorMode *,float &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1145691"></a>

## UVRRadialMenuHandler::UVRRadialMenuHandler

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 32 · prototype

```
UVRRadialMenuHandler::UVRRadialMenuHandler()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145121)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145692"></a>

## UVRRadialMenuHandler::BuildRadialMenuCommands

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 35 · prototype

```
void UVRRadialMenuHandler::BuildRadialMenuCommands(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145125)

Комментарий исходника

```
Builds the current radial menu
```

<a id="sym-1145693"></a>

## UVRRadialMenuHandler::RegisterMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 38 · prototype

```
void UVRRadialMenuHandler::RegisterMenuGenerator(const FOnRadialMenuGenerated NewMenuGenerator,const bool bShouldAddToStack=true)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145131)

Комментарий исходника

```
Registers a new menu generator and replaces the currently displayed menu if the radial menu is open
```

<a id="sym-1145694"></a>

## UVRRadialMenuHandler::GetCurrentMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 40 · function

```
FOnRadialMenuGenerated UVRRadialMenuHandler::GetCurrentMenuGenerator()
```

AST · строки 40–43

```
42 Возвращает OnRadialMenuGenerated
```

<a id="sym-1145695"></a>

## UVRRadialMenuHandler::GetHomeMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 45 · function

```
FOnRadialMenuGenerated UVRRadialMenuHandler::GetHomeMenuGenerator()
```

AST · строки 45–48

```
47 Возвращает HomeMenu
```

<a id="sym-1145696"></a>

## UVRRadialMenuHandler::BackOutMenu

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 51 · prototype

```
void UVRRadialMenuHandler::BackOutMenu()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145122)

Комментарий исходника

```
Returns to the previous radial menu
```

<a id="sym-1145697"></a>

## UVRRadialMenuHandler::Home

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 54 · prototype

```
void UVRRadialMenuHandler::Home()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145123)

Комментарий исходника

```
Returns to the home menu
```

<a id="sym-1145698"></a>

## UVRRadialMenuHandler::Init

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 56 · prototype

```
void UVRRadialMenuHandler::Init(class UVREditorUISystem * InUISystem)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145124)

<a id="sym-1145699"></a>

## UVRRadialMenuHandler::HomeMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 60 · prototype

```
void UVRRadialMenuHandler::HomeMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145126)

Комментарий исходника

```
Functions to bind to each menu delegate
```

<a id="sym-1145700"></a>

## UVRRadialMenuHandler::SnapMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 62 · prototype

```
void UVRRadialMenuHandler::SnapMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145127)

<a id="sym-1145701"></a>

## UVRRadialMenuHandler::GizmoMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 64 · prototype

```
void UVRRadialMenuHandler::GizmoMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145128)

<a id="sym-1145702"></a>

## UVRRadialMenuHandler::EditMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 66 · prototype

```
void UVRRadialMenuHandler::EditMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145129)

<a id="sym-1145703"></a>

## UVRRadialMenuHandler::SystemMenuGenerator

Source/Editor/VREditor/Public/UI/VRRadialMenuHandler.h, строка 68 · prototype

```
void UVRRadialMenuHandler::SystemMenuGenerator(FMenuBuilder & MenuBuilder,TSharedPtr<FUICommandList> CommandList,UVREditorMode * VRMode,float & RadiusOverride)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145130)

<a id="sym-1145704"></a>

## AVREditorBaseActor::AVREditorBaseActor

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 21 · prototype

```
AVREditorBaseActor::AVREditorBaseActor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145238)

Комментарий исходника

```
Default constructor which sets up safe defaults
```

<a id="sym-1145705"></a>

## AVREditorBaseActor::SetVRMode

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 24 · prototype

```
void AVREditorBaseActor::SetVRMode(class UVREditorMode * InVRMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145239)

Комментарий исходника

```
Sets the owning VR mode
```

<a id="sym-1145706"></a>

## AVREditorBaseActor::TickManually

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 41 · prototype

```
void AVREditorBaseActor::TickManually(float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145240)

Комментарий исходника

```
Called by the UI system to tick this UI every frame.  We can't use AActor::Tick() because this actor can exist in 
the editor's world, which never ticks.
```

<a id="sym-1145707"></a>

## AVREditorBaseActor::SetTransform

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 44 · function

```
void AVREditorBaseActor::SetTransform(const FTransform & Transform)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1145708"></a>

## AVREditorBaseActor::SetRelativeOffset

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 47 · prototype

```
void AVREditorBaseActor::SetRelativeOffset(const FVector & InRelativeOffset)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145241)

Комментарий исходника

```
Sets the relative offset of the UI
```

<a id="sym-1145709"></a>

## AVREditorBaseActor::SetLocalRotation

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 50 · prototype

```
void AVREditorBaseActor::SetLocalRotation(const FRotator & InRelativeRotation)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145242)

Комментарий исходника

```
Sets the local rotation of the UI
```

<a id="sym-1145710"></a>

## AVREditorBaseActor::GetDockedTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 53 · function

```
EDockedTo AVREditorBaseActor::GetDockedTo() const
```

AST · строки 53–56

```
55 Возвращает DockedTo
```

<a id="sym-1145711"></a>

## AVREditorBaseActor::GetPreviouslyDockedTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 59 · function

```
EDockedTo AVREditorBaseActor::GetPreviouslyDockedTo() const
```

AST · строки 59–62

```
61 Возвращает PreviousDockedTo
```

<a id="sym-1145712"></a>

## AVREditorBaseActor::SetDockedTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 65 · prototype

```
void AVREditorBaseActor::SetDockedTo(const EDockedTo NewDockedTo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145243)

Комментарий исходника

```
Sets what this UI is docked to
```

<a id="sym-1145713"></a>

## AVREditorBaseActor::MoveTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 68 · prototype

```
void AVREditorBaseActor::MoveTo(const FTransform & ResultTransform,const float TotalMoveToTime,const EDockedTo ResultDock)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145244)

Комментарий исходника

```
Start moving towards a transform
```

<a id="sym-1145714"></a>

## AVREditorBaseActor::StopMoveTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 71 · prototype

```
void AVREditorBaseActor::StopMoveTo()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145245)

Комментарий исходника

```
Abort moving to transform and move instant to MoveToTransform
```

<a id="sym-1145715"></a>

## AVREditorBaseActor::MakeUITransformLockedToHand

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 74 · prototype

```
FTransform AVREditorBaseActor::MakeUITransformLockedToHand(class UViewportInteractor * Interactor,const bool bOnArm,const FVector & InRelativeOffset,const FRotator & InLocalRotation)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145246)

Комментарий исходника

```
Get a relative transform from the hand
```

<a id="sym-1145716"></a>

## AVREditorBaseActor::UpdateTransformIfDocked

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 79 · prototype

```
void AVREditorBaseActor::UpdateTransformIfDocked()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145247)

Комментарий исходника

```
Called every tick to keep the UI position up to date
```

<a id="sym-1145717"></a>

## AVREditorBaseActor::MakeUITransformLockedToHand

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 82 · prototype

```
FTransform AVREditorBaseActor::MakeUITransformLockedToHand(class UViewportInteractor * Interactor,const bool bOnArm)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145248)

Комментарий исходника

```
Given a hand to lock to, returns a transform to place UI at that hand's location and orientation
```

<a id="sym-1145718"></a>

## AVREditorBaseActor::MakeUITransformLockedToRoom

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 86 · prototype

```
FTransform AVREditorBaseActor::MakeUITransformLockedToRoom()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145249)

Комментарий исходника

```
Create a room transform with the RelativeOffset and LocalRotation
```

<a id="sym-1145719"></a>

## AVREditorBaseActor::TickMoveTo

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 89 · prototype

```
void AVREditorBaseActor::TickMoveTo(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145250)

Комментарий исходника

```
Updates the lerp movement
```

<a id="sym-1145720"></a>

## AVREditorBaseActor::MakeCustomUITransform

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 92 · function

```
FTransform AVREditorBaseActor::MakeCustomUITransform()
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FTransform()
```

<a id="sym-1145721"></a>

## AVREditorBaseActor::UpdateFadingState

Source/Editor/VREditor/Public/VREditorBaseActor.h, строка 95 · function

```
void AVREditorBaseActor::UpdateFadingState(const float DeltaTime)
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1145722"></a>

## UVREditorInteractor::UVREditorInteractor

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 54 · prototype

```
UE_API UVREditorInteractor::UVREditorInteractor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145264)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145723"></a>

## UVREditorInteractor::GetVRMode

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 57 · function

```
class:UVREditorMode & UVREditorInteractor::GetVRMode()
```

Границы Ctags · строки 57–60

```
59 Возвращает *VRMode
```

<a id="sym-1145724"></a>

## UVREditorInteractor::GetVRMode

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 63 · function

```
const class UVREditorMode & UVREditorInteractor::GetVRMode() const
```

Границы Ctags · строки 63–66

```
65 Возвращает *VRMode
```

<a id="sym-1145725"></a>

## UVREditorInteractor::GetKeyToActionMap

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 69 · function

```
const TMap<FKey,FViewportActionKeyInput> & UVREditorInteractor::GetKeyToActionMap() const
```

Границы Ctags · строки 69–72

```
71 Возвращает KeyToActionMap
```

<a id="sym-1145726"></a>

## UVREditorInteractor::GetKnownActionMappings

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 74 · prototype

```
UE_API TMap<FViewportActionKeyInput,TArray<FKey>> UVREditorInteractor::GetKnownActionMappings(EControllerHand InHand=EControllerHand::AnyHand,FName InHMDDeviceType=NAME_None) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145265)

<a id="sym-1145727"></a>

## UVREditorInteractor::Init

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 78 · prototype

```
UE_API void UVREditorInteractor::Init(class UVREditorMode * InVRMode)
```

Явное объявление · строки 78–78

```
78 Событие UVREditorInteractor::Init допускает переопределение в Blueprint. Нативная точка реализации — Init_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1146.md#sym-1145266)

<a id="sym-1145728"></a>

## UVREditorInteractor::SetupComponent

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 82 · prototype

```
UE_API void UVREditorInteractor::SetupComponent(AActor * OwningActor)
```

Явное объявление · строки 82–82

```
82 Событие UVREditorInteractor::SetupComponent допускает переопределение в Blueprint. Нативная точка реализации — SetupComponent_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1146.md#sym-1145267)

<a id="sym-1145729"></a>

## UVREditorInteractor::Shutdown_Implementation

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 86 · prototype

```
UE_API void UVREditorInteractor::Shutdown_Implementation()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145271)

Комментарий исходника

```
ViewportInteractorInterface overrides
```

<a id="sym-1145730"></a>

## UVREditorInteractor::Tick_Implementation

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 87 · prototype

```
UE_API void UVREditorInteractor::Tick_Implementation(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145276)

<a id="sym-1145731"></a>

## UVREditorInteractor::CalculateDragRay

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 88 · prototype

```
UE_API void UVREditorInteractor::CalculateDragRay(double & InOutDragRayLength,double & InOutDragRayVelocity)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145278)

<a id="sym-1145732"></a>

## UVREditorInteractor::GetHMDDeviceType

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 92 · prototype

```
UE_API FName UVREditorInteractor::GetHMDDeviceType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145277)

Комментарий исходника

```
@return Returns the type of HMD we're dealing with
```

<a id="sym-1145733"></a>

## UVREditorInteractor::GetHitResultFromLaserPointer

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 94 · prototype

```
UE_API FHitResult UVREditorInteractor::GetHitResultFromLaserPointer(TArray<AActor * > * OptionalListOfIgnoredActors=nullptr,const EHitResultGizmoFilterMode GizmoFilerMode=EHitResultGizmoFilterMode::All,TArray<UClass * > * ObjectsInFrontOfGizmo=nullptr,const bool bEvenIfBlocked=false,const float LaserLengthOverride=0.0f)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145279)

<a id="sym-1145734"></a>

## UVREditorInteractor::ResetHoverState

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 96 · prototype

```
UE_API void UVREditorInteractor::ResetHoverState()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145290)

<a id="sym-1145735"></a>

## UVREditorInteractor::IsModifierPressed

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 97 · prototype

```
UE_API bool UVREditorInteractor::IsModifierPressed() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145326)

<a id="sym-1145736"></a>

## UVREditorInteractor::PreviewInputKey

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 98 · prototype

```
UE_API void UVREditorInteractor::PreviewInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145280)

<a id="sym-1145737"></a>

## UVREditorInteractor::HandleInputKey

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 99 · prototype

```
UE_API void UVREditorInteractor::HandleInputKey(class FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const EInputEvent Event,bool & bOutWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145281)

<a id="sym-1145738"></a>

## UVREditorInteractor::GetTransformAndForwardVector

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 100 · prototype

```
UE_API bool UVREditorInteractor::GetTransformAndForwardVector(FTransform & OutHandTransform,FVector & OutForwardVector) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145298)

<a id="sym-1145739"></a>

## UVREditorInteractor::HandleInputAxis

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 101 · prototype

```
UE_API void UVREditorInteractor::HandleInputAxis(FEditorViewportClient & ViewportClient,FViewportActionKeyInput & Action,const FKey Key,const float Delta,const float DeltaTime,bool & bOutWasHandled)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145282)

<a id="sym-1145740"></a>

## UVREditorInteractor::ToggleSequencerScrubbingMode

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 104 · prototype

```
UE_API void UVREditorInteractor::ToggleSequencerScrubbingMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145285)

Комментарий исходника

```
Toggles whether or not this controller is being used to scrub sequencer
```

<a id="sym-1145741"></a>

## UVREditorInteractor::IsScrubbingSequencer

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 107 · prototype

```
UE_API bool UVREditorInteractor::IsScrubbingSequencer() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145286)

Комментарий исходника

```
Returns whether or not this controller is being used to scrub sequencer
```

<a id="sym-1145742"></a>

## UVREditorInteractor::GetMotionControllerComponent

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 111 · prototype

```
UE_API class UMotionControllerComponent * UVREditorInteractor::GetMotionControllerComponent() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145287)

Комментарий исходника

```
Get the motioncontroller component of this interactor
```

<a id="sym-1145743"></a>

## UVREditorInteractor::SetControllerHandSide

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 116 · prototype

```
UE_API void UVREditorInteractor::SetControllerHandSide(const FName InControllerHandSide)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145288)

Комментарий исходника

```
Sets the EControllerHand for this motioncontroller
```

<a id="sym-1145744"></a>

## UVREditorInteractor::GetControllerHandSide

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 120 · prototype

```
UE_API FName UVREditorInteractor::GetControllerHandSide() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145289)

Комментарий исходника

```
Sets the EControllerHand for this motioncontroller
```

<a id="sym-1145745"></a>

## UVREditorInteractor::GetSlideDelta

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 124 · prototype

```
UE_API float UVREditorInteractor::GetSlideDelta() const
```

Явное объявление · строки 124–124

```
124 Событие UVREditorInteractor::GetSlideDelta допускает переопределение в Blueprint. Нативная точка реализации — GetSlideDelta_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1146.md#sym-1145291)

<a id="sym-1145746"></a>

## UVREditorInteractor::PlayHapticEffect

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 127 · prototype

```
UE_API void UVREditorInteractor::PlayHapticEffect(const float Strength)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145292)

Комментарий исходника

```
Starts haptic feedback for physical motion controller
```

<a id="sym-1145747"></a>

## UVREditorInteractor::SetForceShowLaser

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 131 · prototype

```
UE_API void UVREditorInteractor::SetForceShowLaser(const bool bInForceShow)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145293)

Комментарий исходника

```
Set if we want to force to show the laser
```

<a id="sym-1145748"></a>

## UVREditorInteractor::IsCarrying

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 134 · prototype

```
UE_API bool UVREditorInteractor::IsCarrying() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145294)

Комментарий исходника

```
Tells us if thie interator is carrying a "carryable" actor, like a camera, which matches the interactor motions instead of using manipulators.
```

<a id="sym-1145749"></a>

## UVREditorInteractor::GetTrackpadSlideDelta

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 145 · prototype

```
UE_API float UVREditorInteractor::GetTrackpadSlideDelta(const bool Axis=1) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145295)

Комментарий исходника

```
Gets the trackpad delta of the axis passed.

@param Axis	The axis of which we want the slide delta. 0 is X axis and 1 is Y axis.Default is axis Y
```

<a id="sym-1145750"></a>

## UVREditorInteractor::ResetTrackpad

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 148 · prototype

```
UE_API void UVREditorInteractor::ResetTrackpad()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145310)

Комментарий исходника

```
Resets all the trackpad related values to default.
```

<a id="sym-1145751"></a>

## UVREditorInteractor::IsTouchingTrackpad

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 152 · prototype

```
UE_API bool UVREditorInteractor::IsTouchingTrackpad() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145311)

Комментарий исходника

```
Check if the touchpad is currently touched
```

<a id="sym-1145752"></a>

## UVREditorInteractor::GetTrackpadPosition

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 156 · prototype

```
UE_API FVector2D UVREditorInteractor::GetTrackpadPosition() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145312)

Комментарий исходника

```
Get the current position of the trackpad or analog stick
```

<a id="sym-1145753"></a>

## UVREditorInteractor::GetLastTrackpadPosition

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 160 · prototype

```
UE_API FVector2D UVREditorInteractor::GetLastTrackpadPosition() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145313)

Комментарий исходника

```
Get the last position of the trackpad or analog stick
```

<a id="sym-1145754"></a>

## UVREditorInteractor::IsTrackpadPositionValid

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 163 · prototype

```
UE_API bool UVREditorInteractor::IsTrackpadPositionValid(const int32 AxisIndex) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145314)

Комментарий исходника

```
If the trackpad values are valid
```

<a id="sym-1145755"></a>

## UVREditorInteractor::GetLastTrackpadPositionUpdateTime

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 166 · prototype

```
UE_API FTimespan & UVREditorInteractor::GetLastTrackpadPositionUpdateTime()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145315)

Комментарий исходника

```
Get when the last time the trackpad position was updated
```

<a id="sym-1145756"></a>

## UVREditorInteractor::GetLastActiveTrackpadUpdateTime

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 169 · prototype

```
UE_API FTimespan & UVREditorInteractor::GetLastActiveTrackpadUpdateTime()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145316)

Комментарий исходника

```
Get when the last time the trackpad position was updated
```

<a id="sym-1145757"></a>

## UVREditorInteractor::GetLaserStart

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 176 · prototype

```
UE_API const FVector & UVREditorInteractor::GetLaserStart() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145317)

Комментарий исходника

```

Getters and setters
```

<a id="sym-1145758"></a>

## UVREditorInteractor::GetLaserEnd

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 179 · prototype

```
UE_API const FVector & UVREditorInteractor::GetLaserEnd() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145318)

<a id="sym-1145759"></a>

## UVREditorInteractor::SetForceLaserColor

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 183 · prototype

```
UE_API void UVREditorInteractor::SetForceLaserColor(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145319)

Комментарий исходника

```
Next frame this will be used as color for the laser
```

<a id="sym-1145760"></a>

## UVREditorInteractor::GetTeleportActor

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 186 · prototype

```
UE_API AVREditorTeleporter * UVREditorInteractor::GetTeleportActor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145320)

<a id="sym-1145761"></a>

## UVREditorInteractor::GetControllerSide

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 190 · prototype

```
UE_API EControllerHand UVREditorInteractor::GetControllerSide() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145272)

Комментарий исходника

```
Get the side of the controller
```

<a id="sym-1145762"></a>

## UVREditorInteractor::GetControllerType

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 194 · prototype

```
UE_API EControllerType UVREditorInteractor::GetControllerType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145273)

Комментарий исходника

```
Returns what controller type this is for asymmetric control schemes
```

<a id="sym-1145763"></a>

## UVREditorInteractor::SetControllerType

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 198 · prototype

```
UE_API void UVREditorInteractor::SetControllerType(const EControllerType InControllerType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145274)

Комментарий исходника

```
Set what controller type this is for asymmetric control schemes
```

<a id="sym-1145764"></a>

## UVREditorInteractor::TryOverrideControllerType

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 207 · prototype

```
UE_API bool UVREditorInteractor::TryOverrideControllerType(const EControllerType InControllerType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145275)

Комментарий исходника

```
Temporary set what controller type this is for asymmetric control schemes.
You can't override the controller type when there's already an override.
Remove the temporary controller type with EControllerType::Unknown
@return true if the controller type was changed
```

<a id="sym-1145765"></a>

## UVREditorInteractor::IsHoveringOverUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 211 · prototype

```
UE_API bool UVREditorInteractor::IsHoveringOverUI() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145321)

Комментарий исходника

```
Gets if this interactor is hovering over UI
```

<a id="sym-1145766"></a>

## UVREditorInteractor::SetHasUIOnForearm

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 214 · prototype

```
UE_API void UVREditorInteractor::SetHasUIOnForearm(const bool bInHasUIOnForearm)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145322)

Комментарий исходника

```
Sets if the quick menu is on this interactor
```

<a id="sym-1145767"></a>

## UVREditorInteractor::HasUIOnForearm

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 217 · prototype

```
UE_API bool UVREditorInteractor::HasUIOnForearm() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145323)

Комментарий исходника

```
Check if the quick menu is on this interactor
```

<a id="sym-1145768"></a>

## UVREditorInteractor::GetLastHoveredWidgetComponent

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 220 · prototype

```
UE_API UWidgetComponent * UVREditorInteractor::GetLastHoveredWidgetComponent() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145324)

Комментарий исходника

```
Gets the current hovered widget component if any
```

<a id="sym-1145769"></a>

## UVREditorInteractor::SetLastHoveredWidgetComponent

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 223 · prototype

```
UE_API void UVREditorInteractor::SetLastHoveredWidgetComponent(UWidgetComponent * NewHoveringOverWidgetComponent)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145325)

Комментарий исходника

```
Sets the current hovered widget component
```

<a id="sym-1145770"></a>

## UVREditorInteractor::SetIsClickingOnUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 226 · prototype

```
UE_API void UVREditorInteractor::SetIsClickingOnUI(const bool bInIsClickingOnUI)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145327)

Комментарий исходника

```
Sets if the interactor is clicking on any UI
```

<a id="sym-1145771"></a>

## UVREditorInteractor::IsClickingOnUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 230 · prototype

```
UE_API bool UVREditorInteractor::IsClickingOnUI() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145328)

Комментарий исходника

```
Gets if the interactor is clicking on any UI
```

<a id="sym-1145772"></a>

## UVREditorInteractor::SetIsHoveringOverUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 233 · prototype

```
UE_API void UVREditorInteractor::SetIsHoveringOverUI(const bool bInIsHoveringOverUI)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145329)

Комментарий исходника

```
Sets if the interactor is hovering over any UI
```

<a id="sym-1145773"></a>

## UVREditorInteractor::SetIsRightClickingOnUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 236 · prototype

```
UE_API void UVREditorInteractor::SetIsRightClickingOnUI(const bool bInIsRightClickingOnUI)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145330)

Комментарий исходника

```
Sets if the interactor is right  hover over any UI
```

<a id="sym-1145774"></a>

## UVREditorInteractor::IsRightClickingOnUI

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 239 · prototype

```
UE_API bool UVREditorInteractor::IsRightClickingOnUI() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145331)

Комментарий исходника

```
Gets if the interactor is right clicking on UI
```

<a id="sym-1145775"></a>

## UVREditorInteractor::SetLastUIPressTime

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 242 · prototype

```
UE_API void UVREditorInteractor::SetLastUIPressTime(const double InLastUIPressTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145332)

Комментарий исходника

```
Sets the time the interactor last pressed on UI
```

<a id="sym-1145776"></a>

## UVREditorInteractor::GetLastUIPressTime

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 245 · prototype

```
UE_API double UVREditorInteractor::GetLastUIPressTime() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145333)

Комментарий исходника

```
Gets last time the interactor pressed on UI
```

<a id="sym-1145777"></a>

## UVREditorInteractor::SetUIScrollVelocity

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 248 · prototype

```
UE_API void UVREditorInteractor::SetUIScrollVelocity(const float InUIScrollVelocity)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145334)

Комментарий исходника

```
Sets the UI scroll velocity
```

<a id="sym-1145778"></a>

## UVREditorInteractor::GetUIScrollVelocity

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 251 · prototype

```
UE_API float UVREditorInteractor::GetUIScrollVelocity() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145335)

Комментарий исходника

```
Gets the UI scroll velocity
```

<a id="sym-1145779"></a>

## UVREditorInteractor::GetSelectAndMoveTriggerValue

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 255 · prototype

```
UE_API float UVREditorInteractor::GetSelectAndMoveTriggerValue() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145336)

Комментарий исходника

```
Gets the trigger value
```

<a id="sym-1145780"></a>

## UVREditorInteractor::GetIsLaserBlocked

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 258 · prototype

```
UE_API bool UVREditorInteractor::GetIsLaserBlocked() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145309)

Комментарий исходника

```
ViewportInteractor overrides, checks if the laser is blocked by UI
```

<a id="sym-1145781"></a>

## UVREditorInteractor::ReplaceHandMeshComponent

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 262 · prototype

```
UE_API void UVREditorInteractor::ReplaceHandMeshComponent(UStaticMesh * NewMesh,FVector MeshScale=FVector (1.f,1.f,1.f))
```

[Разбор связанной реализации](symbols-1146.md#sym-1145268)

Комментарий исходника

```
Replace the default VR controller mesh with a custom one.
```

<a id="sym-1145782"></a>

## UVREditorInteractor::IsActionKeyPressed

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 264 · prototype

```
UE_API bool UVREditorInteractor::IsActionKeyPressed(FName ActionName) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145296)

<a id="sym-1145783"></a>

## UVREditorInteractor::PollInput

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 269 · prototype

```
UE_API void UVREditorInteractor::PollInput()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145297)

Комментарий исходника

```
Polls input for the motion controllers transforms
```

<a id="sym-1145784"></a>

## UVREditorInteractor::UpdateHandMeshRelativeTransform

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 292 · prototype

```
UE_API void UVREditorInteractor::UpdateHandMeshRelativeTransform()
```

Явное объявление · строки 292–292

```
292 Событие UVREditorInteractor::UpdateHandMeshRelativeTransform допускает переопределение в Blueprint. Нативная точка реализации — UpdateHandMeshRelativeTransform_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1146.md#sym-1145270)

<a id="sym-1145785"></a>

## UVREditorInteractor::ApplyButtonPressColors

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 361 · prototype

```
UE_API void UVREditorInteractor::ApplyButtonPressColors(const FViewportActionKeyInput & Action)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145299)

Комментарий исходника

```
Changes the color of the buttons on the handmesh
```

<a id="sym-1145786"></a>

## UVREditorInteractor::SetMotionControllerButtonPressedVisuals

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 364 · prototype

```
UE_API void UVREditorInteractor::SetMotionControllerButtonPressedVisuals(const EInputEvent Event,const FName & ParameterName,const float PressStrength)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145300)

Комментарий исходника

```
Set the visuals for a button on the motion controller
```

<a id="sym-1145787"></a>

## UVREditorInteractor::ShowHelpForHand

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 367 · prototype

```
UE_API void UVREditorInteractor::ShowHelpForHand(const bool bShowIt)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145301)

Комментарий исходника

```
Pops up some help text labels for the controller in the specified hand, or hides it, if requested
```

<a id="sym-1145788"></a>

## UVREditorInteractor::UpdateHelpLabels

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 370 · prototype

```
UE_API void UVREditorInteractor::UpdateHelpLabels()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145302)

Комментарий исходника

```
Called every frame to update the position of any floating help labels
```

<a id="sym-1145789"></a>

## UVREditorInteractor::FindMeshSocketForKey

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 373 · prototype

```
UE_API UStaticMeshSocket * UVREditorInteractor::FindMeshSocketForKey(UStaticMesh * StaticMesh,const FKey Key)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145303)

Комментарий исходника

```
Given a mesh and a key name, tries to find a socket on the mesh that matches a supported key
```

<a id="sym-1145790"></a>

## UVREditorInteractor::UpdateSplineLaser

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 376 · prototype

```
UE_API void UVREditorInteractor::UpdateSplineLaser(const FVector & InStartLocation,const FVector & InEndLocation,const FVector & InForward)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145304)

Комментарий исходника

```
Updates all the segments of the curved laser
```

<a id="sym-1145791"></a>

## UVREditorInteractor::SetLaserVisibility

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 379 · prototype

```
UE_API void UVREditorInteractor::SetLaserVisibility(const bool bVisible)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145305)

Комментарий исходника

```
Sets the visibility on all curved laser segments
```

<a id="sym-1145792"></a>

## UVREditorInteractor::SetLaserVisuals

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 382 · prototype

```
UE_API void UVREditorInteractor::SetLaserVisuals(const FLinearColor & NewColor,const float CrawlFade,const float CrawlSpeed)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145306)

Комментарий исходника

```
Sets the visuals of the LaserPointer
```

<a id="sym-1145793"></a>

## UVREditorInteractor::UpdateRadialMenuInput

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 385 · prototype

```
UE_API void UVREditorInteractor::UpdateRadialMenuInput(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145307)

Комментарий исходника

```
Updates the radial menu
```

<a id="sym-1145794"></a>

## UVREditorInteractor::SetHandMeshComponentProperties

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 388 · prototype

```
UE_API void UVREditorInteractor::SetHandMeshComponentProperties()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145269)

Комментарий исходника

```
Initialize shared HandMeshComponent settings
```

<a id="sym-1145795"></a>

## UVREditorInteractor::UndoRedoFromSwipe

Source/Editor/VREditor/Public/VREditorInteractor.h, строка 391 · prototype

```
UE_API void UVREditorInteractor::UndoRedoFromSwipe(const ETouchSwipeDirection InSwipeDirection)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145308)

Комментарий исходника

```
Start undo or redo from swipe for the Vive
```

<a id="sym-1145796"></a>

## UVREditorMode::UVREditorMode

Source/Editor/VREditor/Public/VREditorMode.h, строка 66 · prototype

```
UE_API UVREditorMode::UVREditorMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145337)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145797"></a>

## UVREditorMode::SetHMDDeviceTypeOverride

Source/Editor/VREditor/Public/VREditorMode.h, строка 69 · prototype

```
UE_API void UVREditorMode::SetHMDDeviceTypeOverride(FName InOverrideType)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145338)

Комментарий исходника

```
Overrides the HMD device type, which is otherwise derived from the XR system name.
```

<a id="sym-1145798"></a>

## UVREditorMode::Init

Source/Editor/VREditor/Public/VREditorMode.h, строка 74 · prototype

```
UE_API void UVREditorMode::Init()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145339)

Комментарий исходника

```
Initialize the VREditor
```

<a id="sym-1145799"></a>

## UVREditorMode::Shutdown

Source/Editor/VREditor/Public/VREditorMode.h, строка 77 · prototype

```
UE_API void UVREditorMode::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145340)

Комментарий исходника

```
Shutdown the VREditor
```

<a id="sym-1145800"></a>

## UVREditorMode::TransitionWorld

Source/Editor/VREditor/Public/VREditorMode.h, строка 80 · prototype

```
UE_API void UVREditorMode::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145380)

<a id="sym-1145801"></a>

## UVREditorMode::NeedsSyntheticDpad

Source/Editor/VREditor/Public/VREditorMode.h, строка 85 · function

```
bool UVREditorMode::NeedsSyntheticDpad()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1145802"></a>

## UVREditorMode::ShouldDisplayExperimentalWarningOnEntry

Source/Editor/VREditor/Public/VREditorMode.h, строка 91 · function

```
bool UVREditorMode::ShouldDisplayExperimentalWarningOnEntry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1145803"></a>

## UVREditorMode::Enter

Source/Editor/VREditor/Public/VREditorMode.h, строка 94 · prototype

```
UE_API void UVREditorMode::Enter()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145342)

Комментарий исходника

```
When the user actually enters the VR Editor mode
```

<a id="sym-1145804"></a>

## UVREditorMode::Exit

Source/Editor/VREditor/Public/VREditorMode.h, строка 97 · prototype

```
UE_API void UVREditorMode::Exit(bool bShouldDisableStereo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145347)

Комментарий исходника

```
When the user leaves the VR Editor mode
```

<a id="sym-1145805"></a>

## UVREditorMode::PreTick

Source/Editor/VREditor/Public/VREditorMode.h, строка 100 · prototype

```
UE_API void UVREditorMode::PreTick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145351)

Комментарий исходника

```
Tick before the ViewportWorldInteraction is ticked
```

<a id="sym-1145806"></a>

## UVREditorMode::PostTick

Source/Editor/VREditor/Public/VREditorMode.h, строка 103 · prototype

```
UE_API void UVREditorMode::PostTick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145352)

Комментарий исходника

```
Tick after the ViewportWorldInteraction is ticked
```

<a id="sym-1145807"></a>

## UVREditorMode::WantsToExitMode

Source/Editor/VREditor/Public/VREditorMode.h, строка 106 · function

```
bool UVREditorMode::WantsToExitMode() const
```

AST · строки 106–109

```
108 Возвращает bWantsToExitMode
```

<a id="sym-1145808"></a>

## UVREditorMode::AllocateInteractors

Source/Editor/VREditor/Public/VREditorMode.h, строка 111 · prototype

```
UE_API void UVREditorMode::AllocateInteractors()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145341)

<a id="sym-1145809"></a>

## UVREditorMode::StartExitingVRMode

Source/Editor/VREditor/Public/VREditorMode.h, строка 114 · prototype

```
UE_API void UVREditorMode::StartExitingVRMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145349)

Комментарий исходника

```
Call this to start exiting VR mode
```

<a id="sym-1145810"></a>

## UVREditorMode::GetLaserForHand

Source/Editor/VREditor/Public/VREditorMode.h, строка 116 · prototype

```
UE_API bool UVREditorMode::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145353)

<a id="sym-1145811"></a>

## UVREditorMode::GetRoomTransform

Source/Editor/VREditor/Public/VREditorMode.h, строка 120 · prototype

```
UE_API FTransform UVREditorMode::GetRoomTransform() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145354)

Комментарий исходника

```
Gets the world space transform of the calibrated VR room origin.  When using a seated VR device, this will feel like the
camera's world transform (before any HMD positional or rotation adjustments are applied.)
```

<a id="sym-1145812"></a>

## UVREditorMode::SetRoomTransform

Source/Editor/VREditor/Public/VREditorMode.h, строка 123 · prototype

```
UE_API void UVREditorMode::SetRoomTransform(const FTransform & NewRoomTransform)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145355)

Комментарий исходника

```
Sets a new transform for the room, in world space.  This is basically setting the editor's camera transform for the viewport
```

<a id="sym-1145813"></a>

## UVREditorMode::GetRoomSpaceHeadTransform

Source/Editor/VREditor/Public/VREditorMode.h, строка 126 · prototype

```
UE_API FTransform UVREditorMode::GetRoomSpaceHeadTransform() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145356)

Комментарий исходника

```
Gets the transform of the user's HMD in room space
```

<a id="sym-1145814"></a>

## UVREditorMode::GetHeadTransform

Source/Editor/VREditor/Public/VREditorMode.h, строка 133 · prototype

```
UE_API FTransform UVREditorMode::GetHeadTransform() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145357)

Комментарий исходника

```
Gets the world space transform of the HMD (head)

@return	World space space HMD transform
```

<a id="sym-1145815"></a>

## UVREditorMode::GetWorldInteraction

Source/Editor/VREditor/Public/VREditorMode.h, строка 136 · prototype

```
UE_API const class UViewportWorldInteraction & UVREditorMode::GetWorldInteraction() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145358)

Комментарий исходника

```
Gets access to the world interaction system (const)
```

<a id="sym-1145816"></a>

## UVREditorMode::GetWorldInteraction

Source/Editor/VREditor/Public/VREditorMode.h, строка 139 · prototype

```
UE_API class UViewportWorldInteraction & UVREditorMode::GetWorldInteraction()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145359)

Комментарий исходника

```
Gets access to the world interaction system
```

<a id="sym-1145817"></a>

## UVREditorMode::IsFullyInitialized

Source/Editor/VREditor/Public/VREditorMode.h, строка 142 · prototype

```
UE_API bool UVREditorMode::IsFullyInitialized() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145360)

Комментарий исходника

```
If the mode was completely initialized
```

<a id="sym-1145818"></a>

## UVREditorMode::DECLARE_EVENT_OneParam

Source/Editor/VREditor/Public/VREditorMode.h, строка 145 · prototype

```
UVREditorMode::DECLARE_EVENT_OneParam(UVREditorMode,FOnVRTickHandle,const float)
```

Явное объявление · строки 145–145

```
Объявляет событие. Аргументы объявления — (UVREditorMode,FOnVRTickHandle,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1145819"></a>

## UVREditorMode::OnTickHandle

Source/Editor/VREditor/Public/VREditorMode.h, строка 146 · function

```
FOnVRTickHandle & UVREditorMode::OnTickHandle()
```

Границы Ctags · строки 146–149

```
148 Возвращает TickHandle
```

<a id="sym-1145820"></a>

## UVREditorMode::GetMotionControllerID

Source/Editor/VREditor/Public/VREditorMode.h, строка 152 · function

```
int32 UVREditorMode::GetMotionControllerID() const
```

AST · строки 152–155

```
154 Возвращает MotionControllerID
```

<a id="sym-1145821"></a>

## UVREditorMode::IsFlashlightOn

Source/Editor/VREditor/Public/VREditorMode.h, строка 158 · function

```
bool UVREditorMode::IsFlashlightOn() const
```

AST · строки 158–161

```
160 Возвращает bIsFlashlightOn
```

<a id="sym-1145822"></a>

## UVREditorMode::GetTimeSinceModeEntered

Source/Editor/VREditor/Public/VREditorMode.h, строка 164 · function

```
FTimespan UVREditorMode::GetTimeSinceModeEntered() const
```

AST · строки 164–167

```
166 Возвращает FTimespan::FromSeconds( FApp::GetCurrentTime() ) - AppTimeModeEntered
```

<a id="sym-1145823"></a>

## UVREditorMode::OvershootEaseOut

Source/Editor/VREditor/Public/VREditorMode.h, строка 172 · function

```
T UVREditorMode::OvershootEaseOut(T Alpha,const float OvershootAmount=1.0f)
```

AST · строки 172–176

```
174 Операция — Alpha--
175 Возвращает 1.0f - ( ( Alpha * ( ( OvershootAmount + 1 ) * Alpha + OvershootAmount ) + 1 ) - 1.0f )
```

<a id="sym-1145824"></a>

## UVREditorMode::GetUISystem

Source/Editor/VREditor/Public/VREditorMode.h, строка 179 · function

```
const class UVREditorUISystem & UVREditorMode::GetUISystem() const
```

Границы Ctags · строки 179–182

```
181 Возвращает *UISystem
```

<a id="sym-1145825"></a>

## UVREditorMode::GetUISystem

Source/Editor/VREditor/Public/VREditorMode.h, строка 185 · function

```
class:UVREditorUISystem & UVREditorMode::GetUISystem()
```

Границы Ctags · строки 185–188

```
187 Возвращает *UISystem
```

<a id="sym-1145826"></a>

## UVREditorMode::UISystemIsActive

Source/Editor/VREditor/Public/VREditorMode.h, строка 191 · function

```
bool UVREditorMode::UISystemIsActive() const
```

Результат определяет оператор != для левого операнда UISystem и правого операнда nullptr.

AST · строки 191–194

```
193 Возвращает UISystem != nullptr
```

<a id="sym-1145827"></a>

## UVREditorMode::IsShowingRadialMenu

Source/Editor/VREditor/Public/VREditorMode.h, строка 197 · prototype

```
UE_API bool UVREditorMode::IsShowingRadialMenu(const class UVREditorInteractor * Interactor) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145361)

Комментарий исходника

```
Lets other modules know if the radial menu is visible on a given interactor so input should be handled differently
```

<a id="sym-1145828"></a>

## UVREditorMode::SetGameView

Source/Editor/VREditor/Public/VREditorMode.h, строка 201 · prototype

```
UE_API void UVREditorMode::SetGameView(bool bGameView)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145362)

Комментарий исходника

```
Display the scene more closely to how it would appear at runtime (as opposed to edit time).
```

<a id="sym-1145829"></a>

## UVREditorMode::IsInGameView

Source/Editor/VREditor/Public/VREditorMode.h, строка 205 · prototype

```
UE_API bool UVREditorMode::IsInGameView() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145363)

Комментарий исходника

```
Returns whether game view is currently active.
```

<a id="sym-1145830"></a>

## UVREditorMode::GetWorldScaleFactor

Source/Editor/VREditor/Public/VREditorMode.h, строка 209 · prototype

```
UE_API float UVREditorMode::GetWorldScaleFactor() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145364)

Комментарий исходника

```
Gets the world scale factor, which can be multiplied by a scale vector to convert to room space
```

<a id="sym-1145831"></a>

## UVREditorMode::ToggleFlashlight

Source/Editor/VREditor/Public/VREditorMode.h, строка 212 · prototype

```
UE_API void UVREditorMode::ToggleFlashlight(class UVREditorInteractor * Interactor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145365)

Комментарий исходника

```
Spawns a flashlight on the specified hand
```

<a id="sym-1145832"></a>

## UVREditorMode::CycleTransformGizmoHandleType

Source/Editor/VREditor/Public/VREditorMode.h, строка 215 · prototype

```
UE_API void UVREditorMode::CycleTransformGizmoHandleType()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145366)

Комментарий исходника

```
Will update the TransformGizmo Actor with the next Gizmo type
```

<a id="sym-1145833"></a>

## UVREditorMode::GetCurrentGizmoType

Source/Editor/VREditor/Public/VREditorMode.h, строка 218 · prototype

```
UE_API EGizmoHandleTypes UVREditorMode::GetCurrentGizmoType() const
```

Комментарий исходника

```
Gets the current Gizmo handle type
```

<a id="sym-1145834"></a>

## UVREditorMode::GetHMDDeviceType

Source/Editor/VREditor/Public/VREditorMode.h, строка 221 · prototype

```
UE_API FName UVREditorMode::GetHMDDeviceType() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145367)

Комментарий исходника

```
@return Returns the type of HMD we're dealing with
```

<a id="sym-1145835"></a>

## UVREditorMode::IsHandAimingTowardsCapsule

Source/Editor/VREditor/Public/VREditorMode.h, строка 224 · prototype

```
UE_API bool UVREditorMode::IsHandAimingTowardsCapsule(class UViewportInteractor * Interactor,const FTransform & CapsuleTransform,const FVector CapsuleStart,const FVector CapsuleEnd,const float CapsuleRadius,const float MinDistanceToCapsule,const FVector CapsuleFrontDirection,const float MinDotForAimingAtCapsule) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145375)

Комментарий исходника

```
@return Checks to see if the specified interactor is aiming roughly toward the specified capsule
```

<a id="sym-1145836"></a>

## UVREditorMode::GetHandInteractor

Source/Editor/VREditor/Public/VREditorMode.h, строка 227 · prototype

```
UE_API class UVREditorInteractor * UVREditorMode::GetHandInteractor(const EControllerHand ControllerHand) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145376)

Комментарий исходника

```
Gets the hand interactor
```

<a id="sym-1145837"></a>

## UVREditorMode::SnapSelectedActorsToGround

Source/Editor/VREditor/Public/VREditorMode.h, строка 230 · prototype

```
UE_API void UVREditorMode::SnapSelectedActorsToGround()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145377)

Комментарий исходника

```
Snaps the current selected actor to the ground
```

<a id="sym-1145838"></a>

## UVREditorMode::CreateSavedState

Source/Editor/VREditor/Public/VREditorMode.h, строка 241 · function

```
TSharedRef<FBaseSavedEditorState> UVREditorMode::CreateSavedState()
```

AST · строки 241–241

```
241 Возвращает MakeShared<FSavedEditorState>()
```

<a id="sym-1145839"></a>

## UVREditorMode::GetSavedEditorState

Source/Editor/VREditor/Public/VREditorMode.h, строка 244 · prototype

```
UE_API const FSavedEditorState & UVREditorMode::GetSavedEditorState() const
```

Комментарий исходника

```
Gets the saved editor state from entering the mode
```

<a id="sym-1145840"></a>

## UVREditorMode::DECLARE_DELEGATE

Source/Editor/VREditor/Public/VREditorMode.h, строка 246 · prototype

```
UVREditorMode::DECLARE_DELEGATE(FOnVREditingModeExit)
```

Явное объявление · строки 246–246

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVREditingModeExit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1145841"></a>

## UVREditorMode::SaveSequencerSettings

Source/Editor/VREditor/Public/VREditorMode.h, строка 250 · prototype

```
UE_API void UVREditorMode::SaveSequencerSettings(bool bInKeyAllEnabled,EAutoChangeMode InAutoChangeMode,const class USequencerSettings & InSequencerSettings)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145379)

<a id="sym-1145842"></a>

## UVREditorMode::CreateMotionControllerMesh

Source/Editor/VREditor/Public/VREditorMode.h, строка 253 · prototype

```
UE_API UStaticMeshComponent * UVREditorMode::CreateMotionControllerMesh(AActor * OwningActor,USceneComponent * AttachmentToComponent,UStaticMesh * OptionalControllerMesh=nullptr)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145382)

Комментарий исходника

```
Create a static motion controller mesh for the current HMD platform
```

<a id="sym-1145843"></a>

## UVREditorMode::CreateMesh

Source/Editor/VREditor/Public/VREditorMode.h, строка 256 · prototype

```
UE_API UStaticMeshComponent * UVREditorMode::CreateMesh(AActor * OwningActor,const FString & MeshName,USceneComponent * AttachmentToComponent)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145383)

Комментарий исходника

```
Helper functions to create a static mesh
```

<a id="sym-1145844"></a>

## UVREditorMode::CreateMesh

Source/Editor/VREditor/Public/VREditorMode.h, строка 257 · prototype

```
UE_API UStaticMeshComponent * UVREditorMode::CreateMesh(AActor * OwningActor,UStaticMesh * Mesh,USceneComponent * AttachmentToComponent)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145384)

<a id="sym-1145845"></a>

## UVREditorMode::GetAssetContainer

Source/Editor/VREditor/Public/VREditorMode.h, строка 260 · prototype

```
UE_API const class UVREditorAssetContainer & UVREditorMode::GetAssetContainer() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145385)

Комментарий исходника

```
Gets the container for all the assets of VREditor.
```

<a id="sym-1145846"></a>

## UVREditorMode::LoadAssetContainer

Source/Editor/VREditor/Public/VREditorMode.h, строка 263 · prototype

```
UE_API class UVREditorAssetContainer & UVREditorMode::LoadAssetContainer()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145386)

Комментарий исходника

```
Loads and returns the container for all the assets of VREditor.
```

<a id="sym-1145847"></a>

## UVREditorMode::PlaySound

Source/Editor/VREditor/Public/VREditorMode.h, строка 266 · prototype

```
UE_API void UVREditorMode::PlaySound(USoundBase * SoundBase,const FVector & InWorldLocation,const float InVolume=1.0f)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145387)

Комментарий исходника

```
Plays sound at location.
```

<a id="sym-1145848"></a>

## UVREditorMode::DECLARE_EVENT_ThreeParams

Source/Editor/VREditor/Public/VREditorMode.h, строка 269 · prototype

```
UVREditorMode::DECLARE_EVENT_ThreeParams(UVREditorPlacement,FOnPlaceDraggedMaterial,UPrimitiveComponent *,UMaterialInterface *,bool &)
```

Явное объявление · строки 269–269

```
Объявляет событие. Аргументы объявления — (UVREditorPlacement,FOnPlaceDraggedMaterial,UPrimitiveComponent *,UMaterialInterface *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1145849"></a>

## UVREditorMode::OnPlaceDraggedMaterial

Source/Editor/VREditor/Public/VREditorMode.h, строка 270 · function

```
FOnPlaceDraggedMaterial & UVREditorMode::OnPlaceDraggedMaterial()
```

Границы Ctags · строки 270–270

```
270 Возвращает OnPlaceDraggedMaterialEvent
```

<a id="sym-1145850"></a>

## UVREditorMode::DECLARE_EVENT_OneParam

Source/Editor/VREditor/Public/VREditorMode.h, строка 273 · prototype

```
UVREditorMode::DECLARE_EVENT_OneParam(UVREditorPlacement,FOnPlacePreviewActor,bool)
```

Явное объявление · строки 273–273

```
Объявляет событие. Аргументы объявления — (UVREditorPlacement,FOnPlacePreviewActor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1145851"></a>

## UVREditorMode::OnPlacePreviewActor

Source/Editor/VREditor/Public/VREditorMode.h, строка 274 · function

```
FOnPlacePreviewActor & UVREditorMode::OnPlacePreviewActor()
```

Границы Ctags · строки 274–274

```
274 Возвращает OnPlacePreviewActorEvent
```

<a id="sym-1145852"></a>

## UVREditorMode::IsAimingTeleport

Source/Editor/VREditor/Public/VREditorMode.h, строка 277 · prototype

```
UE_API bool UVREditorMode::IsAimingTeleport() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145388)

Комментарий исходника

```
Return true if currently aiming to teleport.
```

<a id="sym-1145853"></a>

## UVREditorMode::IsTeleporting

Source/Editor/VREditor/Public/VREditorMode.h, строка 278 · prototype

```
UE_API bool UVREditorMode::IsTeleporting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1145854"></a>

## UVREditorMode::ToggleDebugMode

Source/Editor/VREditor/Public/VREditorMode.h, строка 281 · prototype

```
UE_API void UVREditorMode::ToggleDebugMode()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145389)

Комментарий исходника

```
Toggles the debug mode.
```

<a id="sym-1145855"></a>

## UVREditorMode::IsDebugModeEnabled

Source/Editor/VREditor/Public/VREditorMode.h, строка 284 · prototype

```
UE_API bool UVREditorMode::IsDebugModeEnabled()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145390)

Комментарий исходника

```
Returns if the VR Mode is in debug mode.
```

<a id="sym-1145856"></a>

## UVREditorMode::GetTeleportActor

Source/Editor/VREditor/Public/VREditorMode.h, строка 287 · prototype

```
UE_API class AVREditorTeleporter * UVREditorMode::GetTeleportActor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145391)

Комментарий исходника

```
Get Teleporter
```

<a id="sym-1145857"></a>

## UVREditorMode::DECLARE_EVENT_OneParam

Source/Editor/VREditor/Public/VREditorMode.h, строка 290 · prototype

```
UVREditorMode::DECLARE_EVENT_OneParam(UVREditorMode,FOnToggleVRModeDebug,bool)
```

Явное объявление · строки 290–290

```
Объявляет событие. Аргументы объявления — (UVREditorMode,FOnToggleVRModeDebug,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1145858"></a>

## UVREditorMode::OnToggleDebugMode

Source/Editor/VREditor/Public/VREditorMode.h, строка 291 · function

```
FOnToggleVRModeDebug & UVREditorMode::OnToggleDebugMode()
```

Границы Ctags · строки 291–291

```
291 Возвращает OnToggleDebugModeEvent
```

<a id="sym-1145859"></a>

## UVREditorMode::GetVRInteractors

Source/Editor/VREditor/Public/VREditorMode.h, строка 293 · function

```
const TArray<UVREditorInteractor * > UVREditorMode::GetVRInteractors() const
```

AST · строки 293–296

```
295 Возвращает Interactors
```

<a id="sym-1145860"></a>

## UVREditorMode::OnEditorClosed

Source/Editor/VREditor/Public/VREditorMode.h, строка 301 · prototype

```
UE_API void UVREditorMode::OnEditorClosed()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145348)

Комментарий исходника

```
Called when the editor is closed
```

<a id="sym-1145861"></a>

## UVREditorMode::OnVREditorWindowClosed

Source/Editor/VREditor/Public/VREditorMode.h, строка 304 · prototype

```
UE_API void UVREditorMode::OnVREditorWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145350)

Комментарий исходника

```
Called when someone closes a standalone VR Editor window
```

<a id="sym-1145862"></a>

## UVREditorMode::RestoreWorldToMeters

Source/Editor/VREditor/Public/VREditorMode.h, строка 307 · prototype

```
UE_API void UVREditorMode::RestoreWorldToMeters()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145381)

Комментарий исходника

```
Restore the world to meters to the saved one when entering VR Editor
```

<a id="sym-1145863"></a>

## UVREditorMode::BeginEntry

Source/Editor/VREditor/Public/VREditorMode.h, строка 315 · prototype

```
UE_API void UVREditorMode::BeginEntry()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145344)

<a id="sym-1145864"></a>

## UVREditorMode::SetupSubsystems

Source/Editor/VREditor/Public/VREditorMode.h, строка 316 · prototype

```
UE_API void UVREditorMode::SetupSubsystems()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145345)

<a id="sym-1145865"></a>

## UVREditorMode::FinishEntry

Source/Editor/VREditor/Public/VREditorMode.h, строка 317 · prototype

```
UE_API void UVREditorMode::FinishEntry()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145346)

<a id="sym-1145866"></a>

## UVREditorMode::GetColor

Source/Editor/VREditor/Public/VREditorMode.h, строка 426 · prototype

```
UE_API FLinearColor UVREditorMode::GetColor(const EColors Color) const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145368)

Комментарий исходника

```
Gets the color
```

<a id="sym-1145867"></a>

## UVREditorMode::GetDefaultVRNearClipPlane

Source/Editor/VREditor/Public/VREditorMode.h, строка 429 · prototype

```
UE_API float UVREditorMode::GetDefaultVRNearClipPlane() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145369)

Комментарий исходника

```
Get the default near clipping plane for VR editing
```

<a id="sym-1145868"></a>

## UVREditorMode::RefreshVREditorSequencer

Source/Editor/VREditor/Public/VREditorMode.h, строка 432 · prototype

```
UE_API void UVREditorMode::RefreshVREditorSequencer(class ISequencer * InCurrentSequencer)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145370)

Комментарий исходника

```
Runtime and plugin modules can force VR Editor to refresh using this function
```

<a id="sym-1145869"></a>

## UVREditorMode::RefreshActorPreviewWidget

Source/Editor/VREditor/Public/VREditorMode.h, строка 435 · prototype

```
UE_API void UVREditorMode::RefreshActorPreviewWidget(TSharedRef<SWidget> InWidget,int32 Index,AActor * Actor,bool bIsPanelDetached=false)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145371)

Комментарий исходника

```
Refresh the current actor preview widget on an in-world UI panel
```

<a id="sym-1145870"></a>

## UVREditorMode::UpdateExternalUMGUI

Source/Editor/VREditor/Public/VREditorMode.h, строка 438 · prototype

```
UE_API void UVREditorMode::UpdateExternalUMGUI(const struct FVREditorFloatingUICreationContext & CreationContext)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145372)

Комментарий исходника

```
General way to spawn an external UMG UI from a radial menu
```

<a id="sym-1145871"></a>

## UVREditorMode::UpdateExternalSlateUI

Source/Editor/VREditor/Public/VREditorMode.h, строка 441 · prototype

```
UE_API void UVREditorMode::UpdateExternalSlateUI(TSharedRef<SWidget> InWidget,FName Name,FVector2D InSize)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145373)

Комментарий исходника

```
General way to spawn an external Slate UI from a radial menu
```

<a id="sym-1145872"></a>

## UVREditorMode::GetCurrentSequencer

Source/Editor/VREditor/Public/VREditorMode.h, строка 444 · prototype

```
UE_API class ISequencer * UVREditorMode::GetCurrentSequencer()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145374)

Комментарий исходника

```
Returns the currently active sequencer
```

<a id="sym-1145873"></a>

## UVREditorModeBase::Init

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 29 · prototype

```
UE_API void UVREditorModeBase::Init()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145392)

Комментарий исходника

```
~ Begin UEditorWorldExtension interface
```

<a id="sym-1145874"></a>

## UVREditorModeBase::Shutdown

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 30 · prototype

```
UE_API void UVREditorModeBase::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145393)

<a id="sym-1145875"></a>

## UVREditorModeBase::Enter

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 33 · prototype

```
UE_API void UVREditorModeBase::Enter()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145395)

<a id="sym-1145876"></a>

## UVREditorModeBase::Exit

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 34 · prototype

```
UE_API void UVREditorModeBase::Exit(bool bShouldDisableStereo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145396)

<a id="sym-1145877"></a>

## UVREditorModeBase::SetActuallyUsingVR

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 37 · function

```
void UVREditorModeBase::SetActuallyUsingVR(bool bShouldActuallyUseVR)
```

Выполняет присваивание bActuallyUsingVR из bShouldActuallyUseVR. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bActuallyUsingVR значение bShouldActuallyUseVR
```

<a id="sym-1145878"></a>

## UVREditorModeBase::IsActuallyUsingVR

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 40 · function

```
bool UVREditorModeBase::IsActuallyUsingVR() const
```

AST · строки 40–40

```
40 Возвращает bActuallyUsingVR
```

<a id="sym-1145879"></a>

## UVREditorModeBase::WantsToExitMode

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 43 · function

```
bool UVREditorModeBase::WantsToExitMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1145880"></a>

## UVREditorModeBase::GetRoomTransform

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 46 · function

```
FTransform UVREditorModeBase::GetRoomTransform() const
```

AST · строки 46–46

```
46 Возвращает FTransform::Identity
```

<a id="sym-1145881"></a>

## UVREditorModeBase::GetHeadTransform

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 49 · function

```
FTransform UVREditorModeBase::GetHeadTransform() const
```

AST · строки 49–49

```
49 Возвращает FTransform::Identity
```

<a id="sym-1145882"></a>

## UVREditorModeBase::GetLaserForHand

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 52 · function

```
bool UVREditorModeBase::GetLaserForHand(EControllerHand InHand,FVector & OutLaserStart,FVector & OutLaserEnd) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1145883"></a>

## UVREditorModeBase::DECLARE_MULTICAST_DELEGATE

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 55 · prototype

```
UVREditorModeBase::DECLARE_MULTICAST_DELEGATE(FOnVRModeEntryComplete)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVRModeEntryComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1145884"></a>

## UVREditorModeBase::OnVRModeEntryComplete

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 56 · function

```
FOnVRModeEntryComplete & UVREditorModeBase::OnVRModeEntryComplete()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnVRModeEntryCompleteEvent
```

<a id="sym-1145885"></a>

## UVREditorModeBase::GetLevelViewportPossessedForVR

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 59 · prototype

```
UE_API const class SLevelViewport & UVREditorModeBase::GetLevelViewportPossessedForVR() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145397)

Комментарий исходника

```
TODO: Deprecate these in favor of replacements below; viewport may be null.
```

<a id="sym-1145886"></a>

## UVREditorModeBase::GetLevelViewportPossessedForVR

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 60 · prototype

```
UE_API class SLevelViewport & UVREditorModeBase::GetLevelViewportPossessedForVR()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145398)

<a id="sym-1145887"></a>

## UVREditorModeBase::GetVrLevelViewport

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 62 · function

```
TSharedPtr<SLevelViewport> UVREditorModeBase::GetVrLevelViewport()
```

Возвращает результат VREditorLevelViewportWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает VREditorLevelViewportWeakPtr.Pin()
```

<a id="sym-1145888"></a>

## UVREditorModeBase::GetVrLevelViewport

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 63 · function

```
TSharedPtr<const SLevelViewport> UVREditorModeBase::GetVrLevelViewport() const
```

Возвращает результат VREditorLevelViewportWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает VREditorLevelViewportWeakPtr.Pin()
```

<a id="sym-1145889"></a>

## UVREditorModeBase::CreateSavedState

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 67 · function

```
TSharedRef<FBaseSavedEditorState> UVREditorModeBase::CreateSavedState()
```

AST · строки 67–67

```
67 Возвращает MakeShared<FBaseSavedEditorState>()
```

<a id="sym-1145890"></a>

## UVREditorModeBase::SavedEditorStateChecked

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 70 · function

```
FBaseSavedEditorState & UVREditorModeBase::SavedEditorStateChecked()
```

Границы Ctags · строки 70–70

```
70 Вызывает check(SavedEditorStatePtr)
70 Возвращает *SavedEditorStatePtr
```

<a id="sym-1145891"></a>

## UVREditorModeBase::SavedEditorStateChecked

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 71 · function

```
const FBaseSavedEditorState & UVREditorModeBase::SavedEditorStateChecked() const
```

Границы Ctags · строки 71–71

```
71 Вызывает check(SavedEditorStatePtr)
71 Возвращает *SavedEditorStatePtr
```

<a id="sym-1145892"></a>

## UVREditorModeBase::StartViewport

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 74 · prototype

```
UE_API void UVREditorModeBase::StartViewport(TSharedPtr<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145399)

Комментарий исходника

```
Start using the viewport passed
```

<a id="sym-1145893"></a>

## UVREditorModeBase::CloseViewport

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 77 · prototype

```
UE_API void UVREditorModeBase::CloseViewport(bool bShouldDisableStereo)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145400)

Комментарий исходника

```
Close the current viewport
```

<a id="sym-1145894"></a>

## UVREditorModeBase::StereoViewportSetup

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 79 · prototype

```
UE_API void UVREditorModeBase::StereoViewportSetup(TSharedRef<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145401)

<a id="sym-1145895"></a>

## UVREditorModeBase::StereoViewportShutdown

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 80 · prototype

```
UE_API void UVREditorModeBase::StereoViewportShutdown(TSharedRef<SLevelViewport> Viewport)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145402)

<a id="sym-1145896"></a>

## UVREditorModeBase::EnableStereo

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 82 · prototype

```
UE_API void UVREditorModeBase::EnableStereo()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145403)

<a id="sym-1145897"></a>

## UVREditorModeBase::DisableStereo

Source/Editor/VREditor/Public/VREditorModeBase.h, строка 83 · prototype

```
UE_API void UVREditorModeBase::DisableStereo()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145404)

<a id="sym-1145898"></a>

## FVREditorStyle::Shutdown

Source/Editor/VREditor/Public/VREditorStyle.h, строка 18 · prototype

```
void FVREditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145517)

<a id="sym-1145899"></a>

## FVREditorStyle::ReloadTextures

Source/Editor/VREditor/Public/VREditorStyle.h, строка 21 · prototype

```
void FVREditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145522)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1145900"></a>

## FVREditorStyle::Get

Source/Editor/VREditor/Public/VREditorStyle.h, строка 24 · prototype

```
const ISlateStyle & FVREditorStyle::Get()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145523)

Комментарий исходника

```
@return The Slate style set for the UMG Style
```

<a id="sym-1145901"></a>

## FVREditorStyle::GetStyleSetName

Source/Editor/VREditor/Public/VREditorStyle.h, строка 26 · prototype

```
FName FVREditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145518)

<a id="sym-1145902"></a>

## FVREditorStyle::GetSecondaryStyleSetName

Source/Editor/VREditor/Public/VREditorStyle.h, строка 28 · prototype

```
FName FVREditorStyle::GetSecondaryStyleSetName()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145519)

<a id="sym-1145903"></a>

## FVREditorStyle::GetNumpadStyleSetName

Source/Editor/VREditor/Public/VREditorStyle.h, строка 30 · prototype

```
FName FVREditorStyle::GetNumpadStyleSetName()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145520)

<a id="sym-1145904"></a>

## FVREditorStyle::GetBrush

Source/Editor/VREditor/Public/VREditorStyle.h, строка 32 · function

```
const FSlateBrush * FVREditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат VREditorStyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает VREditorStyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-1145905"></a>

## FVREditorStyle::Create

Source/Editor/VREditor/Public/VREditorStyle.h, строка 39 · prototype

```
TSharedRef<class FSlateStyleSet> FVREditorStyle::Create()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145521)

<a id="sym-1145906"></a>

## UVRModeSettings::UVRModeSettings

Source/Editor/VREditor/Public/VRModeSettings.h, строка 43 · prototype

```
UE_API UVRModeSettings::UVRModeSettings()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145534)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1145907"></a>

## UVRModeSettings::PostEditChangeProperty

Source/Editor/VREditor/Public/VRModeSettings.h, строка 106 · prototype

```
UE_API void UVRModeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145535)

<a id="sym-1145908"></a>

## UVRScoutingInteractor::UVRScoutingInteractor

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 33 · prototype

```
UE_API UVRScoutingInteractor::UVRScoutingInteractor()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145536)

Комментарий исходника

```
Default constructor
```

<a id="sym-1145909"></a>

## UVRScoutingInteractor::GetSlideDelta_Implementation

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 36 · prototype

```
UE_API float UVRScoutingInteractor::GetSlideDelta_Implementation() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145537)

Комментарий исходника

```
Gets the trackpad slide delta
```

<a id="sym-1145910"></a>

## UVRScoutingInteractor::SetupComponent_Implementation

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 39 · prototype

```
UE_API void UVRScoutingInteractor::SetupComponent_Implementation(AActor * OwningActor)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145538)

Комментарий исходника

```
Sets up all components
```

<a id="sym-1145911"></a>

## UVRScoutingInteractor::Shutdown_Implementation

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 42 · prototype

```
UE_API void UVRScoutingInteractor::Shutdown_Implementation()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145539)

Комментарий исходника

```
IViewportInteractorInterface overrides
```

<a id="sym-1145912"></a>

## UVRScoutingInteractor::SetGizmoMode

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 46 · prototype

```
UE_API void UVRScoutingInteractor::SetGizmoMode(EGizmoHandleTypes InGizmoMode)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145540)

Комментарий исходника

```
Sets the gizmo mode for selected object
```

<a id="sym-1145913"></a>

## UVRScoutingInteractor::GetGizmoMode

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 50 · prototype

```
UE_API EGizmoHandleTypes UVRScoutingInteractor::GetGizmoMode() const
```

[Разбор связанной реализации](symbols-1146.md#sym-1145541)

Комментарий исходника

```
Gets the gizmo mode for selected object
```

<a id="sym-1145914"></a>

## UVRScoutingInteractor::GetSelectedActors

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 54 · prototype

```
UE_API TArray<AActor * > UVRScoutingInteractor::GetSelectedActors()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145542)

Комментарий исходника

```
Gets all actors that are selected in the world editor
```

<a id="sym-1145915"></a>

## UVRScoutingInteractor::GetInputComponent

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 62 · function

```
UInputComponent * UVRScoutingInteractor::GetInputComponent() const
```

Возвращает результат EditorOnlyInputComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает EditorOnlyInputComponent.Get()
```

<a id="sym-1145916"></a>

## UVRScoutingInteractor::SetReceivesEditorInput

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 68 · prototype

```
UE_API void UVRScoutingInteractor::SetReceivesEditorInput(bool bInValue)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145545)

<a id="sym-1145917"></a>

## UVRScoutingInteractor::GetReceivesEditorInput

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 71 · function

```
bool UVRScoutingInteractor::GetReceivesEditorInput() const
```

AST · строки 71–74

```
73 Возвращает bReceivesEditorInput
```

<a id="sym-1145918"></a>

## UVRScoutingInteractor::CreateEditorInput

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 79 · prototype

```
UE_API void UVRScoutingInteractor::CreateEditorInput()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145543)

Комментарий исходника

```
Creates the EditorOnlyInputComponent if it does not already exist and registers all subobject callbacks to it
```

<a id="sym-1145919"></a>

## UVRScoutingInteractor::RemoveEditorInput

Source/Editor/VREditor/Public/VRScoutingInteractor.h, строка 82 · prototype

```
UE_API void UVRScoutingInteractor::RemoveEditorInput()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145544)

Комментарий исходника

```
Removes the EditorOnlyInputComponent from this object
```

<a id="sym-1145920"></a>

## UActorTransformer::Init

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UActorTransformer::Init(UViewportWorldInteraction * InitViewportWorldInteraction)
```

AST · строки 19–25

```
21 Вызывает Super::Init( InitViewportWorldInteraction )
24 Вызывает USelection::SelectionChangedEvent.AddUObject( this, &UActorTransformer::OnActorSelectionChanged )
```

<a id="sym-1145921"></a>

## UActorTransformer::Shutdown

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 28 · function

```
void UActorTransformer::Shutdown()
```

AST · строки 28–33

```
30 Вызывает USelection::SelectionChangedEvent.RemoveAll( this )
32 Вызывает Super::Shutdown()
```

<a id="sym-1145922"></a>

## UActorTransformer::OnStartDragging

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 36 · function

```
void UActorTransformer::OnStartDragging(class UViewportInteractor * Interactor)
```

AST · строки 36–51

```
38 Объявляет — const UViewportInteractionAssetContainer& AssetContainer = ViewportWorldInteraction->GetAssetContainer();
39 Объявляет — const FVector& SoundLocation = Interactor->GetInteractorData().GizmoLastTransform.GetLocation();
40 Объявляет — const EViewportInteractionDraggingMode DraggingMode = Interactor->GetDraggingMode();
42 Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo)
44   Вызывает ViewportWorldInteraction->PlaySound(AssetContainer.GizmoHandleSelectedSound, SoundLocation)
46 Иначе
46   Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact)
49     Вызывает ViewportWorldInteraction->PlaySound(AssetContainer.SelectionStartDragSound, SoundLocation)
```

<a id="sym-1145923"></a>

## UActorTransformer::OnStopDragging

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 53 · function

```
void UActorTransformer::OnStopDragging(class UViewportInteractor * Interactor)
```

AST · строки 53–68

```
55 Объявляет — const UViewportInteractionAssetContainer& AssetContainer = ViewportWorldInteraction->GetAssetContainer();
56 Объявляет — const FVector& SoundLocation = Interactor->GetInteractorData().GizmoLastTransform.GetLocation();
57 Объявляет — const EViewportInteractionDraggingMode DraggingMode = Interactor->GetDraggingMode();
59 Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesWithGizmo)
61   Вызывает ViewportWorldInteraction->PlaySound(AssetContainer.GizmoHandleDropSound, SoundLocation)
63 Иначе
63   Если (DraggingMode == EViewportInteractionDraggingMode::TransformablesFreely || DraggingMode == EViewportInteractionDraggingMode::TransformablesAtLaserImpact)
66     Вызывает ViewportWorldInteraction->PlaySound(AssetContainer.SelectionDropSound, SoundLocation)
```

<a id="sym-1145924"></a>

## UE::ViewportInteraction::Private::ActorHasParentInSelection

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 73 · function

```
bool UE::ViewportInteraction::Private::ActorHasParentInSelection(const AActor * Actor,const InContainerType & SelectionSet)
```

AST · строки 73–84

```
75 Вызывает check(Actor)
76 Цикл — for (const AActor* ParentActor = Actor->GetAttachParentActor(); ParentActor; ParentActor = ParentActor->GetAttachParentActor())
78   Если (SelectionSet.Contains(ParentActor))
80     Возвращает true
83 Возвращает false
```

<a id="sym-1145925"></a>

## UActorTransformer::OnActorSelectionChanged

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 88 · function

```
void UActorTransformer::OnActorSelectionChanged(UObject * ChangedObject)
```

AST · строки 88–172

```
90 Объявляет — using namespace UE::ViewportInteraction::Private;
92 Объявляет — TArray<TUniquePtr<FViewportTransformable>> NewTransformables;
94 Объявляет — USelection* ActorSelectionSet = GEditor->GetSelectedActors();
96 Объявляет — TArray<AActor*> SelectedActors;
97 Вызывает ActorSelectionSet->GetSelectedObjects(SelectedActors)
100 Объявляет — TArray<AActor*> NormalizedActors;
101 Объявляет — TSet<AActor*> NormalizedActorSet;
103 Объявляет — auto AddUniqueNormalizedActor = [&NormalizedActors, &NormalizedActorSet](AActor* InActor) { if (!NormalizedActorSet.Contains(InActor)) { NormalizedActors.Add(InActor); NormalizedActorSet.Add(InActor); } };
112 Перебор — for (AActor* SelectedActor : SelectedActors)
115   Если (!SelectedActor || !SelectedActor->GetRootComponent())
117     Переходит к следующей итерации — continue;
121   Если (ActorHasParentInSelection(SelectedActor, SelectedActors))
123     Переходит к следующей итерации — continue;
127   Объявляет — AGroupActor* ParentGroup = AGroupActor::GetRootForActor(SelectedActor, true, true);
128   Если (ParentGroup && UActorGroupingUtils::IsGroupingActive())
131     Если (!NormalizedActorSet.Contains(ParentGroup))
133       Вызывает ParentGroup->ForEachActorInGroup( [AddUniqueNormalizedActor, &SelectedActors = std::as_const(SelectedActors)] (AActor* InGroupedActor, AGroupActor* InGroupActor) { // Check that we've not got a parent attachment within the group/selection if (GroupActorHelpers::ActorHasParentInGroup(InGroupedActor, InGroupActor) || ActorHasParentInSelection(InGroupedActor, SelectedActors)) { return; } AddUniqueNormalizedActor(InGroupedActor); })
149   Вызывает AddUniqueNormalizedActor(SelectedActor)
152 Перебор — for (AActor* SelectedActor : NormalizedActors)
154   Объявляет — FActorViewportTransformable* Transformable = new FActorViewportTransformable();
156   Вызывает NewTransformables.Add(TUniquePtr<FViewportTransformable>(Transformable))
158   Записывает в Transformable->ActorWeakPtr значение SelectedActor
159   Записывает в Transformable->StartTransform значение SelectedActor->GetTransform()
160   Перебор — for (UViewportInteractor* Interactor : ViewportWorldInteraction->GetInteractors())
162     Если (Interactor->CanCarry())
164       Записывает в Transformable->bShouldBeCarried значение true
165       Выходит из ближайшего цикла или switch — break;
170 Объявляет — const bool bNewObjectsSelected = true;
171 Вызывает ViewportWorldInteraction->SetTransformables( MoveTemp( NewTransformables ), bNewObjectsSelected )
```

<a id="sym-1145926"></a>

## UActorTransformer::OnActorSelectionChanged::__anon4c17f8f10102

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 104 · function

```
UActorTransformer::OnActorSelectionChanged::__anon4c17f8f10102(AActor* InActor)
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [&NormalizedActors, &NormalizedActorSet]
105 Если (!NormalizedActorSet.Contains(InActor))
107   Вызывает NormalizedActors.Add(InActor)
108   Вызывает NormalizedActorSet.Add(InActor)
```

<a id="sym-1145927"></a>

## UActorTransformer::OnActorSelectionChanged::__anon4c17f8f10202

Source/Editor/ViewportInteraction/Private/ActorTransformer.cpp, строка 136 · function

```
UActorTransformer::OnActorSelectionChanged::__anon4c17f8f10202(AActor* InGroupedActor, AGroupActor* InGroupActor)
```

Лямбда AST · строки 136–145

```
134 Захват лямбды — [AddUniqueNormalizedActor, &SelectedActors = std::as_const(SelectedActors)]
138 Если (GroupActorHelpers::ActorHasParentInGroup(InGroupedActor, InGroupActor) || ActorHasParentInSelection(InGroupedActor, SelectedActors))
141   Завершает вызов без значения
144 Вызывает AddUniqueNormalizedActor(InGroupedActor)
```

<a id="sym-1145928"></a>

## FActorViewportTransformable::ApplyTransform

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 11 · function

```
void FActorViewportTransformable::ApplyTransform(const FTransform & NewTransform,const bool bSweep)
```

AST · строки 11–72

```
13 Объявляет — AActor* Actor = ActorWeakPtr.Get();
14 Если ( Actor != nullptr )
16   Объявляет — const FTransform& ExistingTransform = Actor->GetActorTransform();
17   Если ( !ExistingTransform.Equals( NewTransform, 0.0f ) )
21     Если ( GEditor->bIsSimulatingInEditor && Actor->GetWorld()->IsPlayInEditor() )
23       Если ( Actor->GetRootComponent() != nullptr && Actor->GetRootComponent()->Mobility != EComponentMobility::Movable )
25         Вызывает Actor->GetRootComponent()->SetMobility( EComponentMobility::Movable )
29     Объявляет — const bool bOnlyTranslationChanged = ExistingTransform.GetRotation() == NewTransform.GetRotation() && ExistingTransform.GetScale3D() == NewTransform.GetScale3D();
32     Вызывает GEditor->BroadcastBeginObjectMovement(*Actor)
34     Объявляет — FProperty* TransformProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
35     Если (!bOnlyTranslationChanged)
37       Если (ExistingTransform.GetRotation() != NewTransform.GetRotation())
39         Записывает в TransformProperty значение FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName())
41       Иначе
41         Если (ExistingTransform.GetScale3D() != NewTransform.GetScale3D())
43           Записывает в TransformProperty значение FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName())
47     Объявляет — FEditPropertyChain PropertyChain;
48     Вызывает PropertyChain.AddHead(TransformProperty)
49     Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(Actor, PropertyChain)
52     Вызывает Actor->SetActorTransform( NewTransform, bSweep )
57     Если ( !IsPhysicallySimulated() && !GIsDemoMode)
59       Вызывает Actor->InvalidateLightingCacheDetailed( bOnlyTranslationChanged )
64     Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformProperty, EPropertyChangeType::ValueSet);
66     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor, PropertyChangedEvent)
67     Объявляет — const bool bFinished = false;
68     Вызывает Actor->PostEditMove(bFinished)
69     Вызывает GEditor->BroadcastEndObjectMovement(*Actor)
```

<a id="sym-1145929"></a>

## FActorViewportTransformable::GetTransform

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 75 · function

```
const FTransform FActorViewportTransformable::GetTransform() const
```

AST · строки 75–86

```
77 Объявляет — AActor* Actor = ActorWeakPtr.Get();
78 Если ( Actor != nullptr )
80   Возвращает Actor->GetTransform()
82 Иначе
84   Возвращает FTransform::Identity
```

<a id="sym-1145930"></a>

## FActorViewportTransformable::BuildBoundingBox

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 89 · function

```
FBox FActorViewportTransformable::BuildBoundingBox(const FTransform & BoundingBoxToWorld) const
```

AST · строки 89–107

```
91 Объявляет — FBox BoundingBox(ForceInit);
92 Объявляет — AActor* Actor = ActorWeakPtr.Get();
94 Если ( Actor != nullptr )
96   Объявляет — const FTransform WorldToBoundingBox = BoundingBoxToWorld.Inverse();
97   Объявляет — const FTransform& ActorToWorld = Actor->GetTransform();
98   Объявляет — const FTransform ActorToBoundingBox = ActorToWorld * WorldToBoundingBox;
100   Объявляет — const bool bIncludeNonCollidingComponents = false;
101   Объявляет — const FBox ActorSpaceBoundingBox = Actor->CalculateComponentsBoundingBoxInLocalSpace( bIncludeNonCollidingComponents );
103   Записывает в BoundingBox значение ActorSpaceBoundingBox.TransformBy( ActorToBoundingBox )
106 Возвращает BoundingBox
```

<a id="sym-1145931"></a>

## FActorViewportTransformable::IsPhysicallySimulated

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 110 · function

```
bool FActorViewportTransformable::IsPhysicallySimulated() const
```

AST · строки 110–128

```
112 Объявляет — bool bIsPhysicallySimulated = false;
114 Объявляет — AActor* Actor = ActorWeakPtr.Get();
115 Если ( Actor != nullptr )
117   Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>( Actor->GetRootComponent() );
118   Если ( RootPrimitiveComponent != nullptr )
120     Если ( RootPrimitiveComponent->IsSimulatingPhysics() )
122       Записывает в bIsPhysicallySimulated значение true
127 Возвращает bIsPhysicallySimulated
```

<a id="sym-1145932"></a>

## FActorViewportTransformable::ShouldBeCarried

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 131 · function

```
bool FActorViewportTransformable::ShouldBeCarried() const
```

AST · строки 131–134

```
133 Возвращает bShouldBeCarried
```

<a id="sym-1145933"></a>

## FActorViewportTransformable::SetLinearVelocity

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 137 · function

```
void FActorViewportTransformable::SetLinearVelocity(const FVector & NewVelocity)
```

AST · строки 137–148

```
139 Объявляет — AActor* Actor = ActorWeakPtr.Get();
140 Если ( Actor != nullptr )
142   Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>( Actor->GetRootComponent() );
143   Если ( RootPrimitiveComponent != nullptr )
145     Вызывает RootPrimitiveComponent->SetAllPhysicsLinearVelocity( NewVelocity )
```

<a id="sym-1145934"></a>

## FActorViewportTransformable::GetLinearVelocity

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 151 · function

```
FVector FActorViewportTransformable::GetLinearVelocity() const
```

AST · строки 151–160

```
153 Объявляет — const AActor* Actor = ActorWeakPtr.Get();
154 Если (Actor != nullptr)
156   Возвращает Actor->GetVelocity()
159 Возвращает FVector::ZeroVector
```

<a id="sym-1145935"></a>

## FActorViewportTransformable::UpdateIgnoredActorList

Source/Editor/ViewportInteraction/Private/ActorViewportTransformable.cpp, строка 162 · function

```
void FActorViewportTransformable::UpdateIgnoredActorList(TArray<AActor * > & IgnoredActors)
```

AST · строки 162–169

```
164 Объявляет — AActor* Actor = ActorWeakPtr.Get();
165 Если ( Actor != nullptr )
167   Вызывает IgnoredActors.Add( Actor )
```

<a id="sym-1145936"></a>

## ABaseTransformGizmo::ABaseTransformGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 24 · function

```
ABaseTransformGizmo::ABaseTransformGizmo()
```

AST · строки 24–34

```
24 Инициализирует — : WorldInteraction( nullptr )
29 Записывает в SceneComponent значение CreateDefaultSubobject<USceneComponent>( TEXT( "SceneComponent" ) )
30 Вызывает check( SceneComponent != nullptr )
32 Записывает в RootComponent значение SceneComponent
```

<a id="sym-1145937"></a>

## ABaseTransformGizmo::OnNewObjectsSelected

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 36 · function

```
void ABaseTransformGizmo::OnNewObjectsSelected()
```

AST · строки 36–39

```
38 Записывает в SelectedAtTime значение FTimespan::FromSeconds( FApp::GetCurrentTime() )
```

<a id="sym-1145938"></a>

## ABaseTransformGizmo::GetInteractionType

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 41 · function

```
UViewportDragOperationComponent * ABaseTransformGizmo::GetInteractionType(UActorComponent * DraggedComponent,TOptional<FTransformGizmoHandlePlacement> & OutHandlePlacement)
```

AST · строки 41–66

```
43 Вызывает OutHandlePlacement.Reset()
44 Если ( DraggedComponent != nullptr )
46   Объявляет — UStaticMeshComponent* DraggedMesh = Cast<UStaticMeshComponent>( DraggedComponent );
47   Если ( DraggedMesh != nullptr )
49     Перебор — for ( UGizmoHandleGroup* HandleGroup : AllHandleGroups )
51       Если ( HandleGroup != nullptr )
53         Объявляет — int32 HandIndex = HandleGroup->GetDraggedHandleIndex( DraggedMesh );
54         Если ( HandIndex != INDEX_NONE )
56           Записывает в OutHandlePlacement значение HandleGroup->MakeHandlePlacementForIndex(HandIndex)
57           Возвращает HandleGroup->GetDragOperationComponent()
64 Вызывает OutHandlePlacement.Reset()
65 Возвращает nullptr
```

<a id="sym-1145939"></a>

## ABaseTransformGizmo::GetAnimationAlpha

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 68 · function

```
float ABaseTransformGizmo::GetAnimationAlpha()
```

AST · строки 68–90

```
71 Объявляет — float AnimationAlpha = 0.0f;
73 Объявляет — const FTimespan CurrentTime = FTimespan::FromSeconds( FApp::GetCurrentTime() );
74 Объявляет — const double TimeSinceSelectionChange = (CurrentTime - SelectedAtTime).GetTotalSeconds();
75 Объявляет — const double AnimLength = VREd::GizmoSelectionAnimationDuration->GetFloat();
76 Если ( TimeSinceSelectionChange < AnimLength )
78   Записывает в AnimationAlpha значение FMath::Max( 0.0f, float(TimeSinceSelectionChange / AnimLength) )
80 Иначе
82   Записывает в AnimationAlpha значение 1.0f
86 Записывает в AnimationAlpha значение FMath::Pow( AnimationAlpha, VREd::GizmoSelectionAnimationCurvePower->GetFloat() )
89 Возвращает AnimationAlpha
```

<a id="sym-1145940"></a>

## ABaseTransformGizmo::SetOwnerWorldInteraction

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 92 · function

```
void ABaseTransformGizmo::SetOwnerWorldInteraction(class UViewportWorldInteraction * InWorldInteraction)
```

Выполняет присваивание WorldInteraction из InWorldInteraction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в WorldInteraction значение InWorldInteraction
```

<a id="sym-1145941"></a>

## ABaseTransformGizmo::GetOwnerWorldInteraction

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 97 · function

```
class:UViewportWorldInteraction * ABaseTransformGizmo::GetOwnerWorldInteraction() const
```

AST · строки 97–100

```
99 Возвращает WorldInteraction
```

<a id="sym-1145942"></a>

## ABaseTransformGizmo::GetGizmoType

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 102 · function

```
EGizmoHandleTypes ABaseTransformGizmo::GetGizmoType() const
```

AST · строки 102–105

```
104 Возвращает GizmoType
```

<a id="sym-1145943"></a>

## ABaseTransformGizmo::GetBoundingBoxEdge

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 107 · function

```
void ABaseTransformGizmo::GetBoundingBoxEdge(const FBox & Box,const int32 AxisIndex,const int32 EdgeIndex,FVector & OutVertex0,FVector & OutVertex1)
```

AST · строки 107–205

```
109 Вызывает check( AxisIndex >= 0 && AxisIndex < 3 )
110 Вызывает check( EdgeIndex >= 0 && EdgeIndex < 4 )
112 Объявляет — const FVector BackBottomLeft( Box.Min.X, Box.Min.Y, Box.Min.Z );
113 Объявляет — const FVector BackBottomRight( Box.Min.X, Box.Max.Y, Box.Min.Z );
114 Объявляет — const FVector BackTopLeft( Box.Min.X, Box.Min.Y, Box.Max.Z );
115 Объявляет — const FVector BackTopRight( Box.Min.X, Box.Max.Y, Box.Max.Z );
117 Объявляет — const FVector FrontBottomLeft( Box.Max.X, Box.Min.Y, Box.Min.Z );
118 Объявляет — const FVector FrontBottomRight( Box.Max.X, Box.Max.Y, Box.Min.Z );
119 Объявляет — const FVector FrontTopLeft( Box.Max.X, Box.Min.Y, Box.Max.Z );
120 Объявляет — const FVector FrontTopRight( Box.Max.X, Box.Max.Y, Box.Max.Z );
122 Выбор ветви — switch (AxisIndex)
124   Ветка 0
126     Выбор ветви — switch ( EdgeIndex )
128       Ветка 0
129         Записывает в OutVertex0 значение BackBottomLeft
130         Записывает в OutVertex1 значение FrontBottomLeft
131         Выходит из ближайшего цикла или switch — break;
133       Ветка 1
134         Записывает в OutVertex0 значение BackTopLeft
135         Записывает в OutVertex1 значение FrontTopLeft
136         Выходит из ближайшего цикла или switch — break;
138       Ветка 2
139         Записывает в OutVertex0 значение BackTopRight
140         Записывает в OutVertex1 значение FrontTopRight
141         Выходит из ближайшего цикла или switch — break;
143       Ветка 3
144         Записывает в OutVertex0 значение BackBottomRight
145         Записывает в OutVertex1 значение FrontBottomRight
146         Выходит из ближайшего цикла или switch — break;
148     Выходит из ближайшего цикла или switch — break;
151   Ветка 1
153     Выбор ветви — switch ( EdgeIndex )
155       Ветка 0
156         Записывает в OutVertex0 значение BackBottomLeft
157         Записывает в OutVertex1 значение BackBottomRight
158         Выходит из ближайшего цикла или switch — break;
160       Ветка 1
161         Записывает в OutVertex0 значение BackTopLeft
162         Записывает в OutVertex1 значение BackTopRight
163         Выходит из ближайшего цикла или switch — break;
165       Ветка 2
166         Записывает в OutVertex0 значение FrontTopLeft
167         Записывает в OutVertex1 значение FrontTopRight
168         Выходит из ближайшего цикла или switch — break;
170       Ветка 3
171         Записывает в OutVertex0 значение FrontBottomLeft
172         Записывает в OutVertex1 значение FrontBottomRight
173         Выходит из ближайшего цикла или switch — break;
175     Выходит из ближайшего цикла или switch — break;
178   Ветка 2
180     Выбор ветви — switch ( EdgeIndex )
182       Ветка 0
183         Записывает в OutVertex0 значение BackBottomLeft
184         Записывает в OutVertex1 значение BackTopLeft
185         Выходит из ближайшего цикла или switch — break;
187       Ветка 1
188         Записывает в OutVertex0 значение BackBottomRight
189         Записывает в OutVertex1 значение BackTopRight
190         Выходит из ближайшего цикла или switch — break;
192       Ветка 2
193         Записывает в OutVertex0 значение FrontBottomRight
194         Записывает в OutVertex1 значение FrontTopRight
195         Выходит из ближайшего цикла или switch — break;
197       Ветка 3
198         Записывает в OutVertex0 значение FrontBottomLeft
199         Записывает в OutVertex1 значение FrontTopLeft
200         Выходит из ближайшего цикла или switch — break;
202     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1145944"></a>

## ABaseTransformGizmo::UpdateHandleVisibility

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 210 · function

```
void ABaseTransformGizmo::UpdateHandleVisibility(const EGizmoHandleTypes InGizmoType,const ECoordSystem InGizmoCoordinateSpace,const bool bInAllHandlesVisible,UActorComponent * DraggingHandle)
```

AST · строки 210–233

```
212 Перебор — for ( UGizmoHandleGroup* HandleGroup : AllHandleGroups )
214   Если ( HandleGroup != nullptr )
216     Объявляет — const bool bIsTypeSupported = ( InGizmoType == EGizmoHandleTypes::All && HandleGroup->GetShowOnUniversalGizmo() ) || HandleGroup->GetHandleType() == InGizmoType;
217     Объявляет — const bool bSupportsCurrentCoordinateSpace = HandleGroup->SupportsWorldCoordinateSpace() || InGizmoCoordinateSpace != COORD_World;
219     Перебор — for ( FGizmoHandle& Handle : HandleGroup->GetHandles() )
221       Если ( Handle.HandleMesh != nullptr )
223         Объявляет — const bool bShowIt = ( bIsTypeSupported && bSupportsCurrentCoordinateSpace && bInAllHandlesVisible ) || ( DraggingHandle != nullptr && DraggingHandle == Handle.HandleMesh );
225         Вызывает Handle.HandleMesh->SetVisibility( bShowIt )
228         Вызывает Handle.HandleMesh->SetCollisionEnabled( bShowIt ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision )
```

<a id="sym-1145945"></a>

## ABaseTransformGizmo::GetShowMeasurementText

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 235 · function

```
bool ABaseTransformGizmo::GetShowMeasurementText() const
```

AST · строки 235–238

```
237 Возвращает VREd::GizmoShowMeasurementText->GetInt() != 0
```

<a id="sym-1145946"></a>

## FTransformGizmoHandlePlacement::GetCenterHandleCountAndFacingAxisIndex

Source/Editor/ViewportInteraction/Private/Gizmo/VIBaseTransformGizmo.cpp, строка 240 · function

```
void FTransformGizmoHandlePlacement::GetCenterHandleCountAndFacingAxisIndex(int32 & OutCenterHandleCount,int32 & OutFacingAxisIndex,int32 & OutCenterAxisIndex) const
```

AST · строки 240–267

```
242 Записывает в OutCenterHandleCount значение 0
243 Записывает в OutFacingAxisIndex значение INDEX_NONE
244 Записывает в OutCenterAxisIndex значение INDEX_NONE
245 Цикл — for ( int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex )
247   Если ( Axes[AxisIndex] == ETransformGizmoHandleDirection::Center )
249     Операция — ++OutCenterHandleCount
250     Записывает в OutCenterAxisIndex значение AxisIndex
252   Иначе
254     Записывает в OutFacingAxisIndex значение AxisIndex
258 Если ( OutCenterHandleCount < 2 )
260   Записывает в OutFacingAxisIndex значение INDEX_NONE
263 Если ( OutCenterHandleCount != 1 )
265   Записывает в OutCenterAxisIndex значение INDEX_NONE
```

<a id="sym-1145947"></a>

## UGizmoHandleGroup::UGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UGizmoHandleGroup::UGizmoHandleGroup()
```

AST · строки 18–27

```
19 Инициализирует — : Super(), GizmoMaterial(nullptr), TranslucentGizmoMaterial(nullptr), Handles(), OwningTransformGizmoActor(nullptr), bShowOnUniversalGizmo(true)
26 Записывает в DragOperationComponent значение CreateDefaultSubobject<UViewportDragOperationComponent>( TEXT( "DragOperation" ) )
```

<a id="sym-1145948"></a>

## UGizmoHandleGroup::MakeHandlePlacementForIndex

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 29 · function

```
FTransformGizmoHandlePlacement UGizmoHandleGroup::MakeHandlePlacementForIndex(const int32 HandleIndex) const
```

AST · строки 29–37

```
31 Объявляет — FTransformGizmoHandlePlacement HandlePlacement;
32 Записывает в HandlePlacement.Axes[0] значение (ETransformGizmoHandleDirection)(HandleIndex / 9)
33 Записывает в HandlePlacement.Axes[1] значение (ETransformGizmoHandleDirection)((HandleIndex % 9) / 3)
34 Записывает в HandlePlacement.Axes[2] значение (ETransformGizmoHandleDirection)((HandleIndex % 9) % 3)
36 Возвращает HandlePlacement
```

<a id="sym-1145949"></a>

## UGizmoHandleGroup::MakeHandleIndex

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 39 · function

```
int32 UGizmoHandleGroup::MakeHandleIndex(const FTransformGizmoHandlePlacement HandlePlacement) const
```

AST · строки 39–44

```
41 Объявляет — const int32 HandleIndex = (int32)HandlePlacement.Axes[0] * 9 + (int32)HandlePlacement.Axes[1] * 3 + (int32)HandlePlacement.Axes[2];
43 Возвращает HandleIndex
```

<a id="sym-1145950"></a>

## UGizmoHandleGroup::MakeHandleName

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 46 · function

```
FString UGizmoHandleGroup::MakeHandleName(const FTransformGizmoHandlePlacement HandlePlacement) const
```

AST · строки 46–87

```
48 Объявляет — FString HandleName;
49 Объявляет — int32 CenteredAxisCount = 0;
50 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
52   Объявляет — const ETransformGizmoHandleDirection HandleDirection = HandlePlacement.Axes[AxisIndex];
54   Если (HandleDirection == ETransformGizmoHandleDirection::Center)
56     Операция — ++CenteredAxisCount
58   Иначе
60     Выбор ветви — switch (AxisIndex)
62       Ветка 0
63         Обновляет HandleName операцией += с (HandleDirection == ETransformGizmoHandleDirection::Negative) ? TEXT( "Back" ) : TEXT( "Front" )
64         Выходит из ближайшего цикла или switch — break;
66       Ветка 1
67         Обновляет HandleName операцией += с (HandleDirection == ETransformGizmoHandleDirection::Negative) ? TEXT( "Left" ) : TEXT( "Right" )
68         Выходит из ближайшего цикла или switch — break;
70       Ветка 2
71         Обновляет HandleName операцией += с (HandleDirection == ETransformGizmoHandleDirection::Negative) ? TEXT( "Bottom" ) : TEXT( "Top" )
72         Выходит из ближайшего цикла или switch — break;
77 Если (CenteredAxisCount == 2)
79   Обновляет HandleName операцией += с TEXT( "Center" )
81 Иначе
81   Если (CenteredAxisCount == 3)
83     Записывает в HandleName значение TEXT( "Origin" )
86 Возвращает HandleName
```

<a id="sym-1145951"></a>

## UGizmoHandleGroup::GetAxisVector

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 89 · function

```
FVector UGizmoHandleGroup::GetAxisVector(const int32 AxisIndex,const ETransformGizmoHandleDirection HandleDirection)
```

AST · строки 89–117

```
91 Объявляет — FVector AxisVector = FVector::ZeroVector;
93 Если (HandleDirection == ETransformGizmoHandleDirection::Center)
95   Записывает в AxisVector значение FVector::ZeroVector
97 Иначе
99   Объявляет — const bool bIsFacingPositiveDirection = HandleDirection == ETransformGizmoHandleDirection::Positive;
100   Выбор ветви — switch (AxisIndex)
102     Ветка 0
103       Записывает в AxisVector значение (bIsFacingPositiveDirection ? FVector::ForwardVector : -FVector::ForwardVector)
104       Выходит из ближайшего цикла или switch — break;
106     Ветка 1
107       Записывает в AxisVector значение (bIsFacingPositiveDirection ? FVector::RightVector : -FVector::RightVector)
108       Выходит из ближайшего цикла или switch — break;
110     Ветка 2
111       Записывает в AxisVector значение (bIsFacingPositiveDirection ? FVector::UpVector : -FVector::UpVector)
112       Выходит из ближайшего цикла или switch — break;
116 Возвращает AxisVector
```

<a id="sym-1145952"></a>

## UGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 119 · function

```
void UGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

Передаёт управление UpdateHoverAnimation с аргументами DraggingHandle, HoveringOverHandles, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup. Сам вызов записан как отдельная инструкция.

AST · строки 119–123

```
122 Вызывает UpdateHoverAnimation(DraggingHandle, HoveringOverHandles, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup)
```

<a id="sym-1145953"></a>

## UGizmoHandleGroup::GetDraggedHandleIndex

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 125 · function

```
int32 UGizmoHandleGroup::GetDraggedHandleIndex(class UStaticMeshComponent * DraggedMesh)
```

AST · строки 125–135

```
127 Цикл — for( int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex )
129   Если ( Handles[ HandleIndex ].HandleMesh == DraggedMesh )
131     Возвращает HandleIndex
134 Возвращает INDEX_NONE
```

<a id="sym-1145954"></a>

## UGizmoHandleGroup::SetGizmoMaterial

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 137 · function

```
void UGizmoHandleGroup::SetGizmoMaterial(UMaterialInterface * Material)
```

Выполняет присваивание GizmoMaterial из Material. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в GizmoMaterial значение Material
```

<a id="sym-1145955"></a>

## UGizmoHandleGroup::SetTranslucentGizmoMaterial

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 142 · function

```
void UGizmoHandleGroup::SetTranslucentGizmoMaterial(UMaterialInterface * Material)
```

Выполняет присваивание TranslucentGizmoMaterial из Material. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в TranslucentGizmoMaterial значение Material
```

<a id="sym-1145956"></a>

## UGizmoHandleGroup::GetHandles

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 147 · function

```
TArray<FGizmoHandle> & UGizmoHandleGroup::GetHandles()
```

Границы Ctags · строки 147–150

```
149 Возвращает Handles
```

<a id="sym-1145957"></a>

## UGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 152 · function

```
EGizmoHandleTypes UGizmoHandleGroup::GetHandleType() const
```

AST · строки 152–155

```
154 Возвращает EGizmoHandleTypes::All
```

<a id="sym-1145958"></a>

## UGizmoHandleGroup::SetShowOnUniversalGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 157 · function

```
void UGizmoHandleGroup::SetShowOnUniversalGizmo(const bool bInShowOnUniversal)
```

Выполняет присваивание bShowOnUniversalGizmo из bInShowOnUniversal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в bShowOnUniversalGizmo значение bInShowOnUniversal
```

<a id="sym-1145959"></a>

## UGizmoHandleGroup::GetShowOnUniversalGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 162 · function

```
bool UGizmoHandleGroup::GetShowOnUniversalGizmo() const
```

AST · строки 162–165

```
164 Возвращает bShowOnUniversalGizmo
```

<a id="sym-1145960"></a>

## UGizmoHandleGroup::SetOwningTransformGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 167 · function

```
void UGizmoHandleGroup::SetOwningTransformGizmo(class ABaseTransformGizmo * TransformGizmo)
```

Выполняет присваивание OwningTransformGizmoActor из TransformGizmo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в OwningTransformGizmoActor значение TransformGizmo
```

<a id="sym-1145961"></a>

## UGizmoHandleGroup::UpdateHandleColor

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 172 · function

```
void UGizmoHandleGroup::UpdateHandleColor(const int32 AxisIndex,FGizmoHandle & Handle,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles)
```

AST · строки 172–240

```
174 Объявляет — UStaticMeshComponent* HandleMesh = Handle.HandleMesh;
176 Если ( !HandleMesh->GetMaterial( 0 )->IsA( UMaterialInstanceDynamic::StaticClass() ) )
178   Если (!GizmoMaterial)
180     Объявляет — const UViewportInteractionAssetContainer* AssetContainer = UViewportWorldInteraction::LoadAssetContainer();
181     Записывает в GizmoMaterial значение AssetContainer->TransformGizmoMaterial
184   Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create( GizmoMaterial, this );
185   Вызывает HandleMesh->SetMaterial( 0, MID )
187 Если ( !HandleMesh->GetMaterial( 1 )->IsA( UMaterialInstanceDynamic::StaticClass() ) )
189   Если (!TranslucentGizmoMaterial)
191     Объявляет — const UViewportInteractionAssetContainer* AssetContainer = UViewportWorldInteraction::LoadAssetContainer();
192     Записывает в TranslucentGizmoMaterial значение AssetContainer->TranslucentTransformGizmoMaterial
195   Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create( TranslucentGizmoMaterial, this );
196   Вызывает HandleMesh->SetMaterial( 1, MID )
198 Объявляет — UMaterialInstanceDynamic* MID0 = CastChecked<UMaterialInstanceDynamic>( HandleMesh->GetMaterial( 0 ) );
199 Объявляет — UMaterialInstanceDynamic* MID1 = CastChecked<UMaterialInstanceDynamic>( HandleMesh->GetMaterial( 1 ) );
201 Объявляет — ABaseTransformGizmo* GizmoActor = CastChecked<ABaseTransformGizmo>( GetOwner() );
202 Если (GizmoActor)
204   Объявляет — UViewportWorldInteraction* WorldInteraction = GizmoActor->GetOwnerWorldInteraction();
205   Если (WorldInteraction)
207     Объявляет — FLinearColor HandleColor = WorldInteraction->GetColor(UViewportWorldInteraction::EColors::DefaultColor);
208     Если (HandleMesh == DraggingHandle)
210       Записывает в HandleColor значение WorldInteraction->GetColor(UViewportWorldInteraction::EColors::GizmoDragging)
212     Иначе
212       Если (AxisIndex != INDEX_NONE)
214         Выбор ветви — switch (AxisIndex)
216           Ветка 0
217             Записывает в HandleColor значение WorldInteraction->GetColor(UViewportWorldInteraction::EColors::Forward)
218             Выходит из ближайшего цикла или switch — break;
220           Ветка 1
221             Записывает в HandleColor значение WorldInteraction->GetColor(UViewportWorldInteraction::EColors::Right)
222             Выходит из ближайшего цикла или switch — break;
224           Ветка 2
225             Записывает в HandleColor значение WorldInteraction->GetColor(UViewportWorldInteraction::EColors::Up)
226             Выходит из ближайшего цикла или switch — break;
229         Если (HoveringOverHandles.Contains(HandleMesh))
231           Записывает в HandleColor значение FLinearColor::LerpUsingHSV(HandleColor, WorldInteraction->GetColor(UViewportWorldInteraction::EColors::GizmoHover), Handle.HoverAlpha)
235     Объявляет — static FName StaticHandleColorParameter("Color");
236     Вызывает MID0->SetVectorParameterValue(StaticHandleColorParameter, HandleColor)
237     Вызывает MID1->SetVectorParameterValue(StaticHandleColorParameter, HandleColor)
```

<a id="sym-1145962"></a>

## UGizmoHandleGroup::UpdateVisibilityAndCollision

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 242 · function

```
void UGizmoHandleGroup::UpdateVisibilityAndCollision(const EGizmoHandleTypes GizmoType,const ECoordSystem GizmoCoordinateSpace,const bool bAllHandlesVisible,const bool bAllowRotationAndScaleHandles,UActorComponent * DraggingHandle)
```

AST · строки 242–262

```
244 Объявляет — const bool bIsTypeSupported = ( (GizmoType == EGizmoHandleTypes::All && GetShowOnUniversalGizmo()) || GetHandleType() == GizmoType ) && ( bAllowRotationAndScaleHandles || ( GetHandleType() != EGizmoHandleTypes::Rotate && GetHandleType() != EGizmoHandleTypes::Scale ) );
248 Объявляет — const bool bSupportsCurrentCoordinateSpace = SupportsWorldCoordinateSpace() || GizmoCoordinateSpace != COORD_World;
250 Перебор — for (FGizmoHandle& Handle : GetHandles())
252   Если (Handle.HandleMesh != nullptr)
254     Объявляет — const bool bShowIt = (bIsTypeSupported && bSupportsCurrentCoordinateSpace && bAllHandlesVisible) || (DraggingHandle != nullptr && DraggingHandle == Handle.HandleMesh);
256     Вызывает Handle.HandleMesh->SetVisibility(bShowIt)
259     Вызывает Handle.HandleMesh->SetCollisionEnabled(bShowIt ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision)
```

<a id="sym-1145963"></a>

## UGizmoHandleGroup::GetDragOperationComponent

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 264 · function

```
UViewportDragOperationComponent * UGizmoHandleGroup::GetDragOperationComponent()
```

AST · строки 264–267

```
266 Возвращает DragOperationComponent
```

<a id="sym-1145964"></a>

## UGizmoHandleGroup::CreateMeshHandle

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 269 · function

```
class:UGizmoHandleMeshComponent * UGizmoHandleGroup::CreateMeshHandle(class UStaticMesh * HandleMesh,const FString & ComponentName)
```

AST · строки 269–294

```
271 Объявляет — const bool bAllowGizmoLighting = false;
273 Объявляет — UGizmoHandleMeshComponent* HandleComponent = CreateDefaultSubobject<UGizmoHandleMeshComponent>( *ComponentName );
274 Вызывает check( HandleComponent != nullptr )
276 Вызывает HandleComponent->SetCanEverAffectNavigation( false )
277 Вызывает HandleComponent->SetStaticMesh( HandleMesh )
278 Вызывает HandleComponent->SetMobility( EComponentMobility::Movable )
279 Вызывает HandleComponent->SetupAttachment( this )
281 Вызывает HandleComponent->SetCollisionEnabled( ECollisionEnabled::QueryOnly )
282 Вызывает HandleComponent->SetCollisionResponseToAllChannels( ECR_Ignore )
283 Вызывает HandleComponent->SetCollisionResponseToChannel( COLLISION_GIZMO, ECollisionResponse::ECR_Block )
284 Вызывает HandleComponent->SetCollisionObjectType( COLLISION_GIZMO )
286 Вызывает HandleComponent->SetGenerateOverlapEvents(false)
287 Записывает в HandleComponent->bCastDynamicShadow значение bAllowGizmoLighting
288 Записывает в HandleComponent->bCastStaticShadow значение false
289 Записывает в HandleComponent->bAffectDistanceFieldLighting значение bAllowGizmoLighting
290 Записывает в HandleComponent->bAffectDynamicIndirectLighting значение bAllowGizmoLighting
293 Возвращает HandleComponent
```

<a id="sym-1145965"></a>

## UGizmoHandleGroup::CreateAndAddMeshHandle

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 296 · function

```
UGizmoHandleMeshComponent * UGizmoHandleGroup::CreateAndAddMeshHandle(UStaticMesh * HandleMesh,const FString & ComponentName,const FTransformGizmoHandlePlacement & HandlePlacement)
```

AST · строки 296–301

```
298 Объявляет — UGizmoHandleMeshComponent* HandleComponent = CreateMeshHandle( HandleMesh, ComponentName );
299 Вызывает AddMeshToHandles( HandleComponent, HandlePlacement )
300 Возвращает HandleComponent
```

<a id="sym-1145966"></a>

## UGizmoHandleGroup::AddMeshToHandles

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 303 · function

```
void UGizmoHandleGroup::AddMeshToHandles(UGizmoHandleMeshComponent * HandleMeshComponent,const FTransformGizmoHandlePlacement & HandlePlacement)
```

AST · строки 303–311

```
305 Объявляет — int32 HandleIndex = MakeHandleIndex( HandlePlacement );
306 Если (Handles.Num() < (HandleIndex + 1))
308   Вызывает Handles.SetNumZeroed( HandleIndex + 1 )
310 Записывает в Handles[HandleIndex].HandleMesh значение HandleMeshComponent
```

<a id="sym-1145967"></a>

## UGizmoHandleGroup::GetHandlePlacement

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 313 · function

```
FTransformGizmoHandlePlacement UGizmoHandleGroup::GetHandlePlacement(const int32 X,const int32 Y,const int32 Z) const
```

AST · строки 313–321

```
315 Объявляет — FTransformGizmoHandlePlacement HandlePlacement;
316 Записывает в HandlePlacement.Axes[0] значение (ETransformGizmoHandleDirection)X
317 Записывает в HandlePlacement.Axes[1] значение (ETransformGizmoHandleDirection)Y
318 Записывает в HandlePlacement.Axes[2] значение (ETransformGizmoHandleDirection)Z
320 Возвращает HandlePlacement
```

<a id="sym-1145968"></a>

## UGizmoHandleGroup::UpdateHoverAnimation

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 323 · function

```
void UGizmoHandleGroup::UpdateHoverAnimation(UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 323–340

```
325 Перебор — for (FGizmoHandle& Handle : Handles)
327   Объявляет — const bool bIsHoveringOverHandle = HoveringOverHandles.Contains( Handle.HandleMesh ) || (DraggingHandle != nullptr && DraggingHandle == Handle.HandleMesh);
329   Если (bIsHoveringOverHandle)
331     Обновляет Handle.HoverAlpha операцией += с GetWorld()->GetDeltaSeconds() / GizmoHoverAnimationDuration
332     Записывает в bOutIsHoveringOrDraggingThisHandleGroup значение true
334   Иначе
336     Обновляет Handle.HoverAlpha операцией -= с GetWorld()->GetDeltaSeconds() / GizmoHoverAnimationDuration
338   Записывает в Handle.HoverAlpha значение FMath::Clamp( Handle.HoverAlpha, 0.0f, 1.0f )
```

<a id="sym-1145969"></a>

## UAxisGizmoHandleGroup::CreateHandles

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 342 · function

```
void UAxisGizmoHandleGroup::CreateHandles(UStaticMesh * HandleMesh,const FString & HandleComponentName)
```

AST · строки 342–371

```
344 Цикл — for ( int32 X = 0; X < 3; ++X )
346   Цикл — for ( int32 Y = 0; Y < 3; ++Y )
348     Цикл — for ( int32 Z = 0; Z < 3; ++Z )
350       Объявляет — FTransformGizmoHandlePlacement HandlePlacement = GetHandlePlacement(X, Y, Z);
352       Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
353       Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex)
356       Если ( CenterHandleCount < 3 )
358         Объявляет — const FString HandleName = MakeHandleName(HandlePlacement);
361         Если ( CenterHandleCount == 2 && HandlePlacement.Axes[FacingAxisIndex] == ETransformGizmoHandleDirection::Positive )
364           Объявляет — FString ComponentName = HandleName + HandleName;
365           Вызывает CreateAndAddMeshHandle( HandleMesh, ComponentName, HandlePlacement )
```

<a id="sym-1145970"></a>

## UAxisGizmoHandleGroup::UpdateHandlesRelativeTransformOnAxis

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandle.cpp, строка 373 · function

```
void UAxisGizmoHandleGroup::UpdateHandlesRelativeTransformOnAxis(const FTransform & HandleToCenter,const float AnimationAlpha,const float GizmoScale,const float GizmoHoverScale,const FVector & ViewLocation,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles)
```

AST · строки 373–436

```
376 Объявляет — const float WorldScaleFactor = GetWorld()->GetWorldSettings()->WorldToMeters / 100.0f;
378 Цикл — for (int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex)
380   Объявляет — FGizmoHandle& Handle = Handles[HandleIndex];
381   Объявляет — UStaticMeshComponent* GizmoHandleMeshComponent = Handle.HandleMesh;
382   Если (GizmoHandleMeshComponent != nullptr)
384     Объявляет — const FTransformGizmoHandlePlacement HandlePlacement = MakeHandlePlacementForIndex( HandleIndex );
386     Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
387     Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex( /* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex)
389     Если (DraggingHandle == nullptr)
391       Объявляет — FVector GizmoSpaceFacingAxisVector = GetAxisVector( FacingAxisIndex, HandlePlacement.Axes[FacingAxisIndex] );
394       Объявляет — const FVector GizmoSpaceViewLocation = GetOwner()->GetTransform().InverseTransformPosition( ViewLocation );
395       Если ( GizmoSpaceViewLocation[ FacingAxisIndex ] < 0 )
397         Обновляет GizmoSpaceFacingAxisVector[ FacingAxisIndex ] операцией *= с -1.0f
400       Объявляет — const FTransform GizmoOriginToFacingAxisRotation( GizmoSpaceFacingAxisVector.ToOrientationQuat() );
402       Объявляет — FTransform HandleToGizmoOrigin = HandleToCenter * GizmoOriginToFacingAxisRotation;
405       Объявляет — FVector GizmoSpaceFacingAxisOffset = HandleToGizmoOrigin.GetLocation();
406       Цикл — for ( int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex )
408         Если ( AxisIndex != FacingAxisIndex && ( ( GizmoSpaceFacingAxisOffset[ AxisIndex ] > 0 && GizmoSpaceViewLocation[ AxisIndex ] < 0 ) || ( GizmoSpaceFacingAxisOffset[ AxisIndex ] < 0 && GizmoSpaceViewLocation[ AxisIndex ] > 0 ) ) )
412           Обновляет GizmoSpaceFacingAxisOffset[ AxisIndex ] операцией *= с -1.0f
416       Обновляет GizmoSpaceFacingAxisOffset операцией *= с AnimationAlpha
418       Вызывает HandleToGizmoOrigin.SetLocation( GizmoSpaceFacingAxisOffset * GizmoScale )
421       Вызывает GizmoHandleMeshComponent->SetRelativeTransform( HandleToGizmoOrigin )
423       Объявляет — float GizmoHandleScale = GizmoScale;
426       Обновляет GizmoHandleScale операцией *= с FMath::Lerp( 1.0f, GizmoHoverScale, Handle.HoverAlpha )
428       Обновляет GizmoHandleScale операцией *= с AnimationAlpha
429       Вызывает GizmoHandleMeshComponent->SetRelativeScale3D( FVector( GizmoHandleScale ) )
433     Вызывает UpdateHandleColor( FacingAxisIndex, Handle, DraggingHandle, HoveringOverHandles )
```

<a id="sym-1145971"></a>

## FGimzoHandleSceneProxy::GetTypeHash

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 17 · function

```
SIZE_T FGimzoHandleSceneProxy::GetTypeHash() const
```

AST · строки 17–21

```
19 Объявляет — static size_t UniquePointer;
20 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1145972"></a>

## FGimzoHandleSceneProxy::FGimzoHandleSceneProxy

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 23 · function

```
FGimzoHandleSceneProxy::FGimzoHandleSceneProxy(UGizmoHandleMeshComponent * InComponent)
```

AST · строки 23–26

```
24 Инициализирует — : FStaticMeshSceneProxy(InComponent, false)
25 Пустое тело функции.
```

<a id="sym-1145973"></a>

## FGimzoHandleSceneProxy::GetDynamicMeshElements

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 28 · function

```
void FGimzoHandleSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 28–63

```
30 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
32   Объявляет — const FSceneView* View = Views[ViewIndex];
34   Если (IsShown(View) && (VisibilityMap & (1 << ViewIndex)))
36     Объявляет — FLODMask LODMask = GetLODMask(View);
38     Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++)
40       Если (LODMask.ContainsLOD(LODIndex))
42         Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
45         Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
47           Цикл — for (int32 BatchIndex = 0; BatchIndex < GetNumMeshBatches(); BatchIndex++)
49             Объявляет — const bool bSectionIsSelected = false;
50             Объявляет — const bool bIsHovered = false;
51             Объявляет — FMeshBatch& MeshElement = Collector.AllocateMesh();
53             Если (GetMeshElement(LODIndex, BatchIndex, SectionIndex, SDPG_World, bSectionIsSelected, true, MeshElement))
55               Вызывает Collector.AddMesh(ViewIndex, MeshElement)
```

<a id="sym-1145974"></a>

## FGimzoHandleSceneProxy::GetViewRelevance

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 66 · function

```
FPrimitiveViewRelevance FGimzoHandleSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 66–74

```
68 Объявляет — FPrimitiveViewRelevance Result = FStaticMeshSceneProxy::GetViewRelevance(View);
69 Записывает в Result.bDrawRelevance значение IsShown(View)
70 Записывает в Result.bDynamicRelevance значение true
71 Записывает в Result.bShadowRelevance значение false
72 Записывает в Result.bEditorNoDepthTestPrimitiveRelevance значение true
73 Возвращает Result
```

<a id="sym-1145975"></a>

## FGimzoHandleSceneProxy::GetMemoryFootprint

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 76 · function

```
uint32 FGimzoHandleSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 76–76

```
76 Возвращает sizeof *this + GetAllocatedSize()
```

<a id="sym-1145976"></a>

## FGimzoHandleSceneProxy::GetAllocatedSize

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 77 · function

```
SIZE_T FGimzoHandleSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1145977"></a>

## UGizmoHandleMeshComponent::UGizmoHandleMeshComponent

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 80 · function

```
UGizmoHandleMeshComponent::UGizmoHandleMeshComponent()
```

AST · строки 80–83

```
80 Инициализирует — : Super()
82 Пустое тело функции.
```

<a id="sym-1145978"></a>

## UGizmoHandleMeshComponent::CreateSceneProxy

Source/Editor/ViewportInteraction/Private/Gizmo/VIGizmoHandleMeshComponent.cpp, строка 85 · function

```
FPrimitiveSceneProxy * UGizmoHandleMeshComponent::CreateSceneProxy()
```

AST · строки 85–94

```
88 Если (GetStaticMesh() == nullptr)
90   Возвращает Super::CreateSceneProxy()
93 Возвращает new FGimzoHandleSceneProxy(this)
```

<a id="sym-1145979"></a>

## APivotTransformGizmo::APivotTransformGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 43 · function

```
APivotTransformGizmo::APivotTransformGizmo()
```

AST · строки 43–84

```
43 Инициализирует — : Super(), AimingAtGizmoScaleAlpha(0.0f), LastDraggingHandle(nullptr)
48 Записывает в bIsEditorOnlyActor значение true
50 Записывает в UniformScaleGizmoHandleGroup значение CreateDefaultSubobject<UUniformScaleGizmoHandleGroup>( TEXT( "UniformScaleHandles" ), true )
51 Вызывает UniformScaleGizmoHandleGroup->SetOwningTransformGizmo(this)
52 Вызывает UniformScaleGizmoHandleGroup->SetupAttachment( SceneComponent )
53 Вызывает AllHandleGroups.Add( UniformScaleGizmoHandleGroup )
55 Записывает в TranslationGizmoHandleGroup значение CreateDefaultSubobject<UPivotTranslationGizmoHandleGroup>(TEXT("TranslationHandles"), true)
56 Вызывает TranslationGizmoHandleGroup->SetOwningTransformGizmo(this)
57 Вызывает TranslationGizmoHandleGroup->SetupAttachment( SceneComponent )
58 Вызывает AllHandleGroups.Add(TranslationGizmoHandleGroup)
60 Записывает в ScaleGizmoHandleGroup значение CreateDefaultSubobject<UPivotScaleGizmoHandleGroup>( TEXT( "ScaleHandles" ), true )
61 Вызывает ScaleGizmoHandleGroup->SetOwningTransformGizmo(this)
62 Вызывает ScaleGizmoHandleGroup->SetupAttachment( SceneComponent )
63 Вызывает AllHandleGroups.Add( ScaleGizmoHandleGroup )
65 Записывает в PlaneTranslationGizmoHandleGroup значение CreateDefaultSubobject<UPivotPlaneTranslationGizmoHandleGroup>( TEXT( "PlaneTranslationHandles" ), true )
66 Вызывает PlaneTranslationGizmoHandleGroup->SetOwningTransformGizmo(this)
67 Вызывает PlaneTranslationGizmoHandleGroup->SetupAttachment( SceneComponent )
68 Вызывает AllHandleGroups.Add( PlaneTranslationGizmoHandleGroup )
70 Записывает в RotationGizmoHandleGroup значение CreateDefaultSubobject<UPivotRotationGizmoHandleGroup>( TEXT( "RotationHandles" ), true )
71 Вызывает RotationGizmoHandleGroup->SetOwningTransformGizmo(this)
72 Вызывает RotationGizmoHandleGroup->SetupAttachment( SceneComponent )
73 Вызывает AllHandleGroups.Add( RotationGizmoHandleGroup )
75 Записывает в StretchGizmoHandleGroup значение CreateDefaultSubobject<UStretchGizmoHandleGroup>( TEXT( "StretchHandles" ), true )
76 Вызывает StretchGizmoHandleGroup->SetOwningTransformGizmo(this)
77 Вызывает StretchGizmoHandleGroup->SetShowOnUniversalGizmo( false )
78 Вызывает StretchGizmoHandleGroup->SetupAttachment( SceneComponent )
79 Вызывает AllHandleGroups.Add( StretchGizmoHandleGroup )
83 Вызывает OnNewObjectsSelected()
```

<a id="sym-1145980"></a>

## APivotTransformGizmo::UpdateGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 86 · function

```
void APivotTransformGizmo::UpdateGizmo(const EGizmoHandleTypes InGizmoType,const ECoordSystem InGizmoCoordinateSpace,const FTransform & InLocalToWorld,const FBox & InLocalBounds,const FVector & InViewLocation,const float InScaleMultiplier,bool bInAllHandlesVisible,const bool bInAllowRotationAndScaleHandles,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & InHoveringOverHandles,const float InGizmoHoverScale,const float InGizmoHoverAnimationDuration)
```

AST · строки 86–170

```
88 Записывает в GizmoType значение InGizmoType
91 Вызывает SetActorTransform(InLocalToWorld)
94 Объявляет — const double WorldSpaceDistanceToToPivot = FMath::Max(VREd::PivotGizmoMinDistanceForScaling->GetFloat(), FMath::Sqrt(FVector::DistSquared( GetActorLocation(), InViewLocation )));
95 Объявляет — const double WorldScaleFactor = WorldInteraction->GetWorldScaleFactor();
96 Объявляет — const double GizmoScale = (InScaleMultiplier * ((WorldSpaceDistanceToToPivot / WorldScaleFactor) * VREd::PivotGizmoDistanceScaleFactor->GetFloat())) * WorldScaleFactor;
97 Объявляет — const bool bIsWorldSpaceGizmo = (WorldInteraction->GetTransformGizmoCoordinateSpace() == COORD_World);
99 Если (LastDraggingHandle != nullptr && DraggingHandle == nullptr)
101   Записывает в AimingAtGizmoScaleAlpha значение 0.0f
104 Объявляет — double AnimatedGizmoScale = GizmoScale;
106 Если (WorldInteraction->IsInVR())
108   Объявляет — bool bIsAimingTowards = false;
109   Объявляет — const double GizmoRadius = (GizmoScale * 350) * 0.5f;
112   Перебор — for (UViewportInteractor* Interactor : WorldInteraction->GetInteractors())
115     Если (!Interactor->GetIsLaserBlocked() && Interactor->GetDraggingMode() != EViewportInteractionDraggingMode::World)
117       Объявляет — FVector LaserPointerStart, LaserPointerEnd;
118       Если (Interactor->GetLaserPointer(/*Out*/ LaserPointerStart, /*Out*/ LaserPointerEnd))
120         Объявляет — const FVector ClosestPointOnLaser = FMath::ClosestPointOnLine(LaserPointerStart, LaserPointerEnd, InLocalToWorld.GetLocation());
121         Объявляет — const double ClosestPointDistance = (ClosestPointOnLaser - InLocalToWorld.GetLocation()).Size();
122         Если (ClosestPointDistance <= GizmoRadius)
124           Записывает в bIsAimingTowards значение true
125           Выходит из ближайшего цикла или switch — break;
131   Объявляет — const float DeltaTime = WorldInteraction->GetCurrentDeltaTime();
132   Если (bIsAimingTowards)
134     Обновляет AimingAtGizmoScaleAlpha операцией += с DeltaTime / VREd::PivotGizmoAimAtAnimationSpeed->GetFloat()
136   Иначе
138     Обновляет AimingAtGizmoScaleAlpha операцией -= с DeltaTime / VREd::PivotGizmoAimAtAnimationSpeed->GetFloat()
140   Записывает в AimingAtGizmoScaleAlpha значение FMath::Clamp(AimingAtGizmoScaleAlpha, VREd::PivotGizmoAimAtShrinkSize->GetFloat(), 1.0f)
142   Обновляет AnimatedGizmoScale операцией *= с AimingAtGizmoScaleAlpha
146 Объявляет — float AnimationAlpha = GetAnimationAlpha();
149 Перебор — for (UGizmoHandleGroup* HandleGroup : AllHandleGroups)
151   Если (HandleGroup != nullptr)
153     Объявляет — bool bIsHoveringOrDraggingThisHandleGroup = false;
155     Объявляет — const double Scale = HandleGroup == StretchGizmoHandleGroup ? GizmoScale : AnimatedGizmoScale;
156     Объявляет — const float FloatScale = FloatCastChecked<float>(Scale, 1.0 / 16.0);
158     Вызывает HandleGroup->UpdateGizmoHandleGroup(InLocalToWorld, InLocalBounds, InViewLocation, bInAllHandlesVisible, DraggingHandle, InHoveringOverHandles, AnimationAlpha, FloatScale, InGizmoHoverScale, InGizmoHoverAnimationDuration, /* Out */ bIsHoveringOrDraggingThisHandleGroup)
162     Если (HandleGroup != RotationGizmoHandleGroup)
164       Вызывает HandleGroup->UpdateVisibilityAndCollision(InGizmoType, InGizmoCoordinateSpace, bInAllHandlesVisible, bInAllowRotationAndScaleHandles, DraggingHandle)
169 Записывает в LastDraggingHandle значение DraggingHandle
```

<a id="sym-1145981"></a>

## UPivotTranslationGizmoHandleGroup::UPivotTranslationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 175 · function

```
UPivotTranslationGizmoHandleGroup::UPivotTranslationGizmoHandleGroup()
```

AST · строки 175–187

```
175 Инициализирует — : Super()
178 Если (HasAnyFlags(RF_ClassDefaultObject))
180   Завершает вызов без значения
183 Объявляет — TStrongObjectPtr<const UViewportInteractionAssetContainer> AssetContainer(UViewportWorldInteraction::LoadAssetContainer());
184 Вызывает CreateHandles( AssetContainer->TranslationHandleMesh, FString( "PivotTranslationHandle" ) )
186 Вызывает DragOperationComponent->SetDragOperationClass(UTranslationDragOperation::StaticClass())
```

<a id="sym-1145982"></a>

## UPivotTranslationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 190 · function

```
void UPivotTranslationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 190–201

```
194 Вызывает Super::UpdateGizmoHandleGroup( LocalToWorld, LocalBounds, ViewLocation, bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup )
197 Объявляет — const float MultipliedGizmoScale = GizmoScale * VREd::PivotGizmoTranslationScaleMultiply->GetFloat();
198 Объявляет — const float MultipliedGizmoHoverScale = GizmoHoverScale * VREd::PivotGizmoTranslationHoverScaleMultiply->GetFloat();
200 Вызывает UpdateHandlesRelativeTransformOnAxis( FTransform( FVector( VREd::PivotGizmoTranslationPivotOffsetX->GetFloat(), 0, 0 ) ), AnimationAlpha, MultipliedGizmoScale, MultipliedGizmoHoverScale, ViewLocation, DraggingHandle, HoveringOverHandles )
```

<a id="sym-1145983"></a>

## UPivotTranslationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 203 · function

```
EGizmoHandleTypes UPivotTranslationGizmoHandleGroup::GetHandleType() const
```

AST · строки 203–206

```
205 Возвращает EGizmoHandleTypes::Translate
```

<a id="sym-1145984"></a>

## UPivotScaleGizmoHandleGroup::UPivotScaleGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 211 · function

```
UPivotScaleGizmoHandleGroup::UPivotScaleGizmoHandleGroup()
```

AST · строки 211–223

```
211 Инициализирует — : Super()
214 Если (HasAnyFlags(RF_ClassDefaultObject))
216   Завершает вызов без значения
219 Объявляет — TStrongObjectPtr<const UViewportInteractionAssetContainer> AssetContainer(UViewportWorldInteraction::LoadAssetContainer());
220 Вызывает CreateHandles( AssetContainer->UniformScaleHandleMesh, FString( "PivotScaleHandle" ) )
222 Вызывает DragOperationComponent->SetDragOperationClass(UScaleDragOperation::StaticClass())
```

<a id="sym-1145985"></a>

## UPivotScaleGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 225 · function

```
void UPivotScaleGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 225–233

```
229 Вызывает Super::UpdateGizmoHandleGroup( LocalToWorld, LocalBounds, ViewLocation,bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup )
232 Вызывает UpdateHandlesRelativeTransformOnAxis( FTransform( FVector( VREd::PivotGizmoScalePivotOffsetX->GetFloat(), 0, 0 ) ), AnimationAlpha, GizmoScale, GizmoHoverScale, ViewLocation, DraggingHandle, HoveringOverHandles )
```

<a id="sym-1145986"></a>

## UPivotScaleGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 235 · function

```
EGizmoHandleTypes UPivotScaleGizmoHandleGroup::GetHandleType() const
```

AST · строки 235–238

```
237 Возвращает EGizmoHandleTypes::Scale
```

<a id="sym-1145987"></a>

## UPivotScaleGizmoHandleGroup::SupportsWorldCoordinateSpace

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 240 · function

```
bool UPivotScaleGizmoHandleGroup::SupportsWorldCoordinateSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–243

```
242 Возвращает false
```

<a id="sym-1145988"></a>

## UPivotPlaneTranslationGizmoHandleGroup::UPivotPlaneTranslationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 248 · function

```
UPivotPlaneTranslationGizmoHandleGroup::UPivotPlaneTranslationGizmoHandleGroup()
```

AST · строки 248–260

```
248 Инициализирует — : Super()
251 Если (HasAnyFlags(RF_ClassDefaultObject))
253   Завершает вызов без значения
256 Объявляет — TStrongObjectPtr<const UViewportInteractionAssetContainer> AssetContainer(UViewportWorldInteraction::LoadAssetContainer());
257 Вызывает CreateHandles( AssetContainer->PlaneTranslationHandleMesh, FString( "PlaneTranslationHandle" ) )
259 Вызывает DragOperationComponent->SetDragOperationClass(UPlaneTranslationDragOperation::StaticClass())
```

<a id="sym-1145989"></a>

## UPivotPlaneTranslationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 262 · function

```
void UPivotPlaneTranslationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 262–271

```
266 Вызывает Super::UpdateGizmoHandleGroup( LocalToWorld, LocalBounds, ViewLocation, bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup )
269 Вызывает UpdateHandlesRelativeTransformOnAxis( FTransform( FVector( 0, VREd::PivotGizmoPlaneTranslationPivotOffsetYZ->GetFloat(), VREd::PivotGizmoPlaneTranslationPivotOffsetYZ->GetFloat() ) ), AnimationAlpha, GizmoScale, GizmoHoverScale, ViewLocation, DraggingHandle, HoveringOverHandles )
```

<a id="sym-1145990"></a>

## UPivotPlaneTranslationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 273 · function

```
EGizmoHandleTypes UPivotPlaneTranslationGizmoHandleGroup::GetHandleType() const
```

AST · строки 273–276

```
275 Возвращает EGizmoHandleTypes::Translate
```

<a id="sym-1145991"></a>

## UPivotRotationGizmoHandleGroup::UPivotRotationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 281 · function

```
UPivotRotationGizmoHandleGroup::UPivotRotationGizmoHandleGroup()
```

AST · строки 281–346

```
281 Инициализирует — : Super()
284 Если (HasAnyFlags(RF_ClassDefaultObject))
286   Завершает вызов без значения
289 Объявляет — TStrongObjectPtr<const UViewportInteractionAssetContainer> AssetContainer(UViewportWorldInteraction::LoadAssetContainer());
291 Объявляет — UStaticMesh* QuarterRotationHandleMesh = AssetContainer->RotationHandleMesh;
292 Вызывает CreateHandles(QuarterRotationHandleMesh, FString("RotationHandle"))
295 Записывает в RootFullRotationHandleComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootFullRotationHandleComponent"))
296 Вызывает RootFullRotationHandleComponent->SetMobility(EComponentMobility::Movable)
297 Вызывает RootFullRotationHandleComponent->SetupAttachment(this)
299 Объявляет — UStaticMesh* FullRotationHandleMesh = AssetContainer->RotationHandleSelectedMesh;
300 Вызывает check(FullRotationHandleMesh != nullptr)
302 Записывает в FullRotationHandleMeshComponent значение CreateMeshHandle(FullRotationHandleMesh, FString("FullRotationHandle"))
303 Вызывает FullRotationHandleMeshComponent->SetVisibility(false)
304 Вызывает FullRotationHandleMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
305 Вызывает FullRotationHandleMeshComponent->SetupAttachment(RootFullRotationHandleComponent)
309 Объявляет — UStaticMesh* RotationHandleIndicatorMesh = AssetContainer->StartRotationIndicatorMesh;
310 Вызывает check(RotationHandleIndicatorMesh != nullptr)
313 Записывает в RootStartRotationIdicatorComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootStartRotationIndicator"))
314 Записывает в StartRotationIndicatorMeshComponent значение CreateDefaultSubobject<UGizmoHandleMeshComponent>(TEXT("StartRotationIndicator"))
315 Вызывает SetupIndicator(RootStartRotationIdicatorComponent, StartRotationIndicatorMeshComponent, RotationHandleIndicatorMesh)
319 Объявляет — UStaticMesh* RotationHandleIndicatorMesh = AssetContainer->CurrentRotationIndicatorMesh;
320 Вызывает check(RotationHandleIndicatorMesh != nullptr)
323 Записывает в RootDeltaRotationIndicatorComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootDeltaRotationIndicator"))
324 Записывает в DeltaRotationIndicatorMeshComponent значение CreateDefaultSubobject<UGizmoHandleMeshComponent>(TEXT("DeltaRotationIndicator"))
325 Вызывает SetupIndicator(RootDeltaRotationIndicatorComponent, DeltaRotationIndicatorMeshComponent, RotationHandleIndicatorMesh)
329 Объявляет — UMaterialInstanceDynamic* DynamicMaterialInst = UMaterialInstanceDynamic::Create(AssetContainer->TransformGizmoMaterial, GetTransientPackage());
330 Вызывает check(DynamicMaterialInst != nullptr)
332 Вызывает DeltaRotationIndicatorMeshComponent->SetMaterial(0, DynamicMaterialInst)
333 Вызывает StartRotationIndicatorMeshComponent->SetMaterial(0, DynamicMaterialInst)
334 Вызывает FullRotationHandleMeshComponent->SetMaterial(0, DynamicMaterialInst)
336 Объявляет — UMaterialInstanceDynamic* TranslucentDynamicMaterialInst = UMaterialInstanceDynamic::Create(AssetContainer->TranslucentTransformGizmoMaterial, GetTransientPackage());
337 Вызывает check(TranslucentDynamicMaterialInst != nullptr)
339 Вызывает DeltaRotationIndicatorMeshComponent->SetMaterial(1, TranslucentDynamicMaterialInst)
340 Вызывает StartRotationIndicatorMeshComponent->SetMaterial(1, TranslucentDynamicMaterialInst)
341 Вызывает FullRotationHandleMeshComponent->SetMaterial(1, TranslucentDynamicMaterialInst)
345 Вызывает DragOperationComponent->SetDragOperationClass(URotateOnAngleDragOperation::StaticClass())
```

<a id="sym-1145992"></a>

## UPivotRotationGizmoHandleGroup::UpdateGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 348 · function

```
void UPivotRotationGizmoHandleGroup::UpdateGizmoHandleGroup(const FTransform & LocalToWorld,const FBox & LocalBounds,const FVector ViewLocation,const bool bAllHandlesVisible,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & HoveringOverHandles,float AnimationAlpha,float GizmoScale,const float GizmoHoverScale,const float GizmoHoverAnimationDuration,bool & bOutIsHoveringOrDraggingThisHandleGroup)
```

AST · строки 348–473

```
352 Вызывает Super::UpdateGizmoHandleGroup(LocalToWorld, LocalBounds, ViewLocation, bAllHandlesVisible, DraggingHandle, HoveringOverHandles, AnimationAlpha, GizmoScale, GizmoHoverScale, GizmoHoverAnimationDuration, bOutIsHoveringOrDraggingThisHandleGroup)
355 Объявляет — bool bShowFullRotationDragHandle = false;
356 Объявляет — UViewportWorldInteraction* WorldInteraction = OwningTransformGizmoActor->GetOwnerWorldInteraction();
357 Объявляет — const ECoordSystem CoordSystem = WorldInteraction->GetTransformGizmoCoordinateSpace();
358 Объявляет — const bool bIsTypeSupported = (OwningTransformGizmoActor->GetGizmoType() == EGizmoHandleTypes::All && GetShowOnUniversalGizmo()) || GetHandleType() == OwningTransformGizmoActor->GetGizmoType();
359 Объявляет — const bool bSupportsCurrentCoordinateSpace = SupportsWorldCoordinateSpace() || CoordSystem != COORD_World;
360 Объявляет — const bool bShowAnyRotationHandle = (bIsTypeSupported && bSupportsCurrentCoordinateSpace && bAllHandlesVisible);
362 Цикл — for (int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex)
364   Объявляет — FGizmoHandle& Handle = Handles[HandleIndex];
365   Объявляет — UStaticMeshComponent* GizmoHandleMeshComponent = Handle.HandleMesh;
366   Если (GizmoHandleMeshComponent != nullptr)
368     Объявляет — const bool bDraggingCurrentHandle = (DraggingHandle != nullptr && DraggingHandle == GizmoHandleMeshComponent);
369     Объявляет — const bool bShouldShowHandle = bShowAnyRotationHandle && !bDraggingCurrentHandle;
370     Вызывает GizmoHandleMeshComponent->SetVisibility(bShouldShowHandle)
371     Вызывает GizmoHandleMeshComponent->SetCollisionEnabled(bShouldShowHandle ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision)
373     Объявляет — int32 CenterHandleCount, FacingAxisIndex, CenterAxisIndex;
374     Объявляет — const FTransformGizmoHandlePlacement HandlePlacement = MakeHandlePlacementForIndex(HandleIndex);
375     Вызывает HandlePlacement.GetCenterHandleCountAndFacingAxisIndex(/* Out */ CenterHandleCount, /* Out */ FacingAxisIndex, /* Out */ CenterAxisIndex)
377     Если (bDraggingCurrentHandle)
379       Объявляет — bool bInitialDrag = false;
380       Записывает в bShowFullRotationDragHandle значение true
381       Объявляет — FVector GizmoSpaceFacingAxisVector = GetAxisVector(FacingAxisIndex, HandlePlacement.Axes[FacingAxisIndex]);
384       Если (!StartDragRotation.IsSet())
386         Записывает в StartDragRotation значение LocalToWorld.GetRotation()
387         Записывает в bInitialDrag значение true
391       Вызывает RootFullRotationHandleComponent->SetWorldRotation(StartDragRotation.GetValue())
393       Вызывает FullRotationHandleMeshComponent->SetRelativeTransform(FTransform(GizmoSpaceFacingAxisVector.ToOrientationQuat(), FVector::ZeroVector, FVector(GizmoScale)))
395       Объявляет — URotateOnAngleDragOperation* DragOperation = StaticCast<URotateOnAngleDragOperation*>(GetDragOperationComponent()->GetDragOperation());
396       Объявляет — const FVector LocalIntersectPoint = DragOperation->GetLocalIntersectPointOnRotationGizmo();
398       Вызывает UpdateIndicator(RootDeltaRotationIndicatorComponent, LocalIntersectPoint, FacingAxisIndex)
401       Если (bInitialDrag)
403         Вызывает UpdateIndicator(RootStartRotationIdicatorComponent, LocalIntersectPoint, FacingAxisIndex)
405         Объявляет — FLinearColor Color = WorldInteraction->GetColor(UViewportWorldInteraction::EColors::GizmoHover);
406         Вызывает SetIndicatorColor(FullRotationHandleMeshComponent, Color)
407         Вызывает SetIndicatorColor(DeltaRotationIndicatorMeshComponent, Color)
408         Вызывает SetIndicatorColor(StartRotationIndicatorMeshComponent, Color)
410         Записывает в bInitialDrag значение false
413     Иначе
413       Если (DraggingHandle == nullptr)
415         Объявляет — int32 UpAxisIndex = 0;
416         Объявляет — int32 RightAxisIndex = 0;
417         Объявляет — FRotator Rotation;
419         Если (FacingAxisIndex == 0)
422           Записывает в UpAxisIndex значение 2
423           Записывает в RightAxisIndex значение 1
424           Записывает в Rotation значение FRotator::ZeroRotator
426         Иначе
426           Если (FacingAxisIndex == 1)
429             Записывает в UpAxisIndex значение 2
430             Записывает в RightAxisIndex значение 0
431             Записывает в Rotation значение FRotator(0, -90, 0)
434           Иначе
434             Если (FacingAxisIndex == 2)
437               Записывает в UpAxisIndex значение 0
438               Записывает в RightAxisIndex значение 1
439               Записывает в Rotation значение FRotator(-90, 0, 0)
443         Объявляет — const FVector GizmoSpaceViewLocation = GetOwner()->GetTransform().InverseTransformPosition(ViewLocation);
444         Если (GizmoSpaceViewLocation[UpAxisIndex] < 0 && GizmoSpaceViewLocation[RightAxisIndex] < 0)
446           Записывает в Rotation.Roll значение 180
448         Иначе
448           Если (GizmoSpaceViewLocation[UpAxisIndex] < 0)
450             Записывает в Rotation.Roll значение 90
452           Иначе
452             Если (GizmoSpaceViewLocation[RightAxisIndex] < 0)
454               Записывает в Rotation.Roll значение -90
457         Объявляет — const float GizmoHandleScale = GizmoScale * AnimationAlpha;
460         Вызывает GizmoHandleMeshComponent->SetRelativeTransform(FTransform(Rotation, FVector::ZeroVector, FVector(GizmoHandleScale)))
463         Вызывает UpdateHandleColor(FacingAxisIndex, Handle, DraggingHandle, HoveringOverHandles)
466         Вызывает StartDragRotation.Reset()
472 Вызывает ShowRotationVisuals(bShowFullRotationDragHandle)
```

<a id="sym-1145993"></a>

## UPivotRotationGizmoHandleGroup::GetHandleType

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 475 · function

```
EGizmoHandleTypes UPivotRotationGizmoHandleGroup::GetHandleType() const
```

AST · строки 475–478

```
477 Возвращает EGizmoHandleTypes::Rotate
```

<a id="sym-1145994"></a>

## UPivotRotationGizmoHandleGroup::UpdateIndicator

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 480 · function

```
void UPivotRotationGizmoHandleGroup::UpdateIndicator(USceneComponent * IndicatorRoot,const FVector & Direction,const uint32 FacingAxisIndex)
```

AST · строки 480–501

```
482 Объявляет — double Y = 0, X = 0;
483 Если (FacingAxisIndex == 0)
485   Записывает в Y значение Direction.Y
486   Записывает в X значение Direction.Z
488 Иначе
488   Если (FacingAxisIndex == 1)
490     Записывает в Y значение -Direction.X
491     Записывает в X значение Direction.Z
493   Иначе
493     Если (FacingAxisIndex == 2)
495       Записывает в Y значение Direction.Y
496       Записывает в X значение -Direction.X
499 Объявляет — const double Angle = FMath::RadiansToDegrees(FMath::Atan2(Y, X));
500 Вызывает IndicatorRoot->SetRelativeRotation(FRotator(0, 0, Angle))
```

<a id="sym-1145995"></a>

## UPivotRotationGizmoHandleGroup::ShowRotationVisuals

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 503 · function

```
void UPivotRotationGizmoHandleGroup::ShowRotationVisuals(const bool bInShow)
```

AST · строки 503–509

```
505 Вызывает FullRotationHandleMeshComponent->SetCollisionEnabled(bInShow == true ? ECollisionEnabled::QueryOnly : ECollisionEnabled::NoCollision)
506 Вызывает FullRotationHandleMeshComponent->SetVisibility(bInShow)
507 Вызывает StartRotationIndicatorMeshComponent->SetVisibility(bInShow)
508 Вызывает DeltaRotationIndicatorMeshComponent->SetVisibility(bInShow)
```

<a id="sym-1145996"></a>

## UPivotRotationGizmoHandleGroup::SetupIndicator

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 511 · function

```
void UPivotRotationGizmoHandleGroup::SetupIndicator(USceneComponent * RootComponent,UGizmoHandleMeshComponent * IndicatorMeshComponent,UStaticMesh * Mesh)
```

AST · строки 511–528

```
513 Вызывает RootComponent->SetMobility(EComponentMobility::Movable)
514 Вызывает RootComponent->SetupAttachment(FullRotationHandleMeshComponent)
516 Вызывает IndicatorMeshComponent->SetCanEverAffectNavigation(false)
517 Вызывает IndicatorMeshComponent->SetStaticMesh(Mesh)
518 Вызывает IndicatorMeshComponent->SetMobility(EComponentMobility::Movable)
519 Вызывает IndicatorMeshComponent->SetupAttachment(RootComponent)
520 Вызывает IndicatorMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
521 Вызывает IndicatorMeshComponent->SetVisibility(false)
522 Вызывает IndicatorMeshComponent->SetGenerateOverlapEvents(false)
523 Записывает в IndicatorMeshComponent->bCastDynamicShadow значение true
524 Записывает в IndicatorMeshComponent->bCastStaticShadow значение false
525 Записывает в IndicatorMeshComponent->bAffectDistanceFieldLighting значение false
526 Записывает в IndicatorMeshComponent->bAffectDynamicIndirectLighting значение false
527 Вызывает IndicatorMeshComponent->SetRelativeLocation(FVector(0, 0, 100))
```

<a id="sym-1145997"></a>

## UPivotRotationGizmoHandleGroup::SetIndicatorColor

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.cpp, строка 530 · function

```
void UPivotRotationGizmoHandleGroup::SetIndicatorColor(UStaticMeshComponent * InMeshComponent,const FLinearColor & InHandleColor)
```

AST · строки 530–538

```
532 Объявляет — UMaterialInstanceDynamic* MID0 = Cast<UMaterialInstanceDynamic>(InMeshComponent->GetMaterial(0));
533 Объявляет — UMaterialInstanceDynamic* MID1 = Cast<UMaterialInstanceDynamic>(InMeshComponent->GetMaterial(1));
535 Объявляет — static FName StaticHandleColorParameter("Color");
536 Вызывает MID0->SetVectorParameterValue(StaticHandleColorParameter, InHandleColor)
537 Вызывает MID1->SetVectorParameterValue(StaticHandleColorParameter, InHandleColor)
```

<a id="sym-1145998"></a>

## APivotTransformGizmo::APivotTransformGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 26 · prototype

```
APivotTransformGizmo::APivotTransformGizmo()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145979)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

<a id="sym-1145999"></a>

## APivotTransformGizmo::UpdateGizmo

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 31 · prototype

```
void APivotTransformGizmo::UpdateGizmo(const EGizmoHandleTypes InGizmoType,const ECoordSystem InGizmoCoordinateSpace,const FTransform & InLocalToWorld,const FBox & InLocalBounds,const FVector & InViewLocation,const float InScaleMultiplier,bool bInAllHandlesVisible,const bool bInAllowRotationAndScaleHandles,class UActorComponent * DraggingHandle,const TArray<UActorComponent * > & InHoveringOverHandles,const float InGizmoHoverScale,const float InGizmoHoverAnimationDuration)
```

[Разбор связанной реализации](symbols-1146.md#sym-1145980)

Комментарий исходника

```
Called by the world interaction system after we've been spawned into the world, to allow
us to create components and set everything up nicely for the selected objects that we'll be
used to manipulate
```

<a id="sym-1146000"></a>

## UPivotTranslationGizmoHandleGroup::UPivotTranslationGizmoHandleGroup

Source/Editor/ViewportInteraction/Private/Gizmo/VIPivotTransformGizmo.h, строка 79 · prototype

```
UPivotTranslationGizmoHandleGroup::UPivotTranslationGizmoHandleGroup()
```

[Разбор связанной реализации](symbols-1146.md#sym-1145981)

Комментарий исходника

```
Default constructor that sets up CDO properties
```

