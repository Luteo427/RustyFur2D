# Записи 1325001–1326000

[По модулям](README.md) · [Предыдущий том](symbols-1325.md) · [Следующий том](symbols-1327.md)

<a id="sym-1325001"></a>

## ADecalActor::ADecalActor

Source/Runtime/Engine/Private/DecalActor.cpp, строка 26 · function

```
ADecalActor::ADecalActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–83

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в Decal значение CreateDefaultSubobject<UDecalComponent>(TEXT("NewDecalComponent"))
30 Вызывает Decal->SetRelativeRotation(FRotator(-90, 0, 0))
31 Записывает в Decal->bDestroyOwnerAfterFade значение true
33 Записывает в RootComponent значение Decal
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
37   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
39   Если (!IsRunningCommandlet())
42     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> DecalTexture; FName ID_Decals; FText NAME_Decals; FConstructorStatics() : DecalTexture(TEXT("/Engine/EditorResources/S_DecalActorIcon")) , ID_Decals(TEXT("Decals")) , NAME_Decals(NSLOCTEXT("SpriteCategory", "Decals", "Decals")) { } }
54     Объявляет — static FConstructorStatics ConstructorStatics;
56     Если (ArrowComponent)
58       Записывает в ArrowComponent->bTreatAsASprite значение true
59       Записывает в ArrowComponent->ArrowSize значение 1.0f
60       Записывает в ArrowComponent->ArrowColor значение FColor(80, 80, 200, 255)
61       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Decals
62       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Decals
63       Вызывает ArrowComponent->SetupAttachment(Decal)
64       Вызывает ArrowComponent->SetUsingAbsoluteScale(true)
65       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
68     Если (SpriteComponent)
70       Записывает в SpriteComponent->Sprite значение ConstructorStatics.DecalTexture.Get()
71       Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
72       Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Decals
73       Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Decals
74       Вызывает SpriteComponent->SetupAttachment(Decal)
75       Записывает в SpriteComponent->bIsScreenSizeScaled значение true
76       Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
77       Записывает в SpriteComponent->bReceivesDecals значение false
82 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1325002"></a>

## ADecalActor::ADecalActor::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/DecalActor.cpp, строка 47 · function

```
ADecalActor::ADecalActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 47–52

```
48 Инициализирует — : DecalTexture(TEXT("/Engine/EditorResources/S_DecalActorIcon")) , ID_Decals(TEXT("Decals")) , NAME_Decals(NSLOCTEXT("SpriteCategory", "Decals", "Decals"))
51 Пустое тело функции.
```

<a id="sym-1325003"></a>

## ADecalActor::PostEditMove

Source/Runtime/Engine/Private/DecalActor.cpp, строка 86 · function

```
void ADecalActor::PostEditMove(bool bFinished)
```

AST · строки 86–94

```
88 Вызывает Super::PostEditMove(bFinished)
90 Если (Decal)
92   Вызывает Decal->RecreateRenderState_Concurrent()
```

<a id="sym-1325004"></a>

## ADecalActor::PostEditChangeProperty

Source/Runtime/Engine/Private/DecalActor.cpp, строка 96 · function

```
void ADecalActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 96–105

```
99 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
101 Если (Decal)
103   Вызывает Decal->RecreateRenderState_Concurrent()
```

<a id="sym-1325005"></a>

## SaveInv

Source/Runtime/Engine/Private/DecalActor.cpp, строка 108 · function

```
float SaveInv(float x)
```

AST · строки 108–111

```
110 Возвращает FMath::IsNearlyZero(x) ? 0.0f : (1.0f / x)
```

<a id="sym-1325006"></a>

## ADecalActor::EditorApplyScale

Source/Runtime/Engine/Private/DecalActor.cpp, строка 113 · function

```
void ADecalActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 113–125

```
115 Объявляет — FVector Mul(1.0f, 1.0f, 1.0f);
117 Если (Decal)
119   Записывает в Mul значение FVector(SaveInv(Decal->DecalSize.X), SaveInv(Decal->DecalSize.Y), SaveInv(Decal->DecalSize.Z))
122 Объявляет — const FVector ModifiedScale = Mul * DeltaScale * (AActor::bUsePercentageBasedScaling ? DecalEditorConstants::PercentageScalingMultiplier : DecalEditorConstants::AdditiveScalingMultiplier);
124 Вызывает Super::EditorApplyScale(ModifiedScale, PivotLocation, bAltDown, bShiftDown, bCtrlDown)
```

<a id="sym-1325007"></a>

## ADecalActor::GetReferencedContentObjects

Source/Runtime/Engine/Private/DecalActor.cpp, строка 127 · function

```
bool ADecalActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 127–138

```
129 Вызывает Super::GetReferencedContentObjects(Objects)
131 Объявляет — UMaterialInterface* DecalMaterial = Decal->GetDecalMaterial();
132 Если (DecalMaterial)
134   Вызывает Objects.Add(DecalMaterial)
137 Возвращает true
```

<a id="sym-1325008"></a>

## ADecalActor::SetDecalMaterial

Source/Runtime/Engine/Private/DecalActor.cpp, строка 142 · function

```
void ADecalActor::SetDecalMaterial(class UMaterialInterface * NewDecalMaterial)
```

AST · строки 142–148

```
144 Если (Decal)
146   Вызывает Decal->SetDecalMaterial(NewDecalMaterial)
```

<a id="sym-1325009"></a>

## ADecalActor::GetDecalMaterial

Source/Runtime/Engine/Private/DecalActor.cpp, строка 150 · function

```
class:UMaterialInterface * ADecalActor::GetDecalMaterial() const
```

AST · строки 150–153

```
152 Возвращает Decal ? Decal->GetDecalMaterial() : NULL
```

<a id="sym-1325010"></a>

## ADecalActor::CreateDynamicMaterialInstance

Source/Runtime/Engine/Private/DecalActor.cpp, строка 155 · function

```
class:UMaterialInstanceDynamic * ADecalActor::CreateDynamicMaterialInstance()
```

AST · строки 155–158

```
157 Возвращает Decal ? Decal->CreateDynamicMaterialInstance() : NULL
```

<a id="sym-1325011"></a>

## ADecalActor::Serialize

Source/Runtime/Engine/Private/DecalActor.cpp, строка 160 · function

```
void ADecalActor::Serialize(FArchive & Ar)
```

AST · строки 160–181

```
162 Если (Ar.UEVer() < VER_UE4_DECAL_SIZE)
164   Если (Decal)
167     Вызывает Decal->SetRelativeScale3D_Direct(FVector(128.0f, 256.0f, 256.0f))
171 Вызывает Super::Serialize(Ar)
173 Если (Ar.UEVer() < VER_UE4_DECAL_SIZE)
175   Если (Decal)
178     Записывает в Decal->DecalSize значение FVector(1.0f, 1.0f, 1.0f)
```

<a id="sym-1325012"></a>

## ADecalActor::PostLoad

Source/Runtime/Engine/Private/DecalActor.cpp, строка 183 · function

```
void ADecalActor::PostLoad()
```

AST · строки 183–195

```
185 Вызывает Super::PostLoad()
187 Ветка препроцессора — #if WITH_EDITORONLY_DATA
188   Если (BoxComponent_DEPRECATED)
191     Вызывает BoxComponent_DEPRECATED->DestroyComponent()
192     Записывает в BoxComponent_DEPRECATED значение 0
```

<a id="sym-1325013"></a>

## ADefaultPawn::ADefaultPawn

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 23 · function

```
ADefaultPawn::ADefaultPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–85

```
24 Инициализирует — : Super(ObjectInitializer)
26 Вызывает SetCanBeDamaged(true)
28 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
29 Записывает в bReplicates значение true
30 Записывает в NetPriority значение 3.0f
32 Записывает в BaseEyeHeight значение 0.0f
33 Записывает в bCollideWhenPlacing значение false
34 Записывает в SpawnCollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
36 Записывает в CollisionComponent значение CreateDefaultSubobject<USphereComponent>(ADefaultPawn::CollisionComponentName)
37 Вызывает CollisionComponent->InitSphereRadius(35.0f)
38 Вызывает CollisionComponent->SetCollisionProfileName(UCollisionProfile::Pawn_ProfileName)
40 Записывает в CollisionComponent->CanCharacterStepUpOn значение ECB_No
41 Вызывает CollisionComponent->SetShouldUpdatePhysicsVolume(true)
42 Вызывает CollisionComponent->SetCanEverAffectNavigation(false)
43 Записывает в CollisionComponent->bDynamicObstacle значение true
45 Записывает в RootComponent значение CollisionComponent
47 Записывает в MovementComponent значение CreateDefaultSubobject<UPawnMovementComponent, UFloatingPawnMovement>(ADefaultPawn::MovementComponentName)
48 Записывает в MovementComponent->UpdatedComponent значение CollisionComponent
51 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> SphereMesh; FConstructorStatics() : SphereMesh(TEXT("/Engine/EngineMeshes/Sphere")) {} }
58 Объявляет — static FConstructorStatics ConstructorStatics;
60 Записывает в MeshComponent значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(ADefaultPawn::MeshComponentName)
61 Если (MeshComponent)
63   Вызывает MeshComponent->SetCanEverAffectNavigation(false)
64   Вызывает MeshComponent->SetStaticMesh(ConstructorStatics.SphereMesh.Object)
65   Записывает в MeshComponent->AlwaysLoadOnClient значение true
66   Записывает в MeshComponent->AlwaysLoadOnServer значение true
67   Записывает в MeshComponent->bOwnerNoSee значение true
68   Записывает в MeshComponent->bCastDynamicShadow значение true
69   Записывает в MeshComponent->bAffectDynamicIndirectLighting значение false
70   Записывает в MeshComponent->bAffectDistanceFieldLighting значение false
71   Записывает в MeshComponent->bVisibleInRayTracing значение false
72   Записывает в MeshComponent->PrimaryComponentTick.TickGroup значение TG_PrePhysics
73   Вызывает MeshComponent->SetupAttachment(RootComponent)
74   Вызывает MeshComponent->SetCollisionProfileName(UCollisionProfile::Pawn_ProfileName)
75   Объявляет — const float Scale = CollisionComponent->GetUnscaledSphereRadius() / 160.f;
76   Вызывает MeshComponent->SetRelativeScale3D(FVector(Scale))
77   Вызывает MeshComponent->SetGenerateOverlapEvents(false)
81 Записывает в bAddDefaultMovementBindings значение true
83 Записывает в BaseTurnRate значение 45.f
84 Записывает в BaseLookUpRate значение 45.f
```

<a id="sym-1325014"></a>

## ADefaultPawn::ADefaultPawn::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 54 · function

```
ADefaultPawn::ADefaultPawn::FConstructorStatics::FConstructorStatics()
```

AST · строки 54–55

```
55 Инициализирует — : SphereMesh(TEXT("/Engine/EngineMeshes/Sphere"))
55 Пустое тело функции.
```

<a id="sym-1325015"></a>

## InitializeDefaultPawnInputBindings

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 87 · function

```
void InitializeDefaultPawnInputBindings()
```

AST · строки 87–128

```
89 Объявляет — static bool bBindingsAdded = false;
90 Если (!bBindingsAdded)
92   Записывает в bBindingsAdded значение true
94   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveForward", EKeys::W, 1.f))
95   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveForward", EKeys::S, -1.f))
96   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveForward", EKeys::Up, 1.f))
97   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveForward", EKeys::Down, -1.f))
98   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveForward", EKeys::Gamepad_LeftY, 1.f))
100   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveRight", EKeys::A, -1.f))
101   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveRight", EKeys::D, 1.f))
102   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveRight", EKeys::Gamepad_LeftX, 1.f))
106   Ветка препроцессора — #if !PLATFORM_ANDROID
107     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Gamepad_LeftThumbstick, 1.f))
108     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Gamepad_RightThumbstick, -1.f))
109     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Gamepad_FaceButton_Bottom, 1.f))
110     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::LeftControl, -1.f))
111     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::SpaceBar, 1.f))
112     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::C, -1.f))
113     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::E, 1.f))
114     Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Q, -1.f))
115     Ветка препроцессора — #else
116       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Gamepad_LeftTriggerAxis, -0.5f))
117       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_MoveUp", EKeys::Gamepad_RightTriggerAxis, 0.5f))
120   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_TurnRate", EKeys::Gamepad_RightX, 1.f))
121   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_TurnRate", EKeys::Left, -1.f))
122   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_TurnRate", EKeys::Right, 1.f))
123   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_Turn", EKeys::MouseX, 1.f))
125   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_LookUpRate", EKeys::Gamepad_RightY, 1.f))
126   Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DefaultPawn_LookUp", EKeys::MouseY, -1.f))
```

<a id="sym-1325016"></a>

## ADefaultPawn::SetupPlayerInputComponent

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 130 · function

```
void ADefaultPawn::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 130–146

```
132 Вызывает check(PlayerInputComponent)
134 Если (bAddDefaultMovementBindings)
136   Вызывает InitializeDefaultPawnInputBindings()
138   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_MoveForward", this, &ADefaultPawn::MoveForward)
139   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_MoveRight", this, &ADefaultPawn::MoveRight)
140   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_MoveUp", this, &ADefaultPawn::MoveUp_World)
141   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_Turn", this, &ADefaultPawn::AddControllerYawInput)
142   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_TurnRate", this, &ADefaultPawn::TurnAtRate)
143   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_LookUp", this, &ADefaultPawn::AddControllerPitchInput)
144   Вызывает PlayerInputComponent->BindAxis("DefaultPawn_LookUpRate", this, &ADefaultPawn::LookUpAtRate)
```

<a id="sym-1325017"></a>

## ADefaultPawn::UpdateNavigationRelevance

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 148 · function

```
void ADefaultPawn::UpdateNavigationRelevance()
```

AST · строки 148–154

```
150 Если (CollisionComponent)
152   Вызывает CollisionComponent->SetCanEverAffectNavigation(bCanAffectNavigationGeneration)
```

<a id="sym-1325018"></a>

## ADefaultPawn::MoveRight

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 156 · function

```
void ADefaultPawn::MoveRight(float Val)
```

AST · строки 156–168

```
158 Если (Val != 0.f)
160   Если (GetController())
162     Объявляет — FRotator const ControlSpaceRot = GetController()->GetControlRotation();
165     Вызывает AddMovementInput( FRotationMatrix(ControlSpaceRot).GetScaledAxis( EAxis::Y ), Val )
```

<a id="sym-1325019"></a>

## ADefaultPawn::MoveForward

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 170 · function

```
void ADefaultPawn::MoveForward(float Val)
```

AST · строки 170–182

```
172 Если (Val != 0.f)
174   Если (GetController())
176     Объявляет — FRotator const ControlSpaceRot = GetController()->GetControlRotation();
179     Вызывает AddMovementInput( FRotationMatrix(ControlSpaceRot).GetScaledAxis( EAxis::X ), Val )
```

<a id="sym-1325020"></a>

## ADefaultPawn::MoveUp_World

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 184 · function

```
void ADefaultPawn::MoveUp_World(float Val)
```

AST · строки 184–190

```
186 Если (Val != 0.f)
188   Вызывает AddMovementInput(FVector::UpVector, Val)
```

<a id="sym-1325021"></a>

## ADefaultPawn::TurnAtRate

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 192 · function

```
void ADefaultPawn::TurnAtRate(float Rate)
```

AST · строки 192–196

```
195 Вызывает AddControllerYawInput(Rate * BaseTurnRate * GetWorld()->GetDeltaSeconds() * CustomTimeDilation)
```

<a id="sym-1325022"></a>

## ADefaultPawn::LookUpAtRate

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 198 · function

```
void ADefaultPawn::LookUpAtRate(float Rate)
```

AST · строки 198–202

```
201 Вызывает AddControllerPitchInput(Rate * BaseLookUpRate * GetWorld()->GetDeltaSeconds() * CustomTimeDilation)
```

<a id="sym-1325023"></a>

## ADefaultPawn::GetMovementComponent

Source/Runtime/Engine/Private/DefaultPawn.cpp, строка 204 · function

```
UPawnMovementComponent * ADefaultPawn::GetMovementComponent() const
```

AST · строки 204–207

```
206 Возвращает MovementComponent
```

<a id="sym-1325024"></a>

## ADefaultPhysicsVolume::ADefaultPhysicsVolume

Source/Runtime/Engine/Private/DefaultPhysicsVolume.cpp, строка 10 · function

```
ADefaultPhysicsVolume::ADefaultPhysicsVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–26

```
11 Инициализирует — : Super(ObjectInitializer)
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в bEditable значение false
20 Записывает в TerminalVelocity значение UPhysicsSettings::Get()->DefaultTerminalVelocity
21 Записывает в FluidFriction значение UPhysicsSettings::Get()->DefaultFluidFriction
25 Вызывает GetBrushComponent()->SetCollisionEnabled(ECollisionEnabled::NoCollision)
```

<a id="sym-1325025"></a>

## UDeformableInterface::UDeformableInterface

Source/Runtime/Engine/Private/DeformableInterface.cpp, строка 7 · function

```
UDeformableInterface::UDeformableInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1325026"></a>

## UDeletedObjectPlaceholder::IsAsset

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 15 · function

```
bool UDeletedObjectPlaceholder::IsAsset() const
```

AST · строки 15–18

```
17 Возвращает IsPackageExternal() && !GetPackage()->HasAnyFlags(RF_Transient) && !HasAnyFlags(RF_ClassDefaultObject) && !GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor) && !AActor::FindActorInPackage(GetExternalPackage())
```

<a id="sym-1325027"></a>

## UDeletedObjectPlaceholder::Create

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 20 · function

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::Create(UObject * InOuter,UPackage * InPackage,const UObject * InOriginalObject)
```

AST · строки 20–39

```
22 Если (IsRunningCommandlet())
24   Возвращает nullptr
26 Вызывает check(InOuter)
27 Вызывает check(InOriginalObject)
28 Вызывает check(!UDeletedObjectPlaceholder::FindInPackage(InPackage))
29 Объявляет — const AActor* OriginalActor = Cast<AActor>(InOriginalObject);
30 Объявляет — UDeletedObjectPlaceholder* DeletedObjectPlaceholder = NewObject<UDeletedObjectPlaceholder>(InOuter, NAME_None, RF_Standalone | RF_Transactional | RF_Transient);
31 Вызывает DeletedObjectPlaceholder->SetExternalPackage(InPackage)
32 Записывает в DeletedObjectPlaceholder->OriginalObject значение InOriginalObject
33 Записывает в DeletedObjectPlaceholder->DisplayName значение OriginalActor ? OriginalActor->GetActorLabel() : InOriginalObject->GetName()
34 Записывает в DeletedObjectPlaceholder->ExternalDataLayerUID значение OriginalActor && OriginalActor->GetExternalDataLayerAsset() ? OriginalActor->GetExternalDataLayerAsset()->GetUID() : FExternalDataLayerUID()
36 Вызывает OnObjectCreated.Broadcast(DeletedObjectPlaceholder)
38 Возвращает DeletedObjectPlaceholder
```

<a id="sym-1325028"></a>

## UDeletedObjectPlaceholder::RemoveFromPackage

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 41 · function

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::RemoveFromPackage(UPackage * InPackage)
```

AST · строки 41–58

```
43 Если (IsRunningCommandlet())
45   Возвращает nullptr
48 Если (UDeletedObjectPlaceholder* DeletedObjectPlaceholder = InPackage ? UDeletedObjectPlaceholder::FindInPackage(InPackage) : nullptr)
50   Вызывает DeletedObjectPlaceholder->Modify(false)
51   Вызывает DeletedObjectPlaceholder->ClearFlags(RF_Standalone)
52   Объявляет — const FName NewName = MakeUniqueObjectName(nullptr, UDeletedObjectPlaceholder::StaticClass(), FName(*FString::Printf(TEXT("%s_Trashed"), *DeletedObjectPlaceholder->GetName())));
53   Вызывает DeletedObjectPlaceholder->Rename(*NewName.ToString(), GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
54   Вызывает DeletedObjectPlaceholder->SetExternalPackage(nullptr)
55   Возвращает DeletedObjectPlaceholder
57 Возвращает nullptr
```

<a id="sym-1325029"></a>

## UDeletedObjectPlaceholder::FindInPackage

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 60 · function

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::FindInPackage(const UPackage * InPackage)
```

AST · строки 60–74

```
62 Если (IsRunningCommandlet())
64   Возвращает nullptr
67 Объявляет — UDeletedObjectPlaceholder* DeletedObjectPlaceholder = nullptr;
68 Вызывает ForEachObjectWithPackage(InPackage, [&DeletedObjectPlaceholder](UObject* Object) { DeletedObjectPlaceholder = Cast<UDeletedObjectPlaceholder>(Object); return !DeletedObjectPlaceholder; }, EGetObjectsFlags::None)
73 Возвращает DeletedObjectPlaceholder
```

<a id="sym-1325030"></a>

## UDeletedObjectPlaceholder::FindInPackage::__anonc24d70490102

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 69 · function

```
UDeletedObjectPlaceholder::FindInPackage::__anonc24d70490102(UObject* Object)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [&DeletedObjectPlaceholder]
70 Записывает в DeletedObjectPlaceholder значение Cast<UDeletedObjectPlaceholder>(Object)
71 Возвращает !DeletedObjectPlaceholder
```

<a id="sym-1325031"></a>

## UDeletedObjectPlaceholder::PostEditUndo

Source/Runtime/Engine/Private/DeletedObjectPlaceholder.cpp, строка 76 · function

```
void UDeletedObjectPlaceholder::PostEditUndo()
```

AST · строки 76–84

```
78 Вызывает Super::PostEditUndo()
80 Если (OriginalObject.IsValid() && (GetPackage() != GetTransientPackage()))
82   Вызывает OnObjectCreated.Broadcast(this)
```

<a id="sym-1325032"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY(LogDemo)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1325033"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 46 · prototype

```
CSV_DEFINE_CATEGORY(Demo,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1325034"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 48 · prototype

```
CSV_DEFINE_CATEGORY(Demo,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1325035"></a>

## ConditionallyDisplayBurnInTime

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 111 · function

```
void ConditionallyDisplayBurnInTime(uint32 RecordedCL,float CurrentDemoTime)
```

AST · строки 111–117

```
113 Если (CVarWithDemoTimeBurnIn.GetValueOnAnyThread() != 0)
115   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.f, FColor::Red, FString::Printf(TEXT("Current CL: %u | Recorded CL: %u | Time: %f"), FEngineVersion::Current().GetChangelist(), RecordedCL, CurrentDemoTime), true, FVector2D(3.f, 3.f))
```

<a id="sym-1325036"></a>

## ShouldActorGoDormantForDemo

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 119 · function

```
bool ShouldActorGoDormantForDemo(const AActor * Actor,const UActorChannel * Channel)
```

AST · строки 119–128

```
121 Если ( Actor->NetDormancy <= DORM_Awake || !Channel || Channel->bPendingDormancy || Channel->Dormant )
124   Возвращает false
127 Возвращает true
```

<a id="sym-1325037"></a>

## DemoNetDriverRecordingPrivate::__anon0f5212d00102

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 157 · function

```
DemoNetDriverRecordingPrivate::__anon0f5212d00102(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 157–170

```
156 Захват лямбды — []
158 Если (World)
160   Если (UDemoNetDriver* Driver = World->GetDemoNetDriver())
162     Если (Params.Num() > 0)
164       Объявляет — const float TimeInMS = FCString::Atof(*Params[0]);
166       Вызывает Driver->SetMaxDesiredRecordTimeMS(TimeInMS)
```

<a id="sym-1325038"></a>

## DemoNetDriverRecordingPrivate::__anon0f5212d00202

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 177 · function

```
DemoNetDriverRecordingPrivate::__anon0f5212d00202(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 177–190

```
176 Захват лямбды — []
178 Если (World)
180   Если (UDemoNetDriver* Driver = World->GetDemoNetDriver())
182     Если (Params.Num() > 0)
184       Объявляет — const float TimeInMS = FCString::Atof(*Params[0]);
186       Вызывает Driver->SetCheckpointSaveMaxMSPerFrame(TimeInMS)
```

<a id="sym-1325039"></a>

## DemoNetDriverRecordingPrivate::__anon0f5212d00302

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 197 · function

```
DemoNetDriverRecordingPrivate::__anon0f5212d00302(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 197–210

```
196 Захват лямбды — []
198 Если (World)
200   Если (UDemoNetDriver* Driver = World->GetDemoNetDriver())
202     Если (Params.Num() > 0)
204       Объявляет — const bool bPrioritize = FCString::ToBool(*Params[0]);
206       Вызывает Driver->SetActorPrioritizationEnabled(bPrioritize)
```

<a id="sym-1325040"></a>

## DemoNetDriverRecordingPrivate::__anon0f5212d00402

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 217 · function

```
DemoNetDriverRecordingPrivate::__anon0f5212d00402(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 217–228

```
216 Захват лямбды — []
218 Если (World)
220   Если (UDemoNetDriver* Driver = World->GetDemoNetDriver())
222     Если (APlayerController* ViewerPC = GEngine->GetFirstLocalPlayerController(World))
224       Вызывает Driver->SetViewerOverride(ViewerPC)
```

<a id="sym-1325041"></a>

## DemoNetDriverRecordingPrivate::__anon0f5212d00502

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 236 · function

```
DemoNetDriverRecordingPrivate::__anon0f5212d00502(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 236–257

```
235 Захват лямбды — []
237 Если (World)
239   Если (UDemoNetDriver* Driver = World->GetDemoNetDriver())
241     Если (APlayerController* ViewerPC = GEngine->GetFirstLocalPlayerController(World))
243       Объявляет — int32 EventSize = 32;
245       Если (Params.Num() > 0)
247         Записывает в EventSize значение FCString::Atoi(*Params[0])
250       Объявляет — TArray<uint8> EventData;
251       Вызывает EventData.AddZeroed(EventSize)
253       Вызывает Driver->AddOrUpdateEvent(TEXT("Test"), TEXT("Test"), TEXT("Test"), EventData)
```

<a id="sym-1325042"></a>

## FDemoBudgetLogHelper::FDemoBudgetLogHelper

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 270 · function

```
FDemoBudgetLogHelper::FDemoBudgetLogHelper(FString && Identifier)
```

AST · строки 270–274

```
271 Инициализирует — : Identifier(MoveTemp(Identifier))
273 Вызывает ResetCounters()
```

<a id="sym-1325043"></a>

## FDemoBudgetLogHelper::NewFrame

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 276 · function

```
void FDemoBudgetLogHelper::NewFrame()
```

AST · строки 276–309

```
278 Если (FirstWarningTime != 0.f)
280   Операция — ++NumFrames
281   Записывает в bOverBudgetThisFrame значение false
283   Объявляет — const double Time = FPlatformTime::Seconds();
284   Если (Time - FirstWarningTime > DemoNetDriverRecordingPrivate::WarningTimeInterval)
286     Если (UE_LOG_ACTIVE(LogDemo, Log))
288       Объявляет — TArray<FString> LogLines;
289       Вызывает LogLines.Reserve((CATEGORY_COUNT * 2) + 1)
291       Вызывает LogLines.Emplace(FString::Printf(TEXT("%s: Recorded Frames: %d, Frames Over Budget: %d"), *Identifier, NumFrames, NumFramesOverBudget))
293       Цикл — for (int32 i = 0; i < CATEGORY_COUNT; ++i)
295         Вызывает LogLines.Emplace(FString::Printf(TEXT("Total number of over budget frames in category %d: %d"), i, NumFramesOverBudgetByCategory[i]))
297         Если (NumFramesOverBudgetByCategory[i] > 0)
299           Вызывает LogLines.Emplace(MoveTemp(LogSamplesByBudget[i]))
303       Вызывает UE_LOGF(LogDemo, Log, "%ls", *FString::Join(LogLines, TEXT("\n")))
306     Вызывает ResetCounters()
```

<a id="sym-1325044"></a>

## FDemoBudgetLogHelper::MarkFrameOverBudget

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 312 · function

```
void FDemoBudgetLogHelper::MarkFrameOverBudget(EBudgetCategory Category,::UE::Core::TCheckedFormatString<FString::FmtCharType,T...> Format,T...Args)
```

AST · строки 312–341

```
314 Если (!UE_LOG_ACTIVE(LogDemo, Log))
316   Завершает вызов без значения
319 Если (DemoNetDriverRecordingPrivate::WarningTimeInterval == 0.f)
321   Вызывает UE_LOGF(LogDemo, Log, "%ls", *FString::Printf(Format, Args...))
322   Завершает вызов без значения
325 Если (!bOverBudgetThisFrame)
327   Записывает в bOverBudgetThisFrame значение true
328   Операция — ++NumFramesOverBudget
330   Если (FirstWarningTime == 0.f)
332     Записывает в FirstWarningTime значение FPlatformTime::Seconds()
336 Операция — ++NumFramesOverBudgetByCategory[Category]
337 Если (LogSamplesByBudget[Category].IsEmpty())
339   Записывает в LogSamplesByBudget[Category] значение FString::Printf(Format, Args...)
```

<a id="sym-1325045"></a>

## FDemoBudgetLogHelper::ResetCounters

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 343 · function

```
void FDemoBudgetLogHelper::ResetCounters()
```

AST · строки 343–353

```
345 Записывает в NumFrames значение 0
346 Записывает в NumFramesOverBudget значение 0
347 Записывает в FirstWarningTime значение 0.f
348 Цикл — for (int32 i = 0; i < CATEGORY_COUNT; ++i)
350   Записывает в NumFramesOverBudgetByCategory[i] значение 0
351   Записывает в LogSamplesByBudget[i] значение FString()
```

<a id="sym-1325046"></a>

## FPendingTaskHelper::LoadCheckpoint

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 375 · function

```
bool FPendingTaskHelper::LoadCheckpoint(UDemoNetDriver * DemoNetDriver,const FGotoResult & GotoResult)
```

Возвращает результат DemoNetDriver->LoadCheckpoint с аргументами GotoResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает DemoNetDriver->LoadCheckpoint(GotoResult)
```

<a id="sym-1325047"></a>

## FPendingTaskHelper::FastForwardLevels

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 380 · function

```
bool FPendingTaskHelper::FastForwardLevels(UDemoNetDriver * DemoNetDriver,const FGotoResult & GotoResult)
```

Возвращает результат DemoNetDriver->FastForwardLevels с аргументами GotoResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает DemoNetDriver->FastForwardLevels(GotoResult)
```

<a id="sym-1325048"></a>

## FPendingTaskHelper::GetLastProcessedPacketTime

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 385 · function

```
float FPendingTaskHelper::GetLastProcessedPacketTime(UDemoNetDriver * DemoNetDriver)
```

AST · строки 385–388

```
387 Возвращает DemoNetDriver->LastProcessedPacketTime
```

<a id="sym-1325049"></a>

## FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 394 · prototype

```
FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex(FScopedAllowExistingChannelIndex &&)
```

Явное объявление · строки 394–394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1325050"></a>

## FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 395 · prototype

```
FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex(const FScopedAllowExistingChannelIndex &)
```

Явное объявление · строки 395–395

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1325051"></a>

## FScopedAllowExistingChannelIndex::operator =

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 396 · prototype

```
FScopedAllowExistingChannelIndex & FScopedAllowExistingChannelIndex::operator =(const FScopedAllowExistingChannelIndex &)
```

Явное объявление · строки 396–396

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1325052"></a>

## FScopedAllowExistingChannelIndex::operator =

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 397 · prototype

```
FScopedAllowExistingChannelIndex & FScopedAllowExistingChannelIndex::operator =(FScopedAllowExistingChannelIndex &&)
```

Явное объявление · строки 397–397

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1325053"></a>

## FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 399 · function

```
FScopedAllowExistingChannelIndex::FScopedAllowExistingChannelIndex(UNetConnection * InConnection)
```

AST · строки 399–406

```
399 Инициализирует — : Connection(InConnection)
402 Если (Connection.IsValid())
404   Вызывает Connection->SetAllowExistingChannelIndex(true)
```

<a id="sym-1325054"></a>

## FScopedAllowExistingChannelIndex::~FScopedAllowExistingChannelIndex

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 408 · function

```
FScopedAllowExistingChannelIndex::~FScopedAllowExistingChannelIndex()
```

AST · строки 408–414

```
410 Если (Connection.IsValid())
412   Вызывает Connection->SetAllowExistingChannelIndex(false)
```

<a id="sym-1325055"></a>

## FJumpToLiveReplayTask::FJumpToLiveReplayTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 423 · function

```
FJumpToLiveReplayTask::FJumpToLiveReplayTask(UDemoNetDriver * InDriver)
```

AST · строки 423–430

```
423 Инициализирует — : FQueuedReplayTask(InDriver)
425 Если (Driver.IsValid())
427   Записывает в InitialTotalDemoTime значение Driver->GetDemoTotalTime()
428   Записывает в TaskStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1325056"></a>

## FJumpToLiveReplayTask::StartTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 432 · function

```
void FJumpToLiveReplayTask::StartTask()
```

AST · строки 432–434

```
433 Пустое тело функции.
```

<a id="sym-1325057"></a>

## FJumpToLiveReplayTask::Tick

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 436 · function

```
bool FJumpToLiveReplayTask::Tick()
```

AST · строки 436–469

```
438 Если (!Driver.IsValid())
440   Возвращает true
443 Если (!Driver->GetReplayStreamer()->IsLive())
446   Возвращает true
450 Объявляет — const bool bHasNewReplayTime = (Driver->GetDemoTotalTime() != InitialTotalDemoTime);
453 Объявляет — const bool bTimeExpired = (FPlatformTime::Seconds() - TaskStartTime >= 15.0);
455 Если (bHasNewReplayTime || bTimeExpired)
457   Если (bTimeExpired)
459     Вызывает UE_LOGF(LogDemo, Warning, "FJumpToLiveReplayTask::Tick: Too much time since last live update.")
463   Вызывает Driver->JumpToEndOfLiveReplay()
464   Возвращает true
468 Возвращает false
```

<a id="sym-1325058"></a>

## FJumpToLiveReplayTask::GetName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 471 · function

```
FName FJumpToLiveReplayTask::GetName() const
```

AST · строки 471–474

```
473 Возвращает ReplayTaskNames::JumpToLiveReplayTask
```

<a id="sym-1325059"></a>

## FGotoTimeInSecondsTask::FGotoTimeInSecondsTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 484 · function

```
FGotoTimeInSecondsTask::FGotoTimeInSecondsTask(UDemoNetDriver * InDriver,const float InTimeInSeconds)
```

AST · строки 484–486

```
484 Инициализирует — : FQueuedReplayTask(InDriver), TimeInSeconds(InTimeInSeconds)
485 Пустое тело функции.
```

<a id="sym-1325060"></a>

## FGotoTimeInSecondsTask::StartTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 488 · function

```
void FGotoTimeInSecondsTask::StartTask()
```

AST · строки 488–511

```
490 Если (!Driver.IsValid())
492   Завершает вызов без значения
495 Вызывает check(!GotoResult.IsSet())
496 Вызывает check(!Driver->IsFastForwarding())
498 Записывает в OldTimeInSeconds значение Driver->GetDemoCurrentTime()
499 Вызывает Driver->SetDemoCurrentTime(TimeInSeconds)
502 Вызывает Driver->SetDemoCurrentTime(FMath::Clamp(Driver->GetDemoCurrentTime(), 0.0f, Driver->GetDemoTotalTime() - 0.01f))
504 Объявляет — EReplayCheckpointType CheckpointType = Driver->HasDeltaCheckpoints() ? EReplayCheckpointType::Delta : EReplayCheckpointType::Full;
507 Вызывает Driver->GetReplayStreamer()->GotoTimeInMS(Driver->GetDemoCurrentTimeInMS(), FGotoCallback::CreateSP(this, &FGotoTimeInSecondsTask::CheckpointReady), CheckpointType)
510 Вызывает Driver->PauseChannels(true)
```

<a id="sym-1325061"></a>

## FGotoTimeInSecondsTask::Tick

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 513 · function

```
bool FGotoTimeInSecondsTask::Tick()
```

AST · строки 513–539

```
515 Если (!Driver.IsValid())
518   Возвращает true
520 Иначе
520   Если (GotoResult.IsSet())
522     Если (!GotoResult->WasSuccessful())
524       Возвращает true
526     Иначе
526       Если (GotoResult->ExtraTimeMS > 0 && !Driver->GetReplayStreamer()->IsDataAvailable())
531         Возвращает false
535     Возвращает FPendingTaskHelper::LoadCheckpoint(Driver.Get(), GotoResult.GetValue())
538 Возвращает false
```

<a id="sym-1325062"></a>

## FGotoTimeInSecondsTask::GetName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 541 · function

```
FName FGotoTimeInSecondsTask::GetName() const
```

AST · строки 541–544

```
543 Возвращает ReplayTaskNames::GotoTimeInSecondsTask
```

<a id="sym-1325063"></a>

## FGotoTimeInSecondsTask::CheckpointReady

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 546 · function

```
void FGotoTimeInSecondsTask::CheckpointReady(const FGotoResult & Result)
```

AST · строки 546–566

```
548 Вызывает check(!GotoResult.IsSet())
549 Записывает в GotoResult значение Result
551 Если (!Driver.IsValid())
553   Завершает вызов без значения
556 Если (!Result.WasSuccessful())
558   Вызывает UE_LOGF(LogDemo, Warning, "FGotoTimeInSecondsTask::CheckpointReady: Failed to go to checkpoint.")
561   Вызывает Driver->SetDemoCurrentTime(OldTimeInSeconds)
564   Вызывает Driver->NotifyGotoTimeFinished(false)
```

<a id="sym-1325064"></a>

## FSkipTimeInSecondsTask::FSkipTimeInSecondsTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 577 · function

```
FSkipTimeInSecondsTask::FSkipTimeInSecondsTask(UDemoNetDriver * InDriver,const float InSecondsToSkip)
```

AST · строки 577–579

```
577 Инициализирует — : FQueuedReplayTask(InDriver), SecondsToSkip(InSecondsToSkip)
578 Пустое тело функции.
```

<a id="sym-1325065"></a>

## FSkipTimeInSecondsTask::StartTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 581 · function

```
void FSkipTimeInSecondsTask::StartTask()
```

AST с фрагментами · строки 581–597

```
583 Если (!Driver.IsValid())
585   Завершает вызов без значения
588 Вызывает check(!Driver->IsFastForwarding())
590 Объявляет — const uint32 TimeInMSToCheck = FMath::Clamp(Driver->GetDemoCurrentTimeInMS() + (uint32)(SecondsToSkip * 1000), (uint32)0, Driver->GetReplayStreamer()->GetTotalDemoTime());
592 Вызывает Driver->GetReplayStreamer()->SetHighPriorityTimeRange(Driver->GetDemoCurrentTimeInMS(), TimeInMSToCheck)
594 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Driver->SkipTimeInternal(SecondsToSkip, true, false);
596 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1325066"></a>

## FSkipTimeInSecondsTask::Tick

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 599 · function

```
bool FSkipTimeInSecondsTask::Tick()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 599–603

```
602 Возвращает true
```

<a id="sym-1325067"></a>

## FSkipTimeInSecondsTask::GetName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 605 · function

```
FName FSkipTimeInSecondsTask::GetName() const
```

AST · строки 605–608

```
607 Возвращает ReplayTaskNames::SkipTimeInSecondsTask
```

<a id="sym-1325068"></a>

## FFastForwardLevelsTask::FFastForwardLevelsTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 617 · function

```
FFastForwardLevelsTask::FFastForwardLevelsTask(UDemoNetDriver * InDriver)
```

AST · строки 617–619

```
617 Инициализирует — : FQueuedReplayTask( InDriver ), GotoTime(0), bSkipWork(false)
618 Пустое тело функции.
```

<a id="sym-1325069"></a>

## FFastForwardLevelsTask::StartTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 621 · function

```
void FFastForwardLevelsTask::StartTask()
```

AST · строки 621–654

```
623 Если (!Driver.IsValid())
625   Завершает вызов без значения
628 Вызывает check(!Driver->IsFastForwarding())
633 Если (Driver->GetNextQueuedTaskName() == ReplayTaskNames::GotoTimeInSecondsTask)
635   Записывает в bSkipWork значение true
637 Иначе
641   Объявляет — const float LastProcessedPacketTime = FPendingTaskHelper::GetLastProcessedPacketTime(Driver.Get());
642   Записывает в GotoTime значение LastProcessedPacketTime * 1000
644   Объявляет — EReplayCheckpointType CheckpointType = Driver->HasDeltaCheckpoints() ? EReplayCheckpointType::Delta : EReplayCheckpointType::Full;
646   Вызывает Driver->GetReplayStreamer()->GotoTimeInMS(GotoTime, FGotoCallback::CreateSP(this, &FFastForwardLevelsTask::CheckpointReady), CheckpointType)
648   Если (CVarFastForwardLevelsPausePlayback.GetValueOnAnyThread() != 0)
651     Вызывает Driver->PauseChannels(true)
```

<a id="sym-1325070"></a>

## FFastForwardLevelsTask::Tick

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 656 · function

```
bool FFastForwardLevelsTask::Tick()
```

AST · строки 656–689

```
658 Если (bSkipWork)
660   Возвращает true
662 Иначе
662   Если (!Driver.IsValid())
664     Возвращает true
666   Иначе
666     Если (GotoResult.IsSet())
669       Объявляет — const float LastProcessedPacketTime = FPendingTaskHelper::GetLastProcessedPacketTime(Driver.Get());
670       Объявляет — const uint32 AvailableDataEndTime = (CVarFastForwardLevelsPausePlayback.GetValueOnAnyThread() != 0) ? GotoTime : LastProcessedPacketTime * 1000;
672       Если (!GotoResult->WasSuccessful())
674         Возвращает true
680       Иначе
680         Если (GotoResult->ExtraTimeMS > 0 && !(Driver->GetReplayStreamer()->IsDataAvailable() && Driver->GetReplayStreamer()->IsDataAvailableForTimeRange(GotoTime - GotoResult->ExtraTimeMS, AvailableDataEndTime)))
682           Возвращает false
685       Возвращает FPendingTaskHelper::FastForwardLevels(Driver.Get(), GotoResult.GetValue())
688 Возвращает false
```

<a id="sym-1325071"></a>

## FFastForwardLevelsTask::GetName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 691 · function

```
FName FFastForwardLevelsTask::GetName() const
```

AST · строки 691–694

```
693 Возвращает ReplayTaskNames::FastForwardLevelsTask
```

<a id="sym-1325072"></a>

## FFastForwardLevelsTask::ShouldPausePlayback

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 696 · function

```
bool FFastForwardLevelsTask::ShouldPausePlayback() const
```

AST · строки 696–699

```
698 Возвращает (CVarFastForwardLevelsPausePlayback.GetValueOnAnyThread() != 0)
```

<a id="sym-1325073"></a>

## FFastForwardLevelsTask::CheckpointReady

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 701 · function

```
void FFastForwardLevelsTask::CheckpointReady(const FGotoResult & Result)
```

AST · строки 701–711

```
703 Вызывает check(!GotoResult.IsSet())
705 Записывает в GotoResult значение Result
707 Если (!Result.WasSuccessful())
709   Вызывает UE_LOGF(LogDemo, Warning, "FFastForwardLevelsTask::CheckpointReady: Failed to get checkpoint.")
```

<a id="sym-1325074"></a>

## UDemoNetDriver::InitDefaults

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 724 · function

```
void UDemoNetDriver::InitDefaults()
```

AST · строки 724–745

```
726 Записывает в DemoSessionID значение FGuid::NewGuid().ToString().ToLower()
727 Вызывает SetCurrentLevelIndex(0)
728 Записывает в bIsWaitingForHeaderDownload значение false
729 Записывает в bIsWaitingForStream значение false
730 Записывает в MaxArchiveReadPos значение 0
731 Записывает в bNeverApplyNetworkEmulationSettings значение true
732 Записывает в bSkipServerReplicateActors значение true
733 Записывает в bSkipClearVoicePackets значение true
734 Записывает в bSkipStartupActorRollback значение false
736 Если (!HasAnyFlags(RF_ClassDefaultObject))
738   Вызывает LevelIntervals.Reserve(512)
740   Вызывает ReplayHelper.PlaybackDemoHeader.SetDefaultNetworkVersions()
743 Записывает в RecordBuildConsiderAndPrioritizeTimeSlice значение CVarDemoMaximumRepPrioritizeTime.GetValueOnGameThread()
744 Записывает в RecordDestructionInfoReplicationTimeSlice значение DemoNetDriverRecordingPrivate::CVarDemoMaximumRecDestructionInfoTime.GetValueOnAnyThread()
```

<a id="sym-1325075"></a>

## UDemoNetDriver::UDemoNetDriver

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 747 · function

```
UDemoNetDriver::UDemoNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 747–751

```
748 Инициализирует — : Super(ObjectInitializer)
750 Вызывает InitDefaults()
```

<a id="sym-1325076"></a>

## UDemoNetDriver::UDemoNetDriver

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 753 · function

```
UDemoNetDriver::UDemoNetDriver(FVTableHelper & Helper)
```

AST · строки 753–757

```
754 Инициализирует — : Super(Helper)
756 Вызывает InitDefaults()
```

<a id="sym-1325077"></a>

## UDemoNetDriver::~UDemoNetDriver

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 759 · function

```
UDemoNetDriver::~UDemoNetDriver()
```

AST · строки 759–761

```
760 Пустое тело функции.
```

<a id="sym-1325078"></a>

## UDemoNetDriver::AddReplayTask

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 763 · function

```
void UDemoNetDriver::AddReplayTask(FQueuedReplayTask * NewTask)
```

AST · строки 763–774

```
765 Вызывает UE_LOGF(LogDemo, Verbose, "UDemoNetDriver::AddReplayTask. Name: %ls", *NewTask->GetName().ToString())
767 Вызывает QueuedReplayTasks.Emplace(NewTask)
770 Если (!IsAnyTaskPending())
772   Вызывает ProcessReplayTasks()
```

<a id="sym-1325079"></a>

## UDemoNetDriver::IsAnyTaskPending

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 776 · function

```
bool UDemoNetDriver::IsAnyTaskPending() const
```

AST · строки 776–779

```
778 Возвращает (QueuedReplayTasks.Num() > 0) || ActiveReplayTask.IsValid()
```

<a id="sym-1325080"></a>

## UDemoNetDriver::ClearReplayTasks

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 781 · function

```
void UDemoNetDriver::ClearReplayTasks()
```

AST · строки 781–786

```
783 Вызывает QueuedReplayTasks.Empty()
785 Записывает в ActiveReplayTask значение nullptr
```

<a id="sym-1325081"></a>

## UDemoNetDriver::ProcessReplayTasks

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 788 · function

```
bool UDemoNetDriver::ProcessReplayTasks()
```

AST · строки 788–824

```
793 Объявляет — TSharedPtr<FQueuedReplayTask> LocalActiveTask;
795 Если (!ActiveReplayTask.IsValid() && QueuedReplayTasks.Num() > 0)
798   Записывает в ActiveReplayTask значение QueuedReplayTasks[0]
799   Записывает в LocalActiveTask значение ActiveReplayTask
800   Вызывает QueuedReplayTasks.RemoveAt(0)
802   Вызывает UE_LOGF(LogDemo, Verbose, "UDemoNetDriver::ProcessReplayTasks. Name: %ls", *ActiveReplayTask->GetName().ToString())
805   Вызывает LocalActiveTask->StartTask()
809 Если (ActiveReplayTask.IsValid())
811   Записывает в LocalActiveTask значение ActiveReplayTask
813   Если (!LocalActiveTask->Tick())
816     Возвращает !LocalActiveTask->ShouldPausePlayback()
820   Записывает в ActiveReplayTask значение nullptr
823 Возвращает true
```

<a id="sym-1325082"></a>

## UDemoNetDriver::IsNamedTaskInQueue

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 826 · function

```
bool UDemoNetDriver::IsNamedTaskInQueue(const FName & Name) const
```

AST · строки 826–842

```
828 Если (ActiveReplayTask.IsValid() && ActiveReplayTask->GetName() == Name)
830   Возвращает true
833 Перебор — for (const TSharedRef<FQueuedReplayTask>& Task : QueuedReplayTasks)
835   Если (Task->GetName() == Name)
837     Возвращает true
841 Возвращает false
```

<a id="sym-1325083"></a>

## UDemoNetDriver::GetNextQueuedTaskName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 844 · function

```
FName UDemoNetDriver::GetNextQueuedTaskName() const
```

AST · строки 844–847

```
846 Возвращает QueuedReplayTasks.Num() > 0 ? QueuedReplayTasks[0]->GetName() : NAME_None
```

<a id="sym-1325084"></a>

## UDemoNetDriver::InitBase

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 849 · function

```
bool UDemoNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 849–910

```
851 Если (Super::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
853   Записывает в bChannelsArePaused значение false
854   Вызывает ResetElapsedTime()
855   Записывает в bIsFastForwarding значение false
856   Записывает в bIsFastForwardingForCheckpoint значение false
857   Записывает в bIsRestoringStartupActors значение false
858   Записывает в bWasStartStreamingSuccessful значение true
859   Записывает в SavedReplicatedWorldTimeSeconds значение 0.0
860   Записывает в SavedSecondsToSkip значение 0.0f
861   Записывает в MaxDesiredRecordTimeMS значение -1.0f
862   Записывает в ViewerOverride значение nullptr
863   Записывает в bPrioritizeActors значение false
864   Записывает в PlaybackPacketIndex значение 0
865   Записывает в CheckpointSaveMaxMSPerFrame значение -1.0f
867   Если (FParse::Param(FCommandLine::Get(), TEXT("skipreplayrollback")))
869     Записывает в bSkipStartupActorRollback значение true
872   Записывает в RecordBuildConsiderAndPrioritizeTimeSlice значение CVarDemoMaximumRepPrioritizeTime.GetValueOnAnyThread()
873   Записывает в RecordDestructionInfoReplicationTimeSlice значение DemoNetDriverRecordingPrivate::CVarDemoMaximumRecDestructionInfoTime.GetValueOnAnyThread()
875   Если (RelevantTimeout == 0.0f)
877     Записывает в RelevantTimeout значение 5.0f
880   Вызывает ResetDemoState()
882   Если (URL.HasOption(TEXT("MaxDesiredReplayRecordTimeMS")))
884     Записывает в MaxDesiredRecordTimeMS значение FCString::Atof(URL.GetOption(TEXT("MaxDesiredReplayRecordTimeMS="), nullptr))
887   Если (URL.HasOption(TEXT("CheckpointSaveMaxMSPerFrame")))
889     Записывает в CheckpointSaveMaxMSPerFrame значение FCString::Atof(URL.GetOption(TEXT("CheckpointSaveMaxMSPerFrame="), nullptr))
892   Если (URL.HasOption(TEXT("ActorPrioritizationEnabled")))
894     Записывает в bPrioritizeActors значение FCString::Atoi(URL.GetOption(TEXT("ActorPrioritizationEnabled="), nullptr)) != 0
897   Записывает в ReplayStreamer значение ReplayHelper.Init(URL)
899   Вызывает ReplayHelper.SetAnalyticsProvider(AnalyticsProvider)
900   Записывает в ReplayHelper.CheckpointSaveMaxMSPerFrame значение CheckpointSaveMaxMSPerFrame
903   Вызывает ReplayHelper.OnReplayRecordError.BindUObject(this, &UDemoNetDriver::NotifyDemoRecordFailure)
904   Вызывает ReplayHelper.OnReplayPlaybackError.BindUObject(this, &UDemoNetDriver::NotifyDemoPlaybackError)
906   Возвращает true
909 Возвращает false
```

<a id="sym-1325085"></a>

## UDemoNetDriver::FinishDestroy

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 912 · function

```
void UDemoNetDriver::FinishDestroy()
```

AST · строки 912–935

```
914 Если (!HasAnyFlags(RF_ClassDefaultObject))
917   Если (IsRecording() || IsPlaying())
919     Вызывает StopDemo()
923 Вызывает CleanUpSplitscreenConnections(true)
924 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
926 Вызывает ReplayHelper.OnReplayRecordError.Unbind()
927 Вызывает ReplayHelper.OnReplayPlaybackError.Unbind()
929 Если (World)
931   Вызывает World->RemoveOnActorDestroyedHandler(DelegateHandleActorPreDestroy)
934 Вызывает Super::FinishDestroy()
```

<a id="sym-1325086"></a>

## UDemoNetDriver::LowLevelGetNetworkNumber

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 937 · function

```
FString UDemoNetDriver::LowLevelGetNetworkNumber()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает FString()
```

<a id="sym-1325087"></a>

## UDemoNetDriver::ResetDemoState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 942 · function

```
void UDemoNetDriver::ResetDemoState()
```

AST · строки 942–960

```
944 Вызывает SetDemoCurrentTime(0.0f)
945 Вызывает SetDemoTotalTime(0.0f)
946 Записывает в LastProcessedPacketTime значение 0.0f
947 Записывает в PlaybackPacketIndex значение 0
949 Записывает в bIsFastForwarding значение false
950 Записывает в bIsFastForwardingForCheckpoint значение false
951 Записывает в bIsRestoringStartupActors значение false
952 Записывает в bWasStartStreamingSuccessful значение false
953 Записывает в bIsWaitingForHeaderDownload значение false
954 Записывает в bIsWaitingForStream значение false
955 Записывает в bIsFinalizingFastForward значение false
957 Вызывает PlaybackPackets.Empty()
959 Вызывает ReplayHelper.ResetState()
```

<a id="sym-1325088"></a>

## UDemoNetDriver::InitConnect

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 962 · function

```
bool UDemoNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 962–1037

```
964 Записывает в ReplayHelper.bRecording значение false
967 Если (!World || !World->GetGameInstance() || !InitBase(true, InNotify, ConnectURL, false, Error))
969   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::InitConnect)
970   Возвращает false
973 Вызывает GetNetGuidCache()->SetNetworkChecksumMode(FNetGUIDCache::ENetworkChecksumMode::SaveButIgnore)
975 Если (CVarForceDisableAsyncPackageMapLoading.GetValueOnGameThread() > 0)
977   Вызывает GetNetGuidCache()->SetAsyncLoadMode(FNetGUIDCache::EAsyncLoadMode::ForceDisable)
979 Иначе
981   Вызывает GetNetGuidCache()->SetAsyncLoadMode(FNetGUIDCache::EAsyncLoadMode::UseCVar)
985 Записывает в ServerConnection значение NewObject<UNetConnection>(GetTransientPackage(), UDemoNetConnection::StaticClass())
986 Вызывает ServerConnection->InitConnection(this, USOCK_Pending, ConnectURL, 1000000)
988 Объявляет — const TCHAR* const LevelPrefixOverrideOption = ConnectURL.GetOption(TEXT("LevelPrefixOverride="), nullptr);
989 Если (LevelPrefixOverrideOption)
991   Вызывает SetDuplicateLevelID(FCString::Atoi(LevelPrefixOverrideOption))
994 Если (GetDuplicateLevelID() == -1)
997   Объявляет — FLevelCollection* const SourceCollection = World->FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
998   Если (SourceCollection)
1000     Вызывает SourceCollection->SetDemoNetDriver(this)
1003 Иначе
1006   Объявляет — FLevelCollection* const DuplicateCollection = World->FindCollectionByType(ELevelCollectionType::DynamicDuplicatedLevels);
1007   Если (DuplicateCollection)
1009     Вызывает DuplicateCollection->SetDemoNetDriver(this)
1013 Записывает в bIsWaitingForStream значение true
1014 Записывает в bWasStartStreamingSuccessful значение true
1016 Записывает в ReplayHelper.ActiveReplayName значение ConnectURL.Map
1018 Объявляет — TArray<int32> UserIndices;
1019 Цикл — for (FLocalPlayerIterator LocalPlayerIt(GEngine, World); LocalPlayerIt; ++LocalPlayerIt)
1021   Если (*LocalPlayerIt)
1023     Вызывает UserIndices.Add(LocalPlayerIt->GetControllerId())
1027 Объявляет — FStartStreamingParameters Params;
1028 Записывает в Params.CustomName значение ConnectURL.Map
1029 Записывает в Params.DemoURL значение GetDemoURL()
1030 Записывает в Params.UserIndices значение MoveTemp(UserIndices)
1031 Записывает в Params.bRecord значение false
1032 Записывает в Params.ReplayVersion значение FNetworkVersion::GetReplayVersion()
1034 Вызывает GetReplayStreamer()->StartStreaming(Params, FStartStreamingCallback::CreateUObject(this, &UDemoNetDriver::ReplayStreamingReady))
1036 Возвращает bWasStartStreamingSuccessful
```

<a id="sym-1325089"></a>

## UDemoNetDriver::InitConnectInternal

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1039 · function

```
bool UDemoNetDriver::InitConnectInternal(FString & Error)
```

AST · строки 1039–1120

```
1041 Вызывает ResetDemoState()
1043 Если (!ReplayHelper.ReadPlaybackDemoHeader(Error))
1045   Возвращает false
1049 Вызывает ReplayHelper.SetPlaybackNetworkVersions(ServerConnection)
1052 Вызывает CreateInitialClientChannels()
1055 Объявляет — bool bAsyncLoadWorld = CVarDemoAsyncLoadWorld.GetValueOnGameThread() > 0;
1058 Объявляет — const TCHAR* const AsyncLoadWorldOverrideOption = ReplayHelper.DemoURL.GetOption(TEXT("AsyncLoadWorldOverride="), nullptr);
1059 Если (AsyncLoadWorldOverrideOption)
1061   Записывает в bAsyncLoadWorld значение FCString::ToBool(AsyncLoadWorldOverrideOption)
1065 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddUObject(this, &ThisClass::OnPostLoadMapWithWorld)
1067 Если (GetDuplicateLevelID() == -1)
1069   Если (bAsyncLoadWorld && World->WorldType != EWorldType::PIE)
1071     Записывает в ReplayHelper.LevelNamesAndTimes значение ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes
1074     Вызывает ProcessSeamlessTravel(0)
1076   Иначе
1079     Объявляет — FString LoadMapError;
1081     Объявляет — FURL LocalDemoURL;
1082     Записывает в LocalDemoURL.Map значение ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes[0].LevelName
1084     Если (!GEngine->MakeSureMapNameIsValid(LocalDemoURL.Map))
1086       Вызывает ReplayHelper.NotifyReplayError(EReplayResult::LoadMap)
1087       Возвращает false
1090     Объявляет — FWorldContext * WorldContext = GEngine->GetWorldContextFromWorld(World);
1092     Если (WorldContext == nullptr)
1094       Записывает в Error значение FString::Printf(TEXT("No world context"))
1095       Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::InitConnect: %ls", *Error)
1096       Вызывает ReplayHelper.NotifyReplayError(EReplayResult::InitConnect)
1097       Возвращает false
1100     Вызывает World->ClearDemoNetDriver()
1101     Вызывает SetWorld(nullptr)
1103     Объявляет — auto NewPendingNetGame = NewObject<UDemoPendingNetGame>();
1106     Вызывает NewPendingNetGame->SetDemoNetDriver(this)
1107     Записывает в NewPendingNetGame->URL значение LocalDemoURL
1108     Записывает в NewPendingNetGame->bSuccessfullyConnected значение true
1110     Записывает в WorldContext->PendingNetGame значение NewPendingNetGame
1113 Иначе
1115   Вызывает ReplayHelper.ResetLevelStatuses()
1116   Вызывает ReplayHelper.ResetLevelMap()
1119 Возвращает true
```

<a id="sym-1325090"></a>

## UDemoNetDriver::InitListen

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1122 · function

```
bool UDemoNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 1122–1159

```
1124 Записывает в ReplayHelper.bRecording значение true
1126 Если (!InitBase(false, InNotify, ListenURL, bReuseAddressAndPort, Error))
1128   Возвращает false
1131 Вызывает check(World != nullptr)
1133 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
1135 Если (!WorldSettings)
1137   Записывает в Error значение TEXT("No WorldSettings!!")
1138   Возвращает false
1142 Объявляет — UDemoNetConnection* Connection = NewObject<UDemoNetConnection>();
1143 Вызывает Connection->InitConnection(this, USOCK_Open, ListenURL, 1000000)
1145 Вызывает AddClientConnection(Connection)
1147 Вызывает Connection->SetClientWorldPackageName(World->GetOutermost()->GetFName())
1151 Записывает в BudgetLogHelper значение MakeUnique<FDemoBudgetLogHelper>(NetDriverName.ToString())
1153 Вызывает ReplayHelper.StartRecording(Connection)
1156 Вызывает SpawnDemoRecSpectator(Connection, ListenURL)
1158 Возвращает true
```

<a id="sym-1325091"></a>

## UDemoNetDriver::NotifyStreamingLevelUnload

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1161 · function

```
void UDemoNetDriver::NotifyStreamingLevelUnload(ULevel * InLevel)
```

AST · строки 1161–1178

```
1163 Если (InLevel && !InLevel->bClientOnlyVisible && HasLevelStreamingFixes() && IsPlaying())
1165   Объявляет — const FName FilterLevelName = InLevel->GetOutermost()->GetFName();
1168   Цикл — for (TMap<FString, FRollbackNetStartupActorInfo>::TIterator RollbackIt = RollbackNetStartupActors.CreateIterator(); RollbackIt; ++RollbackIt)
1170     Если (RollbackIt.Value().LevelName == FilterLevelName)
1172       Вызывает RollbackIt.RemoveCurrent()
1177 Вызывает Super::NotifyStreamingLevelUnload(InLevel)
```

<a id="sym-1325092"></a>

## UDemoNetDriver::OnPostLoadMapWithWorld

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1180 · function

```
void UDemoNetDriver::OnPostLoadMapWithWorld(UWorld * InWorld)
```

AST · строки 1180–1205

```
1182 Если (InWorld != nullptr && InWorld == World)
1184   Если (HasLevelStreamingFixes())
1186     Если (IsPlaying())
1188       Вызывает ReplayHelper.ResetLevelStatuses()
1190     Иначе
1192       Вызывает ReplayHelper.ClearLevelStreamingState()
1196   Если (IsPlaying())
1198     Вызывает ReplayHelper.ResetLevelMap()
1200   Иначе
1202     Вызывает ReplayHelper.ClearLevelMap()
```

<a id="sym-1325093"></a>

## UDemoNetDriver::DiffActorProperties

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1207 · function

```
void UDemoNetDriver::DiffActorProperties(UActorChannel * const ActorChannel)
```

AST · строки 1207–1241

```
1209 Если (!ActorChannel || !ActorChannel->GetActor())
1211   Завершает вызов без значения
1214 Объявляет — auto DiffObjectProperties = [](const FObjectReplicator& ObjectReplicator) { if (const UObject* const ReplicatedObject = ObjectReplicator.GetObject()) { FReceivingRepState* const ReceivingRepState = ObjectReplicator.RepState->GetReceivingRepState(); const FRepShadowDataBuffer ShadowData(ReceivingRepState->StaticBuffer.GetData()); const FConstRepObjectDataBuffer RepObjectData(ReplicatedObject); ObjectReplicator.RepLayout->DiffProperties(&(ReceivingRepState->RepNotifies), ShadowData, RepObjectData, EDiffPropertiesFlags::Sync); } };
1227 Объявляет — const FObjectReplicator& ActorReplicator = ActorChannel->GetActorReplicationData();
1228 Вызывает DiffObjectProperties(ActorReplicator)
1231 Перебор — for (const auto& ReplicatorPair : ActorChannel->ReplicationMap)
1233   Объявляет — const FObjectReplicator& ObjectReplicator = ReplicatorPair.Value.Get();
1235   Если (ActorReplicator.GetObject() == ObjectReplicator.GetObject())
1237     Переходит к следующей итерации — continue;
1239   Вызывает DiffObjectProperties(ObjectReplicator)
```

<a id="sym-1325094"></a>

## UDemoNetDriver::DiffActorProperties::__anon0f5212d00602

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1215 · function

```
UDemoNetDriver::DiffActorProperties::__anon0f5212d00602(const FObjectReplicator& ObjectReplicator)
```

Лямбда AST · строки 1215–1224

```
1214 Захват лямбды — []
1216 Если (const UObject* const ReplicatedObject = ObjectReplicator.GetObject())
1218   Объявляет — FReceivingRepState* const ReceivingRepState = ObjectReplicator.RepState->GetReceivingRepState();
1219   Объявляет — const FRepShadowDataBuffer ShadowData(ReceivingRepState->StaticBuffer.GetData());
1220   Объявляет — const FConstRepObjectDataBuffer RepObjectData(ReplicatedObject);
1222   Вызывает ObjectReplicator.RepLayout->DiffProperties(&(ReceivingRepState->RepNotifies), ShadowData, RepObjectData, EDiffPropertiesFlags::Sync)
```

<a id="sym-1325095"></a>

## UDemoNetDriver::ContinueListen

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1243 · function

```
bool UDemoNetDriver::ContinueListen(FURL & ListenURL)
```

AST · строки 1243–1268

```
1245 Если (IsRecording() && ensure(IsRecordingPaused()))
1247   Вызывает SetCurrentLevelIndex(GetCurrentLevelIndex() + 1)
1249   Вызывает PauseRecording(false)
1252   Если (SpectatorController != nullptr)
1254     Записывает в SpectatorController->Player значение nullptr
1255     Вызывает World->DestroyActor(SpectatorController, true)
1256     Вызывает SpectatorControllers.Empty()
1257     Записывает в SpectatorController значение nullptr
1260   Вызывает SpawnDemoRecSpectator(ClientConnections[0], ListenURL)
1264   Вызывает SetLastCheckpointTime(-1 * CVarCheckpointUploadDelayInSeconds.GetValueOnGameThread())
1265   Возвращает true
1267 Возвращает false
```

<a id="sym-1325096"></a>

## UDemoNetDriver::IsRecording

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1270 · function

```
bool UDemoNetDriver::IsRecording() const
```

AST · строки 1270–1273

```
1272 Возвращает ClientConnections.Num() > 0 && ClientConnections[0] != nullptr && ClientConnections[0]->GetConnectionState() != USOCK_Closed
```

<a id="sym-1325097"></a>

## UDemoNetDriver::IsPlaying

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1275 · function

```
bool UDemoNetDriver::IsPlaying() const
```

AST · строки 1275–1279

```
1278 Возвращает IsLoadingCheckpoint() || (ServerConnection != nullptr && ServerConnection->GetConnectionState() != USOCK_Closed)
```

<a id="sym-1325098"></a>

## UDemoNetDriver::IsServer

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1281 · function

```
bool UDemoNetDriver::IsServer() const
```

AST · строки 1281–1284

```
1283 Возвращает (ServerConnection == nullptr) || IsRecording()
```

<a id="sym-1325099"></a>

## UDemoNetDriver::ShouldTickFlushAsyncEndOfFrame

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1286 · function

```
bool UDemoNetDriver::ShouldTickFlushAsyncEndOfFrame() const
```

AST · строки 1286–1289

```
1288 Возвращает GEngine && GEngine->ShouldDoAsyncEndOfFrameTasks() && CVarDemoClientRecordAsyncEndOfFrame.GetValueOnAnyThread() != 0 && World && World->IsRecordingClientReplay()
```

<a id="sym-1325100"></a>

## UDemoNetDriver::TickFlush

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1291 · function

```
void UDemoNetDriver::TickFlush(float DeltaSeconds)
```

AST · строки 1291–1297

```
1293 Если (!ShouldTickFlushAsyncEndOfFrame())
1295   Вызывает TickFlushInternal(DeltaSeconds)
```

<a id="sym-1325101"></a>

## UDemoNetDriver::PostTickFlush

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1299 · function

```
void UDemoNetDriver::PostTickFlush()
```

AST · строки 1299–1316

```
1301 Вызывает Super::PostTickFlush()
1304 Если (PendingRecordFailure.IsSet())
1306   Если (World)
1308     Если (UGameInstance* GameInstance = World->GetGameInstance())
1310       Вызывает GameInstance->HandleDemoRecordFailure(PendingRecordFailure.GetValue().GetResult())
1314   Вызывает PendingRecordFailure.Reset()
```

<a id="sym-1325102"></a>

## UDemoNetDriver::TickFlushAsyncEndOfFrame

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1318 · function

```
void UDemoNetDriver::TickFlushAsyncEndOfFrame(float DeltaSeconds)
```

AST · строки 1318–1325

```
1320 Если (ShouldTickFlushAsyncEndOfFrame())
1322   Вызывает TickFlushInternal(DeltaSeconds)
1323   Вызывает SetIsInTick(false)
```

<a id="sym-1325103"></a>

## UDemoNetDriver::TickFlushInternal

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1330 · function

```
void UDemoNetDriver::TickFlushInternal(float DeltaSeconds)
```

AST · строки 1330–1414

```
1332 Вызывает LLM_SCOPE(ELLMTag::Replays)
1333 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(DemoRecording)
1335 Записывает в GTickFlushDemoDriverTimeSeconds значение 0.0
1336 Объявляет — FSimpleScopeSecondsCounter ScopedTimer(GTickFlushDemoDriverTimeSeconds);
1339 Объявляет — const int32 FoundCollectionIndex = World ? World->GetLevelCollections().IndexOfByPredicate([this](const FLevelCollection& Collection) { return Collection.GetDemoNetDriver() == this; }) : INDEX_NONE;
1344 Объявляет — FScopedLevelCollectionContextSwitch LCSwitch(FoundCollectionIndex, World);
1346 Вызывает Super::TickFlush(DeltaSeconds)
1348 Если (!IsRecording() || bIsWaitingForStream)
1351   Завершает вызов без значения
1354 Объявляет — TSharedPtr<INetworkReplayStreamer> Streamer = GetReplayStreamer();
1356 Если (UE::Net::EHandleNetResult::Handled == Streamer->HandleLastError(ReplayHelper.ResultManager))
1358   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::StreamerError)
1359   Завершает вызов без значения
1362 Если (IsRecordingPaused())
1364   Завершает вызов без значения
1367 Объявляет — FArchive* FileAr = Streamer->GetStreamingArchive();
1369 Если (FileAr == nullptr)
1371   Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::TickFlush: FileAr == nullptr")
1372   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::MissingArchive)
1373   Завершает вызов без значения
1376 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Net replay record time"), STAT_ReplayRecordTime, STATGROUP_Net)
1378 Объявляет — const double StartTime = FPlatformTime::Seconds();
1380 Вызывает TickDemoRecord(DeltaSeconds)
1382 Объявляет — const double EndTime = FPlatformTime::Seconds();
1384 Объявляет — const double RecordTotalTime = (EndTime - StartTime);
1387 Вызывает ConditionallyDisplayBurnInTime(FEngineVersion::Current().GetChangelist(), GetDemoCurrentTime())
1389 Записывает в MaxRecordTime значение FMath::Max(MaxRecordTime, RecordTotalTime)
1391 Обновляет AccumulatedRecordTime операцией += с RecordTotalTime
1393 Операция — RecordCountSinceFlush++
1395 Объявляет — const double DemoElapsedTime = EndTime - LastRecordAvgFlush;
1397 Объявляет — const double AVG_FLUSH_TIME_IN_SECONDS = 2;
1399 Если (DemoElapsedTime > AVG_FLUSH_TIME_IN_SECONDS && RecordCountSinceFlush > 0)
1401   Объявляет — const float AvgTimeMS = (AccumulatedRecordTime / RecordCountSinceFlush) * 1000;
1402   Объявляет — const float MaxRecordTimeMS = MaxRecordTime * 1000;
1404   Если (AvgTimeMS > 8.0f)
1406     Вызывает UE_LOGF(LogDemo, Verbose, "UDemoNetDriver::TickFlush: SLOW FRAME. Avg: %2.2f, Max: %2.2f, Actors: %i", AvgTimeMS, MaxRecordTimeMS, GetNetworkObjectList().GetActiveObjects().Num())
1409   Записывает в LastRecordAvgFlush значение EndTime
1410   Записывает в AccumulatedRecordTime значение 0
1411   Записывает в MaxRecordTime значение 0
1412   Записывает в RecordCountSinceFlush значение 0
```

<a id="sym-1325104"></a>

## UDemoNetDriver::TickFlushInternal::__anon0f5212d00702

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1340 · function

```
UDemoNetDriver::TickFlushInternal::__anon0f5212d00702(const FLevelCollection& Collection)
```

Лямбда AST · строки 1340–1342

```
1339 Захват лямбды — [this]
1341 Возвращает Collection.GetDemoNetDriver() == this
```

<a id="sym-1325105"></a>

## UDemoNetDriver::TickDispatch

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1416 · function

```
void UDemoNetDriver::TickDispatch(float DeltaSeconds)
```

AST · строки 1416–1509

```
1418 Вызывает LLM_SCOPE(ELLMTag::Replays)
1421 Объявляет — const int32 FoundCollectionIndex = World ? World->GetLevelCollections().IndexOfByPredicate([this](const FLevelCollection& Collection) { return Collection.GetDemoNetDriver() == this; }) : INDEX_NONE;
1426 Объявляет — FScopedLevelCollectionContextSwitch LCSwitch(FoundCollectionIndex, World);
1428 Вызывает Super::TickDispatch(DeltaSeconds)
1430 Если (!IsPlaying() || bIsWaitingForStream)
1433   Завершает вызов без значения
1436 Если (UE::Net::EHandleNetResult::Handled == GetReplayStreamer()->HandleLastError(ReplayHelper.ResultManager))
1438   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::StreamerError)
1439   Завершает вызов без значения
1442 Объявляет — FArchive* FileAr = GetReplayStreamer()->GetStreamingArchive();
1443 Если (FileAr == nullptr)
1445   Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::TickDispatch: FileAr == nullptr")
1446   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::MissingArchive)
1447   Завершает вызов без значения
1450 Если (!HasLevelStreamingFixes())
1453   Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
1455     Если (StreamingLevel && StreamingLevel->ShouldBeLoaded() && (!StreamingLevel->IsLevelLoaded() || !StreamingLevel->GetLoadedLevel()->GetOutermost()->IsFullyLoaded() || !StreamingLevel->IsLevelVisible()))
1458       Завершает вызов без значения
1463 Если (CVarDemoTimeDilation.GetValueOnGameThread() >= 0.0f)
1465   Записывает в World->GetWorldSettings()->DemoPlayTimeDilation значение CVarDemoTimeDilation.GetValueOnGameThread()
1469 Записывает в DeltaSeconds значение FReplayHelper::GetClampedDeltaSeconds( World, DeltaSeconds )
1473 Перебор — for (APlayerController* CurSpectatorController : SpectatorControllers)
1475   Если (CurSpectatorController == nullptr)
1477     Переходит к следующей итерации — continue;
1480   Если ( World->GetWorldSettings()->DemoPlayTimeDilation > UE_KINDA_SMALL_NUMBER )
1482     Записывает в CurSpectatorController->CustomTimeDilation значение 1.0f / World->GetWorldSettings()->DemoPlayTimeDilation
1484   Иначе
1486     Записывает в CurSpectatorController->CustomTimeDilation значение 1.0f
1489   Если (CurSpectatorController->GetSpectatorPawn() != nullptr)
1491     Записывает в CurSpectatorController->GetSpectatorPawn()->CustomTimeDilation значение CurSpectatorController->CustomTimeDilation
1493     Записывает в CurSpectatorController->GetSpectatorPawn()->PrimaryActorTick.bTickEvenWhenPaused значение true
1495     Объявляет — USpectatorPawnMovement* SpectatorMovement = Cast<USpectatorPawnMovement>(CurSpectatorController->GetSpectatorPawn()->GetMovementComponent());
1497     Если ( SpectatorMovement )
1500       Записывает в SpectatorMovement->PrimaryComponentTick.bTickEvenWhenPaused значение true
1505 Вызывает TickDemoPlayback(DeltaSeconds)
1508 Вызывает ConditionallyDisplayBurnInTime(ReplayHelper.PlaybackDemoHeader.EngineVersion.GetChangelist(), LastProcessedPacketTime)
```

<a id="sym-1325106"></a>

## UDemoNetDriver::TickDispatch::__anon0f5212d00802

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1422 · function

```
UDemoNetDriver::TickDispatch::__anon0f5212d00802(const FLevelCollection& Collection)
```

Лямбда AST · строки 1422–1424

```
1421 Захват лямбды — [this]
1423 Возвращает Collection.GetDemoNetDriver() == this
```

<a id="sym-1325107"></a>

## UDemoNetDriver::ProcessRemoteFunction

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1511 · function

```
void UDemoNetDriver::ProcessRemoteFunction(AActor * Actor,UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack,UObject * SubObject)
```

AST с фрагментами · строки 1511–1539

```
1513 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1514   Объявляет — bool bBlockSendRPC = false;
1516   Вызывает SendRPCDel.ExecuteIfBound(Actor, Function, Parameters, OutParms, Stack, SubObject, bBlockSendRPC)
1518   Если (!bBlockSendRPC)
1518     Операция — 
1521 Если (IsRecording())
1523   Объявляет — const bool bRecordRPC = DemoNetDriverRecordingPrivate::RecordUnicastRPCs ? ShouldReplicateFunction(Actor, Function) : EnumHasAnyFlags(Function->FunctionFlags, FUNC_NetMulticast);
1525   Если (bRecordRPC)
1527     Объявляет — const bool bIsRelevant = !Actor->bOnlyRelevantToOwner || (Actor->GetNetDriverName() == NetDriverName);
1529     Если (bIsRelevant)
1532       Объявляет — FScopedActorRoleSwap RoleSwap(Actor);
1534       Вызывает InternalProcessRemoteFunction(Actor, SubObject, ClientConnections[0], Function, Parameters, OutParms, Stack, IsServer())
```

<a id="sym-1325108"></a>

## UDemoNetDriver::ShouldClientDestroyTearOffActors

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1541 · function

```
bool UDemoNetDriver::ShouldClientDestroyTearOffActors() const
```

AST · строки 1541–1549

```
1543 Если (CVarDemoFastForwardDestroyTearOffActors.GetValueOnGameThread() != 0)
1545   Возвращает bIsFastForwarding
1548 Возвращает false
```

<a id="sym-1325109"></a>

## UDemoNetDriver::ShouldSkipRepNotifies

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1551 · function

```
bool UDemoNetDriver::ShouldSkipRepNotifies() const
```

AST · строки 1551–1559

```
1553 Если (CVarDemoFastForwardSkipRepNotifies.GetValueOnAnyThread() != 0)
1555   Возвращает bIsFastForwarding
1558 Возвращает false
```

<a id="sym-1325110"></a>

## UDemoNetDriver::StopDemo

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1561 · function

```
void UDemoNetDriver::StopDemo()
```

AST · строки 1561–1600

```
1563 Если (!IsRecording() && !IsPlaying())
1565   Вызывает UE_LOGF(LogDemo, Log, "StopDemo: No demo is playing")
1566   Вызывает ClearReplayTasks()
1567   Вызывает ReplayHelper.ActiveReplayName.Empty()
1568   Вызывает ResetDemoState()
1569   Завершает вызов без значения
1572 Вызывает UE_LOGF(LogDemo, Log, "StopDemo: Demo %ls stopped at frame %d", *ReplayHelper.DemoURL.Map, GetDemoFrameNum())
1574 Если (!ServerConnection)
1577   Если (ClientConnections.Num() > 0 && ClientConnections[0] != nullptr)
1579     Вызывает ClientConnections[0]->Close()
1582 Иначе
1585   Вызывает ServerConnection->FlushNet()
1587   Вызывает ServerConnection->SetConnectionState(USOCK_Closed)
1588   Вызывает ServerConnection->Close()
1591 Вызывает ReplayHelper.StopReplay()
1593 Вызывает SpectatorControllers.Empty()
1594 Записывает в SpectatorController значение nullptr
1596 Вызывает ClearReplayTasks()
1597 Вызывает ResetDemoState()
1599 Вызывает check(!IsRecording() && !IsPlaying())
```

<a id="sym-1325111"></a>

## UDemoNetDriver::DemoReplicateActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1606 · function

```
bool UDemoNetDriver::DemoReplicateActor(AActor * Actor,UNetConnection * Connection,bool bMustReplicate)
```

Возвращает результат ReplayHelper.ReplicateActor с аргументами Actor, Connection, bMustReplicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1606–1609

```
1608 Возвращает ReplayHelper.ReplicateActor(Actor, Connection, bMustReplicate)
```

<a id="sym-1325112"></a>

## UDemoNetDriver::AddEvent

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1611 · function

```
void UDemoNetDriver::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

AST · строки 1611–1614

```
1613 Вызывает AddOrUpdateEvent(FString(), Group, Meta, Data)
```

<a id="sym-1325113"></a>

## UDemoNetDriver::AddOrUpdateEvent

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1616 · function

```
void UDemoNetDriver::AddOrUpdateEvent(const FString & Name,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

Передаёт управление ReplayHelper.AddOrUpdateEvent с аргументами Name, Group, Meta, Data. Сам вызов записан как отдельная инструкция.

AST · строки 1616–1619

```
1618 Вызывает ReplayHelper.AddOrUpdateEvent(Name, Group, Meta, Data)
```

<a id="sym-1325114"></a>

## UDemoNetDriver::EnumerateEvents

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1621 · function

```
void UDemoNetDriver::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1621–1627

```
1623 Если (ReplayHelper.ReplayStreamer.IsValid())
1625   Вызывает ReplayHelper.ReplayStreamer->EnumerateEvents(Group, Delegate)
```

<a id="sym-1325115"></a>

## UDemoNetDriver::RequestEventData

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1629 · function

```
void UDemoNetDriver::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 1629–1635

```
1631 Если (ReplayHelper.ReplayStreamer.IsValid())
1633   Вызывает ReplayHelper.ReplayStreamer->RequestEventData(EventID, Delegate)
```

<a id="sym-1325116"></a>

## UDemoNetDriver::EnumerateEventsForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1637 · function

```
void UDemoNetDriver::EnumerateEventsForActiveReplay(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1637–1643

```
1639 Если (ReplayHelper.ReplayStreamer.IsValid())
1641   Вызывает ReplayHelper.ReplayStreamer->EnumerateEvents(GetActiveReplayName(), Group, Delegate)
```

<a id="sym-1325117"></a>

## UDemoNetDriver::EnumerateEventsForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1645 · function

```
void UDemoNetDriver::EnumerateEventsForActiveReplay(const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

AST · строки 1645–1651

```
1647 Если (ReplayHelper.ReplayStreamer.IsValid())
1649   Вызывает ReplayHelper.ReplayStreamer->EnumerateEvents(GetActiveReplayName(), Group, UserIndex, Delegate)
```

<a id="sym-1325118"></a>

## UDemoNetDriver::RequestEventDataForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1653 · function

```
void UDemoNetDriver::RequestEventDataForActiveReplay(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

AST · строки 1653–1659

```
1655 Если (ReplayHelper.ReplayStreamer.IsValid())
1657   Вызывает ReplayHelper.ReplayStreamer->RequestEventData(GetActiveReplayName(), EventID, Delegate)
```

<a id="sym-1325119"></a>

## UDemoNetDriver::RequestEventDataForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1661 · function

```
void UDemoNetDriver::RequestEventDataForActiveReplay(const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

AST · строки 1661–1667

```
1663 Если (ReplayHelper.ReplayStreamer.IsValid())
1665   Вызывает ReplayHelper.ReplayStreamer->RequestEventData(GetActiveReplayName(), EventID, UserIndex, Delegate)
```

<a id="sym-1325120"></a>

## UDemoNetDriver::RequestEventGroupDataForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1669 · function

```
void UDemoNetDriver::RequestEventGroupDataForActiveReplay(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1669–1675

```
1671 Если (ReplayHelper.ReplayStreamer.IsValid())
1673   Вызывает ReplayHelper.ReplayStreamer->RequestEventGroupData(GetActiveReplayName(), Group, Delegate)
```

<a id="sym-1325121"></a>

## UDemoNetDriver::RequestEventGroupDataForActiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1677 · function

```
void UDemoNetDriver::RequestEventGroupDataForActiveReplay(const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

AST · строки 1677–1683

```
1679 Если (ReplayHelper.ReplayStreamer.IsValid())
1681   Вызывает ReplayHelper.ReplayStreamer->RequestEventGroupData(GetActiveReplayName(), Group, UserIndex, Delegate)
```

<a id="sym-1325122"></a>

## FReplayViewer::FReplayViewer

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1693 · function

```
FReplayViewer::FReplayViewer(const UNetConnection * Connection)
```

AST · строки 1693–1698

```
1693 Инициализирует — : Viewer(Connection->PlayerController ? Connection->PlayerController : Connection->OwningActor), ViewTarget(Connection->PlayerController ? Connection->PlayerController->GetViewTarget() : ToRawPtr(Connection->OwningActor))
1697 Записывает в Location значение ViewTarget ? ViewTarget->GetActorLocation() : FVector::ZeroVector
```

<a id="sym-1325123"></a>

## FRepActorsParams::FRepActorsParams

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1708 · prototype

```
FRepActorsParams::FRepActorsParams(FRepActorsParams &&)
```

Явное объявление · строки 1708–1708

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1325124"></a>

## FRepActorsParams::FRepActorsParams

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1709 · prototype

```
FRepActorsParams::FRepActorsParams(const FRepActorsParams &)
```

Явное объявление · строки 1709–1709

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1325125"></a>

## FRepActorsParams::operator =

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1710 · prototype

```
FRepActorsParams & FRepActorsParams::operator =(const FRepActorsParams &)
```

Явное объявление · строки 1710–1710

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1325126"></a>

## FRepActorsParams::operator =

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1711 · prototype

```
FRepActorsParams & FRepActorsParams::operator =(FRepActorsParams &&)
```

Явное объявление · строки 1711–1711

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1325127"></a>

## FRepActorsParams::FRepActorsParams

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1713 · function

```
FRepActorsParams::FRepActorsParams(UDemoNetConnection * InConnection,const bool bInUseAdaptiveNetFrequency,const bool bInDoFindActorChannel,const bool bInDoCheckDormancy,const float InMinRecordHz,const float InMaxRecordHz,const float InServerTickTime,const double InReplicationStartTimeSeconds,const double InTimeLimitSeconds,const double InDestructionInfoTimeLimitSeconds)
```

AST · строки 1713–1730

```
1715 Инициализирует — : Connection(InConnection), bUseAdapativeNetFrequency(bInUseAdaptiveNetFrequency), bDoFindActorChannel(bInDoFindActorChannel), bDoCheckDormancy(bInDoCheckDormancy), NumActorsReplicated(0), NumDestructionInfosReplicated(0), MinRecordHz(InMinRecordHz), MaxRecordHz(InMaxRecordHz), ServerTickTime(InServerTickTime), ReplicationStartTimeSeconds(InReplicationStartTimeSeconds), TimeLimitSeconds(InTimeLimitSeconds), DestructionInfoTimeLimitSeconds(InDestructionInfoTimeLimitSeconds), TotalDestructionInfoRecordTime(0.0)
1729 Пустое тело функции.
```

<a id="sym-1325128"></a>

## UDemoNetDriver::TickDemoRecord

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1747 · function

```
void UDemoNetDriver::TickDemoRecord(float DeltaSeconds)
```

AST · строки 1747–1782

```
1749 Если (!IsRecording() || IsRecordingPaused())
1751   Завершает вызов без значения
1754 Вызывает CSV_SCOPED_TIMING_STAT(Demo, DemoRecordTime)
1757 Вызывает SetDemoCurrentTime(GetDemoCurrentTime() + FReplayHelper::GetClampedDeltaSeconds(World, DeltaSeconds))
1759 Вызывает ReplayHelper.ReplayStreamer->UpdateTotalDemoTime(GetDemoCurrentTimeInMS())
1761 Если (ReplayHelper.GetCheckpointSaveState() != FReplayHelper::ECheckpointSaveState::Idle)
1764   Вызывает ReplayHelper.TickCheckpoint(ClientConnections[0])
1765   Завершает вызов без значения
1767 Иначе
1769   Вызывает TickDemoRecordFrame(DeltaSeconds)
1772   Если (CVarEnableCheckpoints.GetValueOnAnyThread() == 1)
1774     Вызывает check(ReplayHelper.GetCheckpointSaveState() == FReplayHelper::ECheckpointSaveState::Idle)
1776     Если (ReplayHelper.ShouldSaveCheckpoint())
1778       Вызывает ReplayHelper.SaveCheckpoint(ClientConnections[0])
```

<a id="sym-1325129"></a>

## UDemoNetDriver::BuildSortedLevelPriorityOnLevels

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1784 · function

```
void UDemoNetDriver::BuildSortedLevelPriorityOnLevels(const TArray<FDemoActorPriority> & PrioritizedActorList,TArray<FLevelnterval> & OutLevelIntervals)
```

AST · строки 1784–1824

```
1786 Вызывает OutLevelIntervals.Reset()
1789 Объявляет — const int32 Count = PrioritizedActorList.Num();
1790 Объявляет — const FDemoActorPriority* Priorities = PrioritizedActorList.GetData();
1792 Объявляет — const bool bHighPriorityPersistentLevel = DemoNetDriverRecordingPrivate::CVarDemoForcePersistentLevelPriority.GetValueOnAnyThread() != 0;
1794 Цикл — for (int32 Index = 0; Index < Count;)
1796   Объявляет — const UObject* CurrentLevel = Priorities[Index].Level;
1798   Объявляет — FLevelnterval Interval;
1799   Записывает в Interval.StartIndex значение Index
1801   Если (bHighPriorityPersistentLevel && World && (CurrentLevel == World->PersistentLevel))
1803     Записывает в Interval.Priority значение MAX_int32
1805   Иначе
1807     Записывает в Interval.Priority значение Priorities[Index].ActorPriority.Priority
1810   Записывает в Interval.LevelIndex значение (CurrentLevel != nullptr ? ReplayHelper.FindOrAddLevelStatus(*Cast<ULevel>(CurrentLevel)).LevelIndex + 1 : 0)
1812   Цикл с условием — while (Index < Count && Priorities[Index].Level == CurrentLevel)
1814     Операция — ++Index
1817   Записывает в Interval.Count значение Index - Interval.StartIndex
1819   Вызывает OutLevelIntervals.Add(Interval)
1823 Вызывает OutLevelIntervals.Sort([](const FLevelnterval& A, const FLevelnterval& B) { return (B.Priority < A.Priority) || ((A.Priority == B.Priority) && (A.LevelIndex < B.LevelIndex)); })
```

<a id="sym-1325130"></a>

## UDemoNetDriver::BuildSortedLevelPriorityOnLevels::__anon0f5212d00902

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1823 · function

```
UDemoNetDriver::BuildSortedLevelPriorityOnLevels::__anon0f5212d00902(const FLevelnterval& A, const FLevelnterval& B)
```

Лямбда AST · строки 1823–1823

```
1823 Захват лямбды — []
1823 Возвращает (B.Priority < A.Priority) || ((A.Priority == B.Priority) && (A.LevelIndex < B.LevelIndex))
```

<a id="sym-1325131"></a>

## UDemoNetDriver::TickDemoRecordFrame

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1826 · function

```
void UDemoNetDriver::TickDemoRecordFrame(float DeltaSeconds)
```

AST · строки 1826–2241

```
1828 Объявляет — FArchive* FileAr = GetReplayStreamer()->GetStreamingArchive();
1830 Если (FileAr == nullptr)
1832   Завершает вызов без значения
1835 Объявляет — const double RecordFrameStartTime = FPlatformTime::Seconds();
1836 Объявляет — const double RecordTimeLimit = (MaxDesiredRecordTimeMS / 1000.f);
1839 Если (!HasLevelStreamingFixes())
1841   Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
1843     Если (StreamingLevel == nullptr || !StreamingLevel->ShouldBeLoaded() || StreamingLevel->ShouldBeAlwaysLoaded())
1845       Переходит к следующей итерации — continue;
1848     Объявляет — TWeakObjectPtr<UObject> WeakStreamingLevel;
1849     Записывает в WeakStreamingLevel значение StreamingLevel
1850     Если (!ReplayHelper.UniqueStreamingLevels.Contains(WeakStreamingLevel))
1852       Вызывает ReplayHelper.UniqueStreamingLevels.Add(WeakStreamingLevel)
1853       Вызывает ReplayHelper.NewStreamingLevelsThisFrame.Add(WeakStreamingLevel)
1859 Операция — ReplayHelper.DemoFrameNum++
1861 Операция — ReplicationFrame++
1862 Вызывает BudgetLogHelper->NewFrame()
1864 Объявляет — UDemoNetConnection* ClientConnection = CastChecked<UDemoNetConnection>(ClientConnections[0]);
1867 Вызывает FReplayHelper::FlushNetChecked(*ClientConnection)
1869 Объявляет — float ServerTickTime = GEngine->GetMaxTickRate( DeltaSeconds );
1870 Если (ServerTickTime == 0.0)
1872   Записывает в ServerTickTime значение DeltaSeconds
1874 Иначе
1876   Записывает в ServerTickTime значение 1.0 / ServerTickTime
1880 Объявляет — FNetworkObjectList& NetObjectList = GetNetworkObjectList();
1881 Объявляет — const FNetworkObjectList::FNetworkObjectSet& ActiveObjectSet = NetObjectList.GetActiveObjects();
1882 Объявляет — const int32 NumActiveObjects = ActiveObjectSet.Num();
1884 Вызывает PrioritizedActors.Reset(NumActiveObjects)
1887 Объявляет — FVector ViewLocation = FVector::ZeroVector;
1888 Объявляет — FVector ViewDirection = FVector::ZeroVector;
1889 Объявляет — APlayerController* CachedViewerOverride = ViewerOverride.Get();
1890 Объявляет — APlayerController* Viewer = CachedViewerOverride ? CachedViewerOverride : ClientConnection->GetPlayerController(World);
1891 Объявляет — AActor* ViewTarget = Viewer ? Viewer->GetViewTarget() : nullptr;
1893 Если (ViewTarget)
1895   Записывает в ViewLocation значение ViewTarget->GetActorLocation()
1896   Записывает в ViewDirection значение ViewTarget->GetActorRotation().Vector()
1899 Объявляет — const bool bDoCheckDormancyEarly = CVarDemoLateActorDormancyCheck.GetValueOnAnyThread() == 0;
1900 Объявляет — const bool bLateDestructionInfos = DemoNetDriverRecordingPrivate::CVarDemoLateDestructionInfoPrioritize.GetValueOnAnyThread() != 0;
1901 Объявляет — const bool bDoPrioritizeActors = bPrioritizeActors;
1902 Объявляет — const bool bDoFindActorChannelEarly = bDoPrioritizeActors || bDoCheckDormancyEarly;
1904 Объявляет — int32 ActorsPrioritized = 0;
1905 Объявляет — int32 DestructionInfosPrioritized = 0;
1908 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Replay prioritize time"), STAT_ReplayPrioritizeTime, STATGROUP_Net)
1910 Объявляет — const double ConsiderTimeLimit = RecordTimeLimit * RecordBuildConsiderAndPrioritizeTimeSlice;
1911 Объявляет — auto HasConsiderTimeBeenExhausted = [ConsiderTimeLimit, RecordFrameStartTime, RecordTimeLimit]() -> bool { return RecordTimeLimit > 0.f && ((FPlatformTime::Seconds() - RecordFrameStartTime) > ConsiderTimeLimit); };
1916 Объявляет — auto PrioritizeDestructionInfos = [ClientConnection, this, &HasConsiderTimeBeenExhausted]() { SCOPED_NAMED_EVENT(UDemoNetDriver_PrioritizeDestroyedOrDormantActors, FColor::Green); // Add destroyed actors that the client may not have a channel for FDemoActorPriority DestroyedActorPriority; DestroyedActorPriority.ActorPriority.Priority = DemoNetDriverRecordingPrivate::CVarDemoDestructionInfoPriority.GetValueOnAnyThread(); for (auto DestroyedOrDormantGUID = ClientConnection->GetDestroyedStartupOrDormantActorGUIDs().CreateIterator(); DestroyedOrDormantGUID; ++DestroyedOrDormantGUID) { TUniquePtr<FActorDestructionInfo>& DInfo = DestroyedStartupOrDormantActors.FindChecked(*DestroyedOrDormantGUID); DestroyedActorPriority.ActorPriority.DestructionInfo = DInfo.Get(); DestroyedActorPriority.Level = HasLevelStreamingFixes() ? DestroyedActorPriority.ActorPriority.DestructionInfo->Level.Get() : nullptr; PrioritizedActors.Add(DestroyedActorPriority); if (HasConsiderTimeBeenExhausted()) { UE_LOGF(LogDemo, Verbose, "Consider time exhaused prioritizing destruction infos."); break; } } };
1940 Если (!bLateDestructionInfos)
1942   Вызывает PrioritizeDestructionInfos()
1944   Записывает в DestructionInfosPrioritized значение PrioritizedActors.Num()
1947 Если (!HasConsiderTimeBeenExhausted())
1949   Объявляет — TArray< FReplayViewer, TInlineAllocator<16> > ReplayViewers;
1951   Объявляет — const bool bUseNetRelevancy = CVarDemoUseNetRelevancy.GetValueOnAnyThread() > 0 && World->NetDriver != nullptr && World->NetDriver->IsServer();
1954   Если (bUseNetRelevancy)
1956     Перебор — for (UNetConnection* Connection : World->NetDriver->ClientConnections)
1958       Объявляет — FReplayViewer ReplayViewer(Connection);
1959       Если (ReplayViewer.ViewTarget != nullptr)
1961         Вызывает ReplayViewers.Add(MoveTemp(ReplayViewer))
1966   Объявляет — const float CullDistanceOverride = CVarDemoCullDistanceOverride.GetValueOnAnyThread();
1967   Объявляет — const float CullDistanceOverrideSq = CullDistanceOverride > 0.0f ? FMath::Square(CullDistanceOverride) : 0.0f;
1969   Объявляет — const float RecordHzWhenNotRelevant = CVarDemoRecordHzWhenNotRelevant.GetValueOnAnyThread();
1970   Объявляет — const float UpdateDelayWhenNotRelevant = RecordHzWhenNotRelevant > 0.0f ? 1.0f / RecordHzWhenNotRelevant : 0.5f;
1972   Операция — struct FActorRemoveInfo { AActor* Actor = nullptr; bool bIsValidActor = false; }
1977   Объявляет — TArray<FActorRemoveInfo, TInlineAllocator<128>> ActorsToRemove;
1979   Объявляет — FDemoActorPriority DemoActorPriority;
1980   Объявляет — FActorPriority& ActorPriority = DemoActorPriority.ActorPriority;
1982   Объявляет — const bool bDeltaCheckpoint = HasDeltaCheckpoints();
1984   Объявляет — const float CurrentTime = GetDemoCurrentTime();
1986   Объявляет — int32 ProcessedCount = 0;
1988   Перебор — for (const TSharedPtr<FNetworkObjectInfo>& ObjectInfo : ActiveObjectSet)
1990     Объявляет — FNetworkObjectInfo* ActorInfo = ObjectInfo.Get();
1992     Операция — ++ProcessedCount
1994     Если (GetDemoCurrentTime() > ActorInfo->NextUpdateTime)
1996       Объявляет — AActor* Actor = ActorInfo->Actor;
1998       Если (!ActorInfo->WeakActor.IsValid())
2000         Вызывает ActorsToRemove.Add({.Actor = Actor, .bIsValidActor = false})
2001         Переходит к следующей итерации — continue;
2006       Если (Actor->GetRemoteRole() == ROLE_None && !Actor->GetTearOff())
2008         Вызывает ActorsToRemove.Add({.Actor = Actor, .bIsValidActor = true})
2009         Переходит к следующей итерации — continue;
2012       Если (IsDormInitialStartupActor(Actor))
2014         Вызывает ActorsToRemove.Add({.Actor = Actor, .bIsValidActor = true})
2015         Переходит к следующей итерации — continue;
2018       Если (!Actor->bRelevantForNetworkReplays)
2020         Вызывает ActorsToRemove.Add({.Actor = Actor, .bIsValidActor = true})
2021         Переходит к следующей итерации — continue;
2024       Если (UE::Net::bNetReplicateOnlyBeginPlay && !Actor->HasActorBegunPlay())
2026         Вызывает UE_LOGF(LogNet, Verbose, "DemoNetDriver::ReplicateActor ignored the Actor since he was not BeginPlay yet: %ls", *GetPathNameSafe(Actor))
2027         Переходит к следующей итерации — continue;
2031       Объявляет — const bool bWasRecentlyRelevant = (ActorInfo->LastNetUpdateTimestamp < UE_KINDA_SMALL_NUMBER) || ((GetElapsedTime() - ActorInfo->LastNetUpdateTimestamp) < RelevantTimeout);
2033       Объявляет — bool bIsRelevant = !bUseNetRelevancy || Actor->bAlwaysRelevant || Actor == ClientConnection->PlayerController || (ActorInfo->ForceRelevantFrame >= ReplicationFrame);
2035       Если (!bIsRelevant)
2038         Перебор — for (const FReplayViewer& ReplayViewer : ReplayViewers)
2040           Если (Actor->IsReplayRelevantFor(ReplayViewer.Viewer, ReplayViewer.ViewTarget, ReplayViewer.Location, CullDistanceOverrideSq))
2042             Записывает в bIsRelevant значение true
2043             Выходит из ближайшего цикла или switch — break;
2048       Если (!bIsRelevant && !bWasRecentlyRelevant)
2051         Записывает в ActorInfo->NextUpdateTime значение CurrentTime + UpdateDelayWhenNotRelevant
2052         Переходит к следующей итерации — continue;
2055       Объявляет — UActorChannel* Channel = nullptr;
2056       Если (bDoFindActorChannelEarly)
2058         Записывает в Channel значение ClientConnection->FindActorChannelRef(ActorInfo->WeakActor)
2061         Если (bDoCheckDormancyEarly && Channel && ShouldActorGoDormantForDemo(Actor, Channel))
2064           Вызывает Channel->StartBecomingDormant()
2068       Записывает в ActorPriority.ActorInfo значение ActorInfo
2069       Записывает в ActorPriority.Channel значение Channel
2070       Записывает в DemoActorPriority.Level значение Actor->GetOuter()
2072       Если (bDoPrioritizeActors)
2074         Объявляет — const double LastReplicationTime = Channel ? (GetElapsedTime() - Channel->LastUpdateTime) : SpawnPrioritySeconds;
2075         Объявляет — float ReplayPriority = 65536.0f * Actor->GetReplayPriority(ViewLocation, ViewDirection, Viewer, ViewTarget, Channel, LastReplicationTime);
2077         Если (Actor == ViewTarget)
2079           Записывает в ReplayPriority значение ReplayPriority * DemoNetDriverRecordingPrivate::CVarDemoViewTargetPriorityScale.GetValueOnAnyThread()
2083         Записывает в ActorPriority.Priority значение FMath::RoundToInt(FMath::Clamp(ReplayPriority, (float)(MIN_int32 + 10), (float)(MAX_int32 - 10)))
2086       Вызывает PrioritizedActors.Add(DemoActorPriority)
2088       Записывает в ActorInfo->bDirtyForReplay значение bDeltaCheckpoint
2090       Если (bIsRelevant)
2092         Записывает в ActorInfo->LastNetUpdateTimestamp значение GetElapsedTime()
2096     Если (HasConsiderTimeBeenExhausted())
2098       Вызывает UE_LOGF(LogDemo, Verbose, "Consider time exhaused while iterating the active object list [%d/%d]", ProcessedCount, ActiveObjectSet.Num())
2099       Выходит из ближайшего цикла или switch — break;
2104   Вызывает SCOPED_NAMED_EVENT(UDemoNetDriver_PrioritizeRemoveActors, FColor::Green)
2107   Перебор — for (FActorRemoveInfo& RemoveInfo : ActorsToRemove)
2109     Если (RemoveInfo.bIsValidActor)
2111       Вызывает RemoveNetworkActor(RemoveInfo.Actor)
2113     Иначе
2115       Вызывает RemoveInvalidNetworkActor(RemoveInfo.Actor)
2121 Если (bLateDestructionInfos)
2123   Записывает в ActorsPrioritized значение PrioritizedActors.Num()
2125   Если (!HasConsiderTimeBeenExhausted())
2127     Вызывает PrioritizeDestructionInfos()
2128     Записывает в DestructionInfosPrioritized значение PrioritizedActors.Num()
2130   Иначе
2132     Вызывает UE_LOGF(LogDemo, Verbose, "Consider time exhausted without processing destruction infos")
2135 Иначе
2137   Записывает в ActorsPrioritized значение PrioritizedActors.Num() - DestructionInfosPrioritized
2141 Если (HasLevelStreamingFixes())
2143   Вызывает SCOPED_NAMED_EVENT(UDemoNetDriver_PrioritizeLevelSort, FColor::Green)
2144   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Replay actor level sorting time."), STAT_ReplayLevelSorting, STATGROUP_Net)
2146   Если (bPrioritizeActors)
2148     Вызывает UE_LOGF(LogDemo, Verbose, "bPrioritizeActors and HasLevelStreamingFixes are both enabled. This will undo some prioritization work.")
2153   Вызывает PrioritizedActors.Sort([](const FDemoActorPriority& A, const FDemoActorPriority& B) { return (B.Level < A.Level) || ((B.Level == A.Level) && (B.ActorPriority.Priority < A.ActorPriority.Priority)); })
2157   Вызывает BuildSortedLevelPriorityOnLevels(PrioritizedActors, LevelIntervals)
2159 Иначе
2159   Если (bPrioritizeActors)
2162     Вызывает PrioritizedActors.Sort([](const FDemoActorPriority& A, const FDemoActorPriority& B) { return B.ActorPriority.Priority < A.ActorPriority.Priority; })
2165 Объявляет — const double PrioritizeEndTime = FPlatformTime::Seconds();
2166 Объявляет — const double TotalPrioritizeActorsTime = (PrioritizeEndTime - RecordFrameStartTime);
2167 Объявляет — const float TotalPrioritizeActorsTimeMS = TotalPrioritizeActorsTime * 1000.f;
2169 Вызывает CSV_CUSTOM_STAT(Demo, DemoPrioritizeTime, TotalPrioritizeActorsTimeMS, ECsvCustomStatOp::Set)
2170 Вызывает CSV_CUSTOM_STAT(Demo, DemoNumActiveObjects, NumActiveObjects, ECsvCustomStatOp::Set)
2171 Вызывает CSV_CUSTOM_STAT(Demo, DemoPrioritizedActors, ActorsPrioritized, ECsvCustomStatOp::Set)
2172 Вызывает CSV_CUSTOM_STAT(Demo, DemoPrioritizedDestInfos, DestructionInfosPrioritized, ECsvCustomStatOp::Set)
2174 Объявляет — const int32 NumPrioritizedActors = PrioritizedActors.Num();
2178 Если (RecordTimeLimit > 0.0f && TotalPrioritizeActorsTime > RecordTimeLimit)
2180   Вызывает BudgetLogHelper->MarkFrameOverBudget( FDemoBudgetLogHelper::Prioritization, TEXT("Exceeded maximum desired recording time (during Prioritization).  Max: %.3fms, TimeSpent: %.3fms, Active Actors: %d, Prioritized Actors: %d"), MaxDesiredRecordTimeMS, TotalPrioritizeActorsTimeMS, NumActiveObjects, NumPrioritizedActors)
2186 Объявляет — float MinRecordHz = CVarDemoMinRecordHz.GetValueOnAnyThread();
2187 Объявляет — float MaxRecordHz = CVarDemoRecordHz.GetValueOnAnyThread();
2189 Если (MaxRecordHz < MinRecordHz)
2191   Вызывает Swap(MinRecordHz, MaxRecordHz)
2194 Объявляет — FRepActorsParams Params ( ClientConnection, CVarUseAdaptiveReplayUpdateFrequency.GetValueOnAnyThread() > 0, !bDoFindActorChannelEarly, !bDoCheckDormancyEarly, MinRecordHz, MaxRecordHz, ServerTickTime, RecordFrameStartTime, RecordTimeLimit, RecordTimeLimit * RecordDestructionInfoReplicationTimeSlice );
2209 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Replay actor replication time"), STAT_ReplayReplicateActors, STATGROUP_Net)
2210 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(ReplayReplicateActors)
2212 Если (HasLevelStreamingFixes())
2214   Объявляет — const FDemoActorPriority* Priorities = PrioritizedActors.GetData();
2217   Перебор — for (const FLevelnterval& Interval : LevelIntervals)
2219     Если (!ReplicatePrioritizedActors(&Priorities[Interval.StartIndex], Interval.Count, Params))
2221       Выходит из ближайшего цикла или switch — break;
2225 Иначе
2227   Вызывает ReplicatePrioritizedActors(PrioritizedActors.GetData(), PrioritizedActors.Num(), Params)
2231 Вызывает CSV_CUSTOM_STAT(Demo, DemoNumReplicatedActors, Params.NumActorsReplicated, ECsvCustomStatOp::Set)
2232 Вызывает CSV_CUSTOM_STAT(Demo, DemoNumReplicatedDestructionInfos, Params.NumDestructionInfosReplicated, ECsvCustomStatOp::Set)
2234 Вызывает FReplayHelper::FlushNetChecked(*ClientConnection)
2236 Вызывает WriteDemoFrameFromQueuedDemoPackets(*FileAr, ReplayHelper.QueuedDemoPackets, GetDemoCurrentTime(), EWriteDemoFrameFlags::None)
2238 Объявляет — const float ReplicatedPercent = NumPrioritizedActors != 0 ? (float)(Params.NumActorsReplicated + Params.NumDestructionInfosReplicated) / (float)NumPrioritizedActors : 1.0f;
2239 Вызывает AdjustConsiderTime(ReplicatedPercent)
2240 Записывает в LastReplayFrameFidelity значение ReplicatedPercent
```

<a id="sym-1325132"></a>

## UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00a02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1912 · function

```
bool UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00a02()
```

Лямбда AST · строки 1912–1914

```
1911 Захват лямбды — [ConsiderTimeLimit, RecordFrameStartTime, RecordTimeLimit]
1913 Возвращает RecordTimeLimit > 0.f && ((FPlatformTime::Seconds() - RecordFrameStartTime) > ConsiderTimeLimit)
```

<a id="sym-1325133"></a>

## UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00b02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 1917 · function

```
UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00b02()
```

Лямбда AST · строки 1917–1938

```
1916 Захват лямбды — [ClientConnection, this, &HasConsiderTimeBeenExhausted]
1918 Вызывает SCOPED_NAMED_EVENT(UDemoNetDriver_PrioritizeDestroyedOrDormantActors, FColor::Green)
1921 Объявляет — FDemoActorPriority DestroyedActorPriority;
1922 Записывает в DestroyedActorPriority.ActorPriority.Priority значение DemoNetDriverRecordingPrivate::CVarDemoDestructionInfoPriority.GetValueOnAnyThread()
1924 Цикл — for (auto DestroyedOrDormantGUID = ClientConnection->GetDestroyedStartupOrDormantActorGUIDs().CreateIterator(); DestroyedOrDormantGUID; ++DestroyedOrDormantGUID)
1926   Объявляет — TUniquePtr<FActorDestructionInfo>& DInfo = DestroyedStartupOrDormantActors.FindChecked(*DestroyedOrDormantGUID);
1927   Записывает в DestroyedActorPriority.ActorPriority.DestructionInfo значение DInfo.Get()
1928   Записывает в DestroyedActorPriority.Level значение HasLevelStreamingFixes() ? DestroyedActorPriority.ActorPriority.DestructionInfo->Level.Get() : nullptr
1930   Вызывает PrioritizedActors.Add(DestroyedActorPriority)
1932   Если (HasConsiderTimeBeenExhausted())
1934     Вызывает UE_LOGF(LogDemo, Verbose, "Consider time exhaused prioritizing destruction infos.")
1935     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325134"></a>

## UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00c02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2153 · function

```
UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00c02(const FDemoActorPriority& A, const FDemoActorPriority& B)
```

Лямбда AST · строки 2153–2153

```
2153 Захват лямбды — []
2153 Возвращает (B.Level < A.Level) || ((B.Level == A.Level) && (B.ActorPriority.Priority < A.ActorPriority.Priority))
```

<a id="sym-1325135"></a>

## UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00d02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2162 · function

```
UDemoNetDriver::TickDemoRecordFrame::__anon0f5212d00d02(const FDemoActorPriority& A, const FDemoActorPriority& B)
```

Лямбда AST · строки 2162–2162

```
2162 Захват лямбды — []
2162 Возвращает B.ActorPriority.Priority < A.ActorPriority.Priority
```

<a id="sym-1325136"></a>

## UDemoNetDriver::ReplicatePrioritizedActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2243 · function

```
bool UDemoNetDriver::ReplicatePrioritizedActor(const FActorPriority & ActorPriority,FRepActorsParams & Params)
```

AST · строки 2243–2382

```
2245 Объявляет — FNetworkObjectInfo* ActorInfo = ActorPriority.ActorInfo;
2246 Объявляет — FActorDestructionInfo* DestructionInfo = ActorPriority.DestructionInfo;
2248 Объявляет — const double RecordStartTimeSeconds = FPlatformTime::Seconds();
2250 Объявляет — const bool bDoFindActorChannel = Params.bDoFindActorChannel;
2251 Объявляет — const bool bDoCheckDormancy = Params.bDoCheckDormancy;
2252 Объявляет — const bool bDestructionInfo = DestructionInfo != nullptr && ActorInfo == nullptr;
2253 Объявляет — const bool bActorInfo = ActorInfo != nullptr && DestructionInfo == nullptr;
2256 Если (bDestructionInfo)
2259   Объявляет — const bool bHasDestructionInfoTimeBeenExhausted = (Params.DestructionInfoTimeLimitSeconds > 0.0) && (Params.TotalDestructionInfoRecordTime < Params.DestructionInfoTimeLimitSeconds);
2260   Если (!bHasDestructionInfoTimeBeenExhausted)
2262     Операция — ++Params.NumDestructionInfosReplicated
2264     Объявляет — UActorChannel* Channel = (UActorChannel*)Params.Connection->CreateChannelByName(NAME_Actor, EChannelCreateFlags::OpenedLocally);
2265     Если (Channel)
2267       Вызывает UE_LOGF(LogDemo, Verbose, "TickDemoRecord creating destroy channel for NetGUID <%ls,%ls> Priority: %d", *DestructionInfo->NetGUID.ToString(), *DestructionInfo->PathName, ActorPriority.Priority)
2269       Вызывает SendDestructionInfo(Params.Connection, DestructionInfo)
2272       Вызывает Params.Connection->RemoveDestructionInfo(DestructionInfo)
2275       Вызывает Channel->ConditionalCleanUp(false, DestructionInfo->Reason)
2279 Иначе
2279   Если (bActorInfo)
2281     Объявляет — constexpr bool bGetObjectEvenIfPendingKill = true;
2282     Если (ensureMsgf(ActorInfo->WeakActor.IsValid(), TEXT("Trying to record an invalid actor `%s`. Skipping."), ToCStr(GetNameSafe(ActorInfo->WeakActor.Get(bGetObjectEvenIfPendingKill)))))
2284       Операция — ++Params.NumActorsReplicated
2286       Объявляет — AActor* Actor = ActorInfo->Actor;
2288       Если (bDoCheckDormancy)
2290         Объявляет — UActorChannel* Channel = (bDoFindActorChannel ? Params.Connection->FindActorChannelRef(ActorInfo->WeakActor) : ActorPriority.Channel);
2291         Если (Channel && ShouldActorGoDormantForDemo(Actor, Channel))
2294           Вызывает Channel->StartBecomingDormant()
2299       Объявляет — const float ClampedNetUpdateFrequency = FMath::Clamp(Actor->GetNetUpdateFrequency(), Params.MinRecordHz, Params.MaxRecordHz);
2300       Объявляет — const double NetUpdateDelay = 1.0 / ClampedNetUpdateFrequency;
2303       Если (ActorInfo->LastNetReplicateTime == 0)
2305         Записывает в ActorInfo->LastNetReplicateTime значение GetDemoCurrentTime()
2306         Записывает в ActorInfo->OptimalNetUpdateDelta значение NetUpdateDelay
2309       Объявляет — const float LastReplicateDelta = static_cast<float>(GetDemoCurrentTime() - ActorInfo->LastNetReplicateTime);
2312       Объявляет — const float MinOptimalDelta = NetUpdateDelay;
2313       Объявляет — const float MinNetUpdateFrequency = (Actor->GetMinNetUpdateFrequency() == 0.0f) ? 2.0f : Actor->GetMinNetUpdateFrequency();
2314       Объявляет — const float MaxOptimalDelta = FMath::Max(1.0f / MinNetUpdateFrequency, MinOptimalDelta);
2316       Объявляет — const float ScaleDownStartTime = 2.0f;
2317       Объявляет — const float ScaleDownTimeRange = 5.0f;
2319       Если (LastReplicateDelta > ScaleDownStartTime)
2322         Объявляет — const float Alpha = FMath::Clamp((LastReplicateDelta - ScaleDownStartTime) / ScaleDownTimeRange, 0.0f, 1.0f);
2323         Записывает в ActorInfo->OptimalNetUpdateDelta значение FMath::Lerp(MinOptimalDelta, MaxOptimalDelta, Alpha)
2326       Объявляет — const double NextUpdateDelta = Params.bUseAdapativeNetFrequency ? ActorInfo->OptimalNetUpdateDelta : NetUpdateDelay;
2330       Объявляет — const double ExtraTime = GetDemoCurrentTime() - ActorInfo->NextUpdateTime;
2331       Объявляет — const double ClampedExtraTime = FMath::Clamp(ExtraTime, 0.0, NetUpdateDelay);
2334       Записывает в ActorInfo->NextUpdateTime значение (GetDemoCurrentTime() + NextUpdateDelta - ClampedExtraTime + ((UpdateDelayRandomStream.FRand() - 0.5) * Params.ServerTickTime))
2336       Объявляет — const bool bDidReplicateActor = DemoReplicateActor(Actor, Params.Connection, false);
2338       Если (bDidReplicateActor)
2341         Записывает в ActorInfo->OptimalNetUpdateDelta значение FMath::Clamp(LastReplicateDelta * 0.7f, MinOptimalDelta, MaxOptimalDelta)
2342         Записывает в ActorInfo->LastNetReplicateTime значение GetDemoCurrentTime()
2346   Иначе
2348     Вызывает UE_LOGF(LogDemo, Warning, "TickDemoRecord: prioritized actor entry should have either an actor or a destruction info")
2352 Если (Params.TimeLimitSeconds > 0.f)
2354   Объявляет — const double RecordEndTimeSeconds = FPlatformTime::Seconds();
2355   Объявляет — const double RecordTimeSeconds = RecordEndTimeSeconds - RecordStartTimeSeconds;
2357   Если (bDestructionInfo)
2359     Обновляет Params.TotalDestructionInfoRecordTime операцией += с RecordTimeSeconds
2362   Если ((ActorInfo && ActorInfo->Actor) && (RecordTimeSeconds > (Params.TimeLimitSeconds * 0.95f)))
2364     Вызывает UE_LOGF(LogDemo, Verbose, "Actor %ls took more than 95%% of maximum desired recording time. Actor: %.3fms. Max: %.3fms.", *ActorInfo->Actor->GetName(), RecordTimeSeconds * 1000.f, MaxDesiredRecordTimeMS)
2368   Объявляет — const double TotalRecordTimeSeconds = (RecordEndTimeSeconds - Params.ReplicationStartTimeSeconds);
2370   Если (TotalRecordTimeSeconds > Params.TimeLimitSeconds)
2372     Вызывает BudgetLogHelper->MarkFrameOverBudget( FDemoBudgetLogHelper::Replication, TEXT("Exceeded maximum desired recording time (during Actor Replication).  Max: %.3fms."), MaxDesiredRecordTimeMS)
2377     Возвращает false
2381 Возвращает true
```

<a id="sym-1325137"></a>

## UDemoNetDriver::ReplicatePrioritizedActors

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2384 · function

```
bool UDemoNetDriver::ReplicatePrioritizedActors(const FDemoActorPriority * ActorsToReplicate,uint32 Count,FRepActorsParams & Params)
```

AST · строки 2384–2400

```
2386 Объявляет — bool bTimeRemaining = true;
2387 Объявляет — uint32 NumProcessed = 0;
2388 Цикл — for (; NumProcessed < Count; ++NumProcessed)
2390   Объявляет — const FActorPriority& ActorPriority = ActorsToReplicate[NumProcessed].ActorPriority;
2391   Записывает в bTimeRemaining значение ReplicatePrioritizedActor(ActorPriority, Params)
2392   Если (!bTimeRemaining)
2394     Операция — ++NumProcessed
2395     Выходит из ближайшего цикла или switch — break;
2399 Возвращает bTimeRemaining
```

<a id="sym-1325138"></a>

## UDemoNetDriver::PauseChannels

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2402 · function

```
void UDemoNetDriver::PauseChannels(const bool bPause)
```

AST · строки 2402–2439

```
2404 Если (bPause == bChannelsArePaused)
2406   Завершает вызов без значения
2409 Если (CVarDemoInternalPauseChannels.GetValueOnAnyThread() > 0)
2412   Цикл — for (int32 i = ServerConnection->OpenChannels.Num() - 1; i >= 0; i--)
2414     Объявляет — UChannel* OpenChannel = ServerConnection->OpenChannels[i];
2416     Объявляет — UActorChannel* ActorChannel = Cast<UActorChannel>(OpenChannel);
2418     Если (ActorChannel == nullptr)
2420       Переходит к следующей итерации — continue;
2423     Записывает в ActorChannel->CustomTimeDilation значение bPause ? 0.0f : 1.0f
2425     Если (ActorChannel->GetActor() == nullptr || SpectatorControllers.Contains(ActorChannel->GetActor()))
2427       Переходит к следующей итерации — continue;
2431     Записывает в ActorChannel->GetActor()->CustomTimeDilation значение ActorChannel->CustomTimeDilation
2435 Записывает в bChannelsArePaused значение bPause
2437 Вызывает UE_LOGF(LogDemo, Verbose, "PauseChannels: %d", bChannelsArePaused)
2438 Вызывает FNetworkReplayDelegates::OnPauseChannelsChanged.Broadcast(World, bChannelsArePaused)
```

<a id="sym-1325139"></a>

## UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2441 · function

```
bool UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets(FArchive & Ar,TArray<FPlaybackPacket> & InPlaybackPackets,const bool bForLevelFastForward,float * OutTime)
```

Возвращает результат ReplayHelper.ReadDemoFrame с аргументами ServerConnection, Ar, InPlaybackPackets, bForLevelFastForward, MaxArchiveReadPos, OutTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2441–2444

```
2443 Возвращает ReplayHelper.ReadDemoFrame(ServerConnection, Ar, InPlaybackPackets, bForLevelFastForward, MaxArchiveReadPos, OutTime)
```

<a id="sym-1325140"></a>

## UDemoNetDriver::ProcessSeamlessTravel

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2446 · function

```
void UDemoNetDriver::ProcessSeamlessTravel(int32 LevelIndex)
```

AST · строки 2446–2491

```
2449 Объявляет — TArray<AController*> Controllers;
2450 Цикл — for (FConstControllerIterator Iterator = World->GetControllerIterator(); Iterator; ++Iterator)
2452   Вызывает Controllers.Add(Iterator->Get())
2457 Если (SpectatorControllers.Num() > 1)
2459   Вызывает CleanUpSplitscreenConnections(false)
2462 Перебор — for (AController* Controller : Controllers)
2464   Если (Controller)
2468     Вызывает Controller->Destroy(true)
2471     Вызывает SpectatorControllers.Remove(Cast<APlayerController>(Controller))
2475 Вызывает SpectatorControllers.Empty()
2478 Записывает в SpectatorController значение nullptr
2480 Если (ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes.IsValidIndex(LevelIndex))
2482   Вызывает World->SeamlessTravel(ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes[LevelIndex].LevelName, true)
2484 Иначе
2488   Записывает в bIsWaitingForHeaderDownload значение true
2489   Вызывает ReplayHelper.ReplayStreamer->DownloadHeader(FDownloadHeaderCallback::CreateUObject(this, &UDemoNetDriver::OnRefreshHeaderCompletePrivate, LevelIndex))
```

<a id="sym-1325141"></a>

## UDemoNetDriver::OnRefreshHeaderCompletePrivate

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2493 · function

```
void UDemoNetDriver::OnRefreshHeaderCompletePrivate(const FDownloadHeaderResult & Result,int32 LevelIndex)
```

AST · строки 2493–2523

```
2495 Записывает в bIsWaitingForHeaderDownload значение false
2497 Если (Result.WasSuccessful())
2499   Объявляет — FString Error;
2500   Если (ReplayHelper.ReadPlaybackDemoHeader(Error))
2502     Если (ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes.IsValidIndex(LevelIndex))
2504       Вызывает ProcessSeamlessTravel(LevelIndex)
2506     Иначе
2508       Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::OnDownloadHeaderComplete: LevelIndex %d not in range of level names of size: %d", LevelIndex, ReplayHelper.PlaybackDemoHeader.LevelNamesAndTimes.Num())
2509       Вызывает ReplayHelper.NotifyReplayError(EReplayResult::Corrupt)
2512   Иначе
2514     Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::OnDownloadHeaderComplete: ReadPlaybackDemoHeader header failed with error %ls.", *Error)
2518 Иначе
2520   Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::OnDownloadHeaderComplete: Downloading header failed.")
2521   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::Corrupt)
```

<a id="sym-1325142"></a>

## UDemoNetDriver::ConditionallyReadDemoFrameIntoPlaybackPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2525 · function

```
bool UDemoNetDriver::ConditionallyReadDemoFrameIntoPlaybackPackets(FArchive & Ar)
```

AST · строки 2525–2546

```
2527 Если (PlaybackPackets.Num() > 0)
2529   Объявляет — const float MAX_PLAYBACK_BUFFER_SECONDS = 5.0f;
2531   Объявляет — const FPlaybackPacket& LastPacket = PlaybackPackets.Last();
2532   Объявляет — const float CurrentTime = GetDemoCurrentTime();
2534   Если ((LastPacket.TimeSeconds > CurrentTime) && ((LastPacket.TimeSeconds - CurrentTime) > MAX_PLAYBACK_BUFFER_SECONDS))
2536     Возвращает false
2540 Если (!ReadDemoFrameIntoPlaybackPackets(Ar))
2542   Возвращает false
2545 Возвращает true
```

<a id="sym-1325143"></a>

## UDemoNetDriver::ShouldSkipPlaybackPacket

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2548 · function

```
bool UDemoNetDriver::ShouldSkipPlaybackPacket(const FPlaybackPacket & Packet)
```

AST · строки 2548–2567

```
2550 Если (HasLevelStreamingFixes() && Packet.SeenLevelIndex != 0)
2552   Если (ReplayHelper.SeenLevelStatuses.IsValidIndex(Packet.SeenLevelIndex - 1))
2556     Объявляет — FReplayHelper::FLevelStatus& LevelStatus = ReplayHelper.GetLevelStatus(Packet.SeenLevelIndex);
2557     Записывает в LevelStatus.bHasBeenSeen значение true
2558     Возвращает !LevelStatus.bIsReady
2560   Иначе
2562     Вызывает UE_LOGF(LogDemo, Warning, "ShouldSkipPlaybackPacket encountered a packet with an invalid seen level index.")
2566 Возвращает false
```

<a id="sym-1325144"></a>

## UDemoNetDriver::ConditionallyProcessPlaybackPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2569 · function

```
bool UDemoNetDriver::ConditionallyProcessPlaybackPackets()
```

AST · строки 2569–2594

```
2571 Если (!PlaybackPackets.IsValidIndex(PlaybackPacketIndex))
2573   Вызывает PauseChannels(true)
2574   Возвращает false
2577 Объявляет — const FPlaybackPacket& CurPacket = PlaybackPackets[PlaybackPacketIndex];
2578 Если (GetDemoCurrentTime() < CurPacket.TimeSeconds)
2581   Возвращает false
2584 Если (CurPacket.LevelIndex != GetCurrentLevelIndex())
2586   Вызывает World->GetGameInstance()->OnSeamlessTravelDuringReplay()
2587   Вызывает SetCurrentLevelIndex(CurPacket.LevelIndex)
2588   Вызывает ProcessSeamlessTravel(GetCurrentLevelIndex())
2589   Возвращает false
2592 Операция — ++PlaybackPacketIndex
2593 Возвращает ProcessPacket(CurPacket)
```

<a id="sym-1325145"></a>

## UDemoNetDriver::ProcessAllPlaybackPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2596 · function

```
void UDemoNetDriver::ProcessAllPlaybackPackets()
```

AST · строки 2596–2602

```
2598 Вызывает ProcessPlaybackPackets(PlaybackPackets)
2599 Вызывает PlaybackPackets.Empty()
2601 Вызывает ReplayHelper.PlaybackFrames.Empty()
```

<a id="sym-1325146"></a>

## UDemoNetDriver::ProcessPlaybackPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2604 · function

```
void UDemoNetDriver::ProcessPlaybackPackets(TArrayView<FPlaybackPacket> Packets)
```

AST · строки 2604–2615

```
2606 Если (Packets.Num() > 0)
2608   Перебор — for (const FPlaybackPacket& PlaybackPacket : Packets)
2610     Вызывает ProcessPacket(PlaybackPacket)
2613   Записывает в LastProcessedPacketTime значение Packets.Last().TimeSeconds
```

<a id="sym-1325147"></a>

## UDemoNetDriver::ProcessPacket

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2617 · function

```
bool UDemoNetDriver::ProcessPacket(const uint8 * Data,int32 Count)
```

AST · строки 2617–2637

```
2619 Вызывает PauseChannels(false)
2621 Если (ServerConnection != nullptr )
2625   Вызывает ServerConnection->ReceivedRawPacket(const_cast<uint8*>(Data), Count)
2628 Если (ServerConnection == nullptr || ServerConnection->GetConnectionState() == USOCK_Closed)
2631   Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::ProcessPacket: ReceivedRawPacket closed connection")
2632   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::ConnectionClosed)
2633   Возвращает false
2636 Возвращает true
```

<a id="sym-1325148"></a>

## UDemoNetDriver::WriteDemoFrameFromQueuedDemoPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2639 · function

```
void UDemoNetDriver::WriteDemoFrameFromQueuedDemoPackets(FArchive & Ar,TArray<FQueuedDemoPacket> & QueuedPackets,float FrameTime,EWriteDemoFrameFlags Flags)
```

Передаёт управление ReplayHelper.WriteDemoFrame с аргументами ClientConnections[0], Ar, QueuedPackets, FrameTime, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 2639–2642

```
2641 Вызывает ReplayHelper.WriteDemoFrame(ClientConnections[0], Ar, QueuedPackets, FrameTime, Flags)
```

<a id="sym-1325149"></a>

## UDemoNetDriver::WritePacket

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2644 · function

```
void UDemoNetDriver::WritePacket(FArchive & Ar,uint8 * Data,int32 Count)
```

Передаёт управление ReplayHelper.WritePacket с аргументами Ar, Data, Count. Сам вызов записан как отдельная инструкция.

AST · строки 2644–2647

```
2646 Вызывает ReplayHelper.WritePacket(Ar, Data, Count)
```

<a id="sym-1325150"></a>

## UDemoNetDriver::SkipTime

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2649 · function

```
void UDemoNetDriver::SkipTime(const float InTimeToSkip)
```

AST · строки 2649–2657

```
2651 Если (IsNamedTaskInQueue(ReplayTaskNames::SkipTimeInSecondsTask))
2653   Завершает вызов без значения
2656 Вызывает AddReplayTask(new FSkipTimeInSecondsTask(this, InTimeToSkip))
```

<a id="sym-1325151"></a>

## UDemoNetDriver::SkipTimeInternal

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2659 · function

```
void UDemoNetDriver::SkipTimeInternal(const float SecondsToSkip,const bool InFastForward,const bool InIsForCheckpoint)
```

AST · строки 2659–2670

```
2661 Вызывает check(!bIsFastForwarding)
2662 Вызывает check(!bIsFastForwardingForCheckpoint)
2664 Записывает в SavedSecondsToSkip значение SecondsToSkip
2666 Вызывает SetDemoCurrentTime(FMath::Clamp(GetDemoCurrentTime() + SecondsToSkip, 0.0f, GetDemoTotalTime() - 0.01f))
2668 Записывает в bIsFastForwarding значение InFastForward
2669 Записывает в bIsFastForwardingForCheckpoint значение InIsForCheckpoint
```

<a id="sym-1325152"></a>

## UDemoNetDriver::GotoTimeInSeconds

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2672 · function

```
void UDemoNetDriver::GotoTimeInSeconds(const float TimeInSeconds,const FOnGotoTimeDelegate & InOnGotoTimeDelegate)
```

AST · строки 2672–2685

```
2674 Записывает в OnGotoTimeDelegate_Transient значение InOnGotoTimeDelegate
2676 Если (IsNamedTaskInQueue(ReplayTaskNames::GotoTimeInSecondsTask) || bIsFastForwarding)
2678   Вызывает NotifyGotoTimeFinished(false)
2679   Завершает вызов без значения
2682 Вызывает UE_LOGF(LogDemo, Log, "GotoTimeInSeconds: %2.2f", TimeInSeconds)
2684 Вызывает AddReplayTask(new FGotoTimeInSecondsTask(this, TimeInSeconds))
```

<a id="sym-1325153"></a>

## UDemoNetDriver::JumpToEndOfLiveReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2687 · function

```
void UDemoNetDriver::JumpToEndOfLiveReplay()
```

AST · строки 2687–2703

```
2689 Вызывает UE_LOGF(LogDemo, Log, "UDemoNetDriver::JumpToEndOfLiveReplay.")
2691 Объявляет — const uint32 TotalDemoTimeInMS = GetReplayStreamer()->GetTotalDemoTime();
2693 Вызывает SetDemoTotalTime((float)TotalDemoTimeInMS / 1000.0f)
2695 Объявляет — const uint32 BufferInMS = 5 * 1000;
2697 Объявляет — const uint32 JoinTimeInMS = FMath::Max((uint32)0, GetReplayStreamer()->GetTotalDemoTime() - BufferInMS);
2699 Если (JoinTimeInMS > 0)
2701   Вызывает GotoTimeInSeconds((float)JoinTimeInMS / 1000.0f)
```

<a id="sym-1325154"></a>

## UDemoNetDriver::AddUserToReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2705 · function

```
void UDemoNetDriver::AddUserToReplay(const FString & UserString)
```

AST · строки 2705–2711

```
2707 Если (ReplayHelper.ReplayStreamer.IsValid())
2709   Вызывает ReplayHelper.ReplayStreamer->AddUserToReplay(UserString)
```

<a id="sym-1325155"></a>

## FCsvDemoSettings::FCsvDemoSettings

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2716 · function

```
FCsvDemoSettings::FCsvDemoSettings()
```

AST · строки 2716–2723

```
2717 Инициализирует — : bCaptureCsv(false) , StartTime(-1) , EndTime(-1) , FrameCount(0) , bStopAfterProfile(false) , bStopCsvAtReplayEnd(false)
2723 Пустое тело функции.
```

<a id="sym-1325156"></a>

## GetCsvDemoSettings

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2732 · function

```
FCsvDemoSettings GetCsvDemoSettings()
```

AST · строки 2732–2750

```
2734 Объявляет — FCsvDemoSettings Settings = {};
2735 Записывает в Settings.bCaptureCsv значение FParse::Value(FCommandLine::Get(), TEXT("-csvdemostarttime="), Settings.StartTime)
2736 Если (Settings.bCaptureCsv)
2738   Если (!FParse::Value(FCommandLine::Get(), TEXT("-csvdemoendtime="), Settings.EndTime))
2740     Записывает в Settings.EndTime значение -1.0
2742   Если (!FParse::Value(FCommandLine::Get(), TEXT("-csvdemoframecount="), Settings.FrameCount))
2744     Записывает в Settings.FrameCount значение -1
2747 Записывает в Settings.bStopAfterProfile значение FParse::Param(FCommandLine::Get(), TEXT("csvDemoStopAfterProfile"))
2748 Записывает в Settings.bStopCsvAtReplayEnd значение FParse::Param(FCommandLine::Get(), TEXT("csvDemoStopCsvAtReplayEnd"))
2749 Возвращает Settings
```

<a id="sym-1325157"></a>

## FDemoNetDriverReplayPlaylistHelper::RestartPlaylist

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2759 · function

```
void FDemoNetDriverReplayPlaylistHelper::RestartPlaylist(FReplayPlaylistTracker & ToRestart)
```

Передаёт управление ToRestart.Restart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2759–2762

```
2761 Вызывает ToRestart.Restart()
```

<a id="sym-1325158"></a>

## UDemoNetDriver::TickDemoPlayback

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 2765 · function

```
void UDemoNetDriver::TickDemoPlayback(float DeltaSeconds)
```

AST · строки 2765–3007

```
2767 Вызывает LLM_SCOPE(ELLMTag::Replays)
2768 Вызывает SCOPED_NAMED_EVENT(UDemoNetDriver_TickDemoPlayback, FColor::Purple)
2769 Если (World && World->IsInSeamlessTravel())
2771   Завершает вызов без значения
2774 Ветка препроцессора — #if DEMO_CSV_PROFILING_HELPERS_ENABLED
2775   Объявляет — static FCsvDemoSettings CsvDemoSettings = GetCsvDemoSettings();
2777   Если (CsvDemoSettings.bCaptureCsv)
2779     Объявляет — bool bDoCapture = IsPlaying() && GetDemoCurrentTime() >= CsvDemoSettings.StartTime && ((GetDemoCurrentTime() <= CsvDemoSettings.EndTime) || (CsvDemoSettings.EndTime < 0));
2783     Объявляет — static bool bStartedCsvRecording = false;
2784     Если (!bStartedCsvRecording && bDoCapture)
2786       Вызывает FCsvProfiler::Get()->BeginCapture(CsvDemoSettings.FrameCount)
2787       Записывает в bStartedCsvRecording значение true
2789     Иначе
2789       Если (bStartedCsvRecording && !bDoCapture)
2791         Вызывает FCsvProfiler::Get()->EndCapture()
2792         Записывает в bStartedCsvRecording значение false
2798 Если (!IsPlaying())
2800   Завершает вызов без значения
2802 Вызывает CSV_CUSTOM_STAT(Demo, Time, GetDemoCurrentTime()+DeltaSeconds, ECsvCustomStatOp::Set)
2806 Если (bIsWaitingForHeaderDownload)
2808   Завершает вызов без значения
2811 Если (CVarForceDisableAsyncPackageMapLoading.GetValueOnGameThread() > 0)
2813   Вызывает GetNetGuidCache()->SetAsyncLoadMode(FNetGUIDCache::EAsyncLoadMode::ForceDisable)
2815 Иначе
2817   Вызывает GetNetGuidCache()->SetAsyncLoadMode(FNetGUIDCache::EAsyncLoadMode::UseCVar)
2820 Если (CVarGotoTimeInSeconds.GetValueOnGameThread() >= 0.0f)
2822   Вызывает GotoTimeInSeconds(CVarGotoTimeInSeconds.GetValueOnGameThread())
2823   Вызывает CVarGotoTimeInSeconds.AsVariable()->Set(TEXT( "-1" ), ECVF_SetByConsole)
2826 Если (FMath::Abs(CVarDemoSkipTime.GetValueOnGameThread()) > 0.0f)
2829   Вызывает GotoTimeInSeconds(GetDemoCurrentTime() + CVarDemoSkipTime.GetValueOnGameThread())
2830   Вызывает CVarDemoSkipTime.AsVariable()->Set(TEXT("0"), ECVF_SetByConsole)
2835 Вызывает PrepFastForwardLevels()
2838 Если (ReplayHelper.ReplayStreamer->GetTotalDemoTime() > 0)
2840   Вызывает SetDemoTotalTime((float)ReplayHelper.ReplayStreamer->GetTotalDemoTime() / 1000.0f)
2843 Если (!ProcessReplayTasks())
2846   Завершает вызов без значения
2850 Если (!GetReplayStreamer()->IsDataAvailable() && ReplayHelper.DemoFrameNum == 0)
2852   Завершает вызов без значения
2857 Если (FArchive* const StreamingArchive = ReplayHelper.ReplayStreamer->GetStreamingArchive())
2859   Объявляет — bool bIsAtEnd = StreamingArchive->AtEnd() && (PlaybackPackets.Num() == 0 || (GetDemoCurrentTime() + DeltaSeconds >= GetDemoTotalTime()));
2860   Ветка препроцессора — #if DEMO_CSV_PROFILING_HELPERS_ENABLED
2861     Объявляет — bool bCsvIsCapturing = FCsvProfiler::Get()->IsCapturing();
2862     Объявляет — static bool bCsvProfilingEnabledPreviousTick = bCsvIsCapturing;
2863     Если (CsvDemoSettings.bStopAfterProfile && !bCsvIsCapturing && bCsvProfilingEnabledPreviousTick)
2865       Записывает в bIsAtEnd значение true
2867     Если (bIsAtEnd && bCsvIsCapturing && CsvDemoSettings.bStopCsvAtReplayEnd)
2869       Вызывает FCsvProfiler::Get()->EndCapture()
2871     Записывает в bCsvProfilingEnabledPreviousTick значение bCsvIsCapturing
2873   Если (!ReplayHelper.ReplayStreamer->IsLive() && bIsAtEnd)
2875     Вызывает FNetworkReplayDelegates::OnReplayPlaybackComplete.Broadcast(World)
2877     Объявляет — FReplayPlaylistTracker* LocalPlaylistTracker = PlaylistTracker.Get();
2879     Вызывает CSV_METADATA(TEXT("ReplayID"), nullptr)
2882     Если (GDemoLoopCount > 1)
2884       Если (LocalPlaylistTracker)
2886         Если (LocalPlaylistTracker->IsOnLastReplay())
2888           Операция — --GDemoLoopCount
2889           Вызывает FDemoNetDriverReplayPlaylistHelper::RestartPlaylist(*LocalPlaylistTracker)
2892       Иначе
2894         Операция — --GDemoLoopCount
2895         Вызывает GotoTimeInSeconds(0.0f)
2898     Иначе
2900       Если (FParse::Param(FCommandLine::Get(), TEXT("ExitAfterReplay")) && (!LocalPlaylistTracker || LocalPlaylistTracker->IsOnLastReplay()))
2902         Вызывает FPlatformMisc::RequestExit(false, TEXT("DemoNetDriver"))
2904       Иначе
2906         Если (CVarLoopDemo.GetValueOnGameThread() > 0)
2908           Если (!LocalPlaylistTracker)
2910             Вызывает GotoTimeInSeconds(0.0f)
2912           Иначе
2912             Если (LocalPlaylistTracker->IsOnLastReplay())
2914               Вызывает FDemoNetDriverReplayPlaylistHelper::RestartPlaylist(*LocalPlaylistTracker)
2923 Если (World && World->GetWorldSettings() && World->GetWorldSettings()->GetPauserPlayerState() == nullptr)
2925   Вызывает SetDemoCurrentTime(GetDemoCurrentTime() + DeltaSeconds)
2929 Вызывает SetDemoCurrentTime(FMath::Clamp(GetDemoCurrentTime(), 0.0f, GetDemoTotalTime() + 0.01f))
2931 Вызывает ReplayHelper.ReplayStreamer->UpdatePlaybackTime(GetDemoCurrentTimeInMS())
2933 Объявляет — bool bProcessAvailableData = (PlaybackPackets.Num() > 0) || GetReplayStreamer()->IsDataAvailable();
2935 Если (CVarFastForwardLevelsPausePlayback.GetValueOnAnyThread() == 0)
2937   Объявляет — const uint32 DemoCurrentTimeInMS = GetDemoCurrentTimeInMS();
2938   Записывает в bProcessAvailableData значение bProcessAvailableData || GetReplayStreamer()->IsDataAvailableForTimeRange(DemoCurrentTimeInMS, DemoCurrentTimeInMS)
2943 Если (bProcessAvailableData)
2946   Вызывает PauseChannels(false)
2948 Иначе
2950   Вызывает PauseChannels(true)
2951   Завершает вызов без значения
2955 Объявляет — const double FastForwardStartSeconds = FPlatformTime::Seconds();
2957 Если (FArchive* const StreamingArchive = GetReplayStreamer()->GetStreamingArchive())
2959   Вызывает ReplayHelper.SetPlaybackNetworkVersions(*StreamingArchive)
2963 Цикл с условием — while (ConditionallyReadDemoFrameIntoPlaybackPackets(*GetReplayStreamer()->GetStreamingArchive()))
2968 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("TickDemoPlayback_ProcessPackets"), TickDemoPlayback_ProcessPackets, STATGROUP_Net)
2971 Цикл с условием — while (ConditionallyProcessPlaybackPackets())
2973   Операция — ReplayHelper.DemoFrameNum++
2976 Если (PlaybackPacketIndex > 0)
2981   Записывает в LastProcessedPacketTime значение PlaybackPackets[PlaybackPacketIndex - 1].TimeSeconds
2983   Вызывает PlaybackPackets.RemoveAt(0, PlaybackPacketIndex)
2984   Записывает в PlaybackPacketIndex значение 0
2988 Цикл — for (auto FrameIt = ReplayHelper.PlaybackFrames.CreateIterator(); FrameIt; ++FrameIt)
2990   Если (FrameIt.Key() <= GetDemoCurrentTime())
2992     Если (!bIsFastForwarding)
2994       Вызывает FNetworkReplayDelegates::OnProcessGameSpecificFrameData.Broadcast(World, FrameIt.Key(), FrameIt.Value())
2997     Вызывает FrameIt.RemoveCurrent()
3003 Если (bIsFastForwarding)
3005   Вызывает FinalizeFastForward(FastForwardStartSeconds)
```

<a id="sym-1325159"></a>

## UDemoNetDriver::FinalizeFastForward

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3009 · function

```
void UDemoNetDriver::FinalizeFastForward(const double StartTime)
```

AST · строки 3009–3109

```
3011 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Demo_FinalizeFastForward"), Demo_FinalizeFastForward, STATGROUP_Net)
3013 Объявляет — TGuardValue<bool> FinalizingFastForward(bIsFinalizingFastForward, true);
3016 Записывает в bIsFastForwarding значение false
3018 Объявляет — AGameStateBase* const GameState = World != nullptr ? World->GetGameState() : nullptr;
3021 Если (bIsFastForwardingForCheckpoint)
3023   Вызывает CleanupOutstandingRewindActors()
3027 Если (GameState != nullptr)
3029   Если (bIsFastForwardingForCheckpoint)
3031     Объявляет — const double PostCheckpointServerTime = SavedReplicatedWorldTimeSeconds + SavedSecondsToSkip;
3032     Записывает в GameState->ReplicatedWorldTimeSecondsDouble значение PostCheckpointServerTime
3036   Вызывает GameState->OnRep_ReplicatedWorldTimeSecondsDouble()
3039 Если (ServerConnection != nullptr && bIsFastForwardingForCheckpoint)
3044   Перебор — for (UChannel* Channel : ServerConnection->OpenChannels)
3046     Объявляет — UActorChannel* const ActorChannel = Cast<UActorChannel>(Channel);
3047     Если (ActorChannel == nullptr)
3049       Переходит к следующей итерации — continue;
3052     Объявляет — const AActor* const Actor = ActorChannel->GetActor();
3053     Если (Actor == nullptr)
3055       Переходит к следующей итерации — continue;
3058     Если (Actor->IsNetStartupActor())
3060       Вызывает DiffActorProperties(ActorChannel)
3066 Если (ServerConnection != nullptr)
3069   Объявляет — const FActorChannelMap& ChannelMap = ServerConnection->ActorChannelMap();
3070   Объявляет — const FActorChannelMap ChannelMapCopy = ChannelMap;
3071   Перебор — for (const TPair<TWeakObjectPtr<AActor>, UActorChannel*>& ChannelPair : ChannelMapCopy)
3073     Объявляет — const TWeakObjectPtr<AActor>& Actor = ChannelPair.Key;
3074     Если (!Actor.IsValid())
3076       Переходит к следующей итерации — continue;
3080     Если (const UActorChannel*const* Channel = ChannelMap.Find(Actor))
3082       Перебор — for (const TPair<UObject*, TSharedRef<FObjectReplicator>>& ReplicatorPair : (*Channel)->ReplicationMap)
3084         Вызывает ReplicatorPair.Value->CallRepNotifies(true)
3089   Объявляет — auto CallRepNotifies = [](FObjectKey OwnerActorKey, FObjectKey ObjectKey, const TSharedRef<FObjectReplicator>& ReplicatorRef) { ReplicatorRef->CallRepNotifies(true); };
3094   Вызывает ServerConnection->ExecuteOnAllDormantReplicators(CallRepNotifies)
3099 Записывает в bIsFastForwardingForCheckpoint значение false
3102 Вызывает NonQueuedGUIDsForScrubbing.Reset()
3104 Объявляет — const double FastForwardTotalSeconds = FPlatformTime::Seconds() - StartTime;
3106 Вызывает NotifyGotoTimeFinished(true)
3108 Вызывает UE_LOGF(LogDemo, Log, "Fast forward took %.2f seconds.", FastForwardTotalSeconds)
```

<a id="sym-1325160"></a>

## UDemoNetDriver::FinalizeFastForward::__anon0f5212d00e02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3090 · function

```
UDemoNetDriver::FinalizeFastForward::__anon0f5212d00e02(FObjectKey OwnerActorKey, FObjectKey ObjectKey, const TSharedRef<FObjectReplicator>& ReplicatorRef)
```

Лямбда AST · строки 3090–3092

```
3089 Захват лямбды — []
3091 Вызывает ReplicatorRef->CallRepNotifies(true)
```

<a id="sym-1325161"></a>

## UDemoNetDriver::SpawnDemoRecSpectator

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3111 · function

```
void UDemoNetDriver::SpawnDemoRecSpectator(UNetConnection * Connection,const FURL & ListenURL)
```

AST · строки 3111–3118

```
3113 Записывает в SpectatorController значение ReplayHelper.CreateSpectatorController(Connection)
3114 Если (SpectatorController)
3116   Вызывает SpectatorControllers.Add(SpectatorController)
```

<a id="sym-1325162"></a>

## UDemoNetDriver::SpawnSplitscreenViewer

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3120 · function

```
bool UDemoNetDriver::SpawnSplitscreenViewer(ULocalPlayer * NewPlayer,UWorld * InWorld)
```

AST · строки 3120–3168

```
3122 Если (NewPlayer == nullptr || InWorld == nullptr)
3124   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetDriver::SpawnSplitscreenViewer: Local Player or World is invalid!")
3125   Возвращает false
3128 Если (ClientConnections.Num() == 0 && ServerConnection == nullptr)
3130   Вызывает UE_LOGF(LogDemo, Error, "UDemoNetDriver::SpawnSplitscreenViewer: This netdriver has no demo connection data")
3131   Возвращает false
3134 Объявляет — UNetConnection* ChildConnection = CreateChild((ClientConnections.Num() > 0) ? ClientConnections[0] : ServerConnection);
3136 Объявляет — APlayerController* NewSplitscreenController = ReplayHelper.CreateSpectatorController(ChildConnection);
3137 Если (NewSplitscreenController == nullptr)
3139   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetDriver::SpawnSplitscreenViewer: Unable to create new splitscreen controller")
3140   Возвращает false
3145 Записывает в NewSplitscreenController->Player значение NewPlayer
3146 Записывает в NewSplitscreenController->NetPlayerIndex значение GEngine->GetGamePlayers(InWorld).Find(NewPlayer)
3149 Вызывает NewSplitscreenController->ChangeState(NAME_Spectating)
3150 Записывает в NewPlayer->CurrentNetSpeed значение 0
3154 Записывает в NewPlayer->PlayerController значение NewSplitscreenController
3158 Записывает в ChildConnection->PlayerController значение NewSplitscreenController
3159 Записывает в ChildConnection->OwningActor значение NewSplitscreenController
3162 Вызывает NewSplitscreenController->SetPlayer(NewPlayer)
3165 Вызывает SpectatorControllers.Add(NewSplitscreenController)
3167 Возвращает true
```

<a id="sym-1325163"></a>

## UDemoNetDriver::RemoveSplitscreenViewer

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3170 · function

```
bool UDemoNetDriver::RemoveSplitscreenViewer(APlayerController * RemovePlayer,bool bMarkOwnerForDeletion)
```

AST · строки 3170–3189

```
3172 Вызывает UE_LOGF(LogDemo, Log, "Attempting to remove splitscreen viewer!")
3174 Если (RemovePlayer && SpectatorControllers.Contains(RemovePlayer) && RemovePlayer != SpectatorController)
3176   Вызывает SpectatorControllers.Remove(RemovePlayer)
3177   Объявляет — UNetConnection* RemovedNetConnection = RemovePlayer->NetConnection;
3178   Если (!bMarkOwnerForDeletion)
3180     Записывает в RemovedNetConnection->OwningActor значение nullptr
3182   Вызывает RemovedNetConnection->Close()
3183   Вызывает RemovedNetConnection->CleanUp()
3184   Записывает в RemovePlayer->NetConnection значение nullptr
3185   Возвращает true
3188 Возвращает false
```

<a id="sym-1325164"></a>

## UDemoNetDriver::CleanUpSplitscreenConnections

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3191 · function

```
int32 UDemoNetDriver::CleanUpSplitscreenConnections(bool bDeleteOwner)
```

AST · строки 3191–3215

```
3193 Объявляет — int32 NumSplitscreenConnectionsCleaned = 0;
3195 Перебор — for (APlayerController* CurController : SpectatorControllers)
3197   Объявляет — UNetConnection* ControllerNetConnection = (CurController != nullptr) ? ToRawPtr(CurController->NetConnection) : nullptr;
3198   Если (ControllerNetConnection != nullptr && ControllerNetConnection->IsA(UChildConnection::StaticClass()))
3200     Операция — ++NumSplitscreenConnectionsCleaned
3202     Если (!bDeleteOwner)
3204       Записывает в ControllerNetConnection->OwningActor значение nullptr
3206     Вызывает ControllerNetConnection->Close()
3207     Вызывает ControllerNetConnection->CleanUp()
3208     Записывает в CurController->NetConnection значение nullptr
3212 Вызывает UE_LOGF(LogDemo, Log, "Cleaned up %d splitscreen connections, owner deletion: %ls", NumSplitscreenConnectionsCleaned, bDeleteOwner ? TEXT("enabled") : TEXT("disabled"))
3214 Возвращает NumSplitscreenConnectionsCleaned
```

<a id="sym-1325165"></a>

## UDemoNetDriver::PauseRecording

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3217 · function

```
void UDemoNetDriver::PauseRecording(const bool bInPauseRecording)
```

Выполняет присваивание ReplayHelper.bPauseRecording из bInPauseRecording. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3217–3220

```
3219 Записывает в ReplayHelper.bPauseRecording значение bInPauseRecording
```

<a id="sym-1325166"></a>

## UDemoNetDriver::IsRecordingPaused

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3222 · function

```
bool UDemoNetDriver::IsRecordingPaused() const
```

AST · строки 3222–3225

```
3224 Возвращает ReplayHelper.bPauseRecording
```

<a id="sym-1325167"></a>

## UDemoNetDriver::ReplayStreamingReady

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3227 · function

```
void UDemoNetDriver::ReplayStreamingReady(const FStartStreamingResult & Result)
```

AST с фрагментами · строки 3227–3325

```
3229 Записывает в bIsWaitingForStream значение false
3230 Записывает в bWasStartStreamingSuccessful значение Result.WasSuccessful()
3232 Если (!bWasStartStreamingSuccessful)
3234   Если (Result.bRecording)
3236     Вызывает ReplayHelper.NotifyReplayError(EReplayResult::StreamerError)
3238   Иначе
3240     Вызывает ReplayHelper.NotifyReplayError(EReplayResult::ReplayNotFound)
3242   Завершает вызов без значения
3245 Если (!Result.bRecording)
3247   Объявляет — FString Error;
3249   Объявляет — const double StartTime = FPlatformTime::Seconds();
3251   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!InitConnectInternal(Error))
3254   Завершает вызов без значения
3256   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // InitConnectInternal calls ResetDemoState which will reset this, so restore the value bWasStartStreamingSuccessful = Result.WasSuccessful();
3261   Объявляет — const TCHAR* const SkipToLevelIndexOption = ReplayHelper.DemoURL.GetOption(TEXT("SkipToLevelIndex="), nullptr);
3262   Если (SkipToLevelIndexOption)
3264     Объявляет — int32 Index = FCString::Atoi(SkipToLevelIndexOption);
3265     Если (ReplayHelper.LevelNamesAndTimes.IsValidIndex(Index))
3267       Вызывает AddReplayTask(new FGotoTimeInSecondsTask(this, (float)ReplayHelper.LevelNamesAndTimes[Index].LevelChangeTimeInMS / 1000.0f))
3269     Иначе
3271       Вызывает UE_LOGF(LogDemo, Warning, "ReplayStreamingReady: SkipToLevelIndex was invalid: %d", Index)
3275   Если (CVarDemoJumpToEndOfLiveReplay.GetValueOnGameThread() != 0)
3277     Если (ReplayHelper.ReplayStreamer->IsLive() && ReplayHelper.ReplayStreamer->GetTotalDemoTime() > 15 * 1000)
3281       Если (FPlatformTime::Seconds() - StartTime < 10)
3283         Вызывает JumpToEndOfLiveReplay()
3285       Иначе
3287         Вызывает UE_LOGF(LogDemo, Log, "UDemoNetDriver::ReplayStreamingReady: Deferring checkpoint until next available time.")
3288         Вызывает AddReplayTask(new FJumpToLiveReplayTask(this))
3293   Если (UE_LOG_ACTIVE(LogDemo, Log))
3295     Объявляет — FString HeaderFlags;
3297     Цикл — for (uint32 i = 0; i < sizeof(EReplayHeaderFlags) * 8; ++i)
3299       Объявляет — EReplayHeaderFlags Flag = (EReplayHeaderFlags)(1 << i);
3301       Если (EnumHasAnyFlags(ReplayHelper.PlaybackDemoHeader.HeaderFlags, Flag))
3303         Обновляет HeaderFlags операцией += с (HeaderFlags.IsEmpty() ? TEXT("") : TEXT("|"))
3304         Обновляет HeaderFlags операцией += с LexToString(Flag)
3308     Вызывает UE_LOGF(LogDemo, Log, "ReplayStreamingReady: playing back replay [%ls] %ls, which was recorded on engine version %ls with flags [%ls]", *ReplayHelper.GetPlaybackGuid().ToString(EGuidFormats::Digits), *ReplayHelper.DemoURL.Map, *ReplayHelper.PlaybackDemoHeader.EngineVersion.ToString(), *HeaderFlags)
3311     Если (GetPlaybackReplayVersion() >= FReplayCustomVersion::RecordingMetadata)
3313       Вызывает UE_LOGF(LogDemo, Log, "ReplayStreamingReady: replay was recorded with: MinHz: %0.2f MaxHz: %0.2f FrameMS: %0.2f CheckpointMS: %0.2f Platform: [%ls] Config: [%ls] Target: [%ls]", ReplayHelper.PlaybackDemoHeader.MinRecordHz, ReplayHelper.PlaybackDemoHeader.MaxRecordHz, ReplayHelper.PlaybackDemoHeader.FrameLimitInMS, ReplayHelper.PlaybackDemoHeader.CheckpointLimitInMS, *ReplayHelper.PlaybackDemoHeader.Platform, LexToString(ReplayHelper.PlaybackDemoHeader.BuildConfig), LexToString(ReplayHelper.PlaybackDemoHeader.BuildTarget))
3319     Вызывает CSV_METADATA(TEXT("ReplayID"), *ReplayHelper.GetPlaybackGuid().ToString(EGuidFormats::Digits))
3323   Вызывает FNetworkReplayDelegates::OnReplayStarted.Broadcast(World)
```

<a id="sym-1325168"></a>

## UDemoNetDriver::GetExternalDataArrayForObject

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3327 · function

```
FReplayExternalDataArray * UDemoNetDriver::GetExternalDataArrayForObject(UObject * Object)
```

AST · строки 3327–3337

```
3329 Объявляет — FNetworkGUID NetworkGUID = GetNetGuidCache()->NetGUIDLookup.FindRef(Object);
3331 Если (!NetworkGUID.IsValid())
3333   Возвращает nullptr
3336 Возвращает ReplayHelper.ExternalDataToObjectMap.Find(NetworkGUID)
```

<a id="sym-1325169"></a>

## UDemoNetDriver::SetExternalDataForObject

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3339 · function

```
bool UDemoNetDriver::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

AST · строки 3339–3348

```
3341 Если (IsRecording())
3344   Возвращает ReplayHelper.SetExternalDataForObject(ClientConnections[0], OwningObject, Src, NumBits)
3347 Возвращает false
```

<a id="sym-1325170"></a>

## UDemoNetDriver::RestoreComponentState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3350 · function

```
void UDemoNetDriver::RestoreComponentState(UActorComponent * ActorComp,FRollbackNetStartupActorInfo & RollbackActor)
```

AST · строки 3350–3366

```
3352 Объявляет — TSharedPtr<FRepLayout> SubObjLayout = GetObjectClassRepLayout(ActorComp->GetClass());
3353 Если (SubObjLayout.IsValid())
3355   Объявляет — TSharedPtr<FRepState> RepState = RollbackActor.SubObjRepState.FindRef(ActorComp->GetFullName());
3356   Объявляет — FReceivingRepState* SubObjReceivingRepState = RepState.IsValid() ? RepState->GetReceivingRepState() : nullptr;
3358   Если (SubObjReceivingRepState)
3360     Объявляет — FRepObjectDataBuffer ActorCompData(ActorComp);
3361     Объявляет — FConstRepShadowDataBuffer ShadowData(SubObjReceivingRepState->StaticBuffer.GetData());
3363     Вызывает SubObjLayout->DiffStableProperties(&SubObjReceivingRepState->RepNotifies, nullptr, ActorCompData, ShadowData)
```

<a id="sym-1325171"></a>

## UDemoNetDriver::RespawnNecessaryNetStartupActors

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3368 · function

```
void UDemoNetDriver::RespawnNecessaryNetStartupActors(TArray<AActor * > & SpawnedActors,ULevel * Level)
```

AST · строки 3368–3573

```
3370 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RespawnNecessaryNetStartupActors)
3372 Объявляет — TGuardValue<bool> RestoringStartupActors(bIsRestoringStartupActors, true);
3374 Объявляет — const FName FilterLevelName = Level ? Level->GetOutermost()->GetFName() : NAME_None;
3376 Цикл — for (auto RollbackIt = RollbackNetStartupActors.CreateIterator(); RollbackIt; ++RollbackIt)
3378   Если (ReplayHelper.PlaybackDeletedNetStartupActors.Contains(RollbackIt.Key()))
3381     Переходит к следующей итерации — continue;
3384   Объявляет — FRollbackNetStartupActorInfo& RollbackActor = RollbackIt.Value();
3387   Если ((Level != nullptr) && (RollbackActor.LevelName != FilterLevelName))
3389     Переходит к следующей итерации — continue;
3392   Если (HasLevelStreamingFixes())
3394     Объявляет — const FString LevelPackageName = UWorld::RemovePIEPrefix(RollbackActor.LevelName.ToString());
3397     Если (!ReplayHelper.LevelStatusesByName.Contains(LevelPackageName))
3399       Переходит к следующей итерации — continue;
3402     Объявляет — FReplayHelper::FLevelStatus& LevelStatus = ReplayHelper.GetLevelStatus(LevelPackageName);
3403     Если (!LevelStatus.bIsReady)
3405       Переходит к следующей итерации — continue;
3409   Объявляет — ULevel* RollbackActorLevel = ReplayHelper.WeakLevelsByName.FindRef(RollbackActor.LevelName).Get();
3411   Если (!ensureMsgf(RollbackActorLevel, TEXT("RespawnNecessaryNetStartupActors: Rollback actor level is nullptr: %s"), *RollbackActor.Name.ToString()))
3413     Переходит к следующей итерации — continue;
3416   Объявляет — AActor* ExistingActor = FindObjectFast<AActor>(RollbackActorLevel, RollbackActor.Name);
3417   Если (ExistingActor)
3419     Вызывает ensureMsgf((!IsValidChecked(ExistingActor) || ExistingActor->IsUnreachable()), TEXT("RespawnNecessaryNetStartupActors: Renaming rollback actor that wasn't destroyed: %s"), *GetFullNameSafe(ExistingActor))
3420     Вызывает ExistingActor->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
3423   Объявляет — FActorSpawnParameters SpawnInfo;
3425   Записывает в SpawnInfo.Template значение CastChecked<AActor>(RollbackActor.Archetype)
3426   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
3427   Записывает в SpawnInfo.bNoFail значение true
3428   Записывает в SpawnInfo.Name значение RollbackActor.Name
3429   Записывает в SpawnInfo.OverrideLevel значение RollbackActorLevel
3430   Записывает в SpawnInfo.bDeferConstruction значение true
3432   Объявляет — const FTransform SpawnTransform = FTransform(RollbackActor.Rotation, RollbackActor.Location, RollbackActor.Scale3D);
3434   Объявляет — AActor* Actor = World->SpawnActor(RollbackActor.Archetype->GetClass(), &SpawnTransform, SpawnInfo);
3435   Если (Actor)
3437     Если (!ensure( Actor->GetFullName() == RollbackIt.Key()))
3439       Вызывает UE_LOGF(LogDemo, Log, "RespawnNecessaryNetStartupActors: NetStartupRollbackActor name doesn't match original: %ls, %ls", *Actor->GetFullName(), *RollbackIt.Key())
3442     Объявляет — bool bValidObjReferences = true;
3444     Перебор — for (UObject* ObjRef : RollbackActor.ObjReferences)
3446       Если (!IsValid(ObjRef))
3448         Записывает в bValidObjReferences значение false
3449         Вызывает UE_LOGF(LogDemo, Warning, "RespawnNecessaryNetStartupActors: Rollback actor reference was gc'd, skipping state restore: %ls", *GetFullNameSafe(Actor))
3450         Выходит из ближайшего цикла или switch — break;
3454     Объявляет — TSharedPtr<FRepLayout> RepLayout = GetObjectClassRepLayout(Actor->GetClass());
3455     Объявляет — FReceivingRepState* ReceivingRepState = RollbackActor.RepState.IsValid() ? RollbackActor.RepState->GetReceivingRepState() : nullptr;
3458     Если (RepLayout.IsValid() && ReceivingRepState && bValidObjReferences)
3460       Объявляет — const ENetRole SavedRole = Actor->GetLocalRole();
3462       Объявляет — FRepObjectDataBuffer ActorData(Actor);
3463       Объявляет — FConstRepShadowDataBuffer ShadowData(ReceivingRepState->StaticBuffer.GetData());
3465       Вызывает RepLayout->DiffStableProperties(&ReceivingRepState->RepNotifies, nullptr, ActorData, ShadowData)
3467       Вызывает Actor->SetRole(SavedRole)
3470     Вызывает check(Actor->GetRemoteRole() != ROLE_Authority)
3472     Записывает в Actor->bNetStartup значение true
3474     Если (Actor->GetLocalRole() == ROLE_Authority)
3476       Вызывает Actor->SwapRoles()
3479     Объявляет — TSet<UActorComponent*> DiffedComponents;
3481     Если (bValidObjReferences)
3484       Перебор — for (UActorComponent* ActorComp : Actor->GetComponents())
3486         Если (ActorComp)
3488           Вызывает RestoreComponentState(ActorComp, RollbackActor)
3490           Вызывает DiffedComponents.Add(ActorComp)
3496     Вызывает Actor->UpdateComponentTransforms()
3499     Вызывает Actor->FinishSpawning(SpawnTransform, true)
3501     Если (bValidObjReferences)
3504       Перебор — for (UActorComponent* ActorComp : Actor->GetComponents())
3507         Если (ActorComp && !DiffedComponents.Contains(ActorComp))
3509           Вызывает RestoreComponentState(ActorComp, RollbackActor)
3515     Вызывает Actor->UpdateComponentTransforms()
3516     Вызывает Actor->MarkComponentsRenderStateDirty()
3520     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(PostNetInit)
3521     Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_PostNetInit)
3522     Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/NetworkPostInit"))
3523     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Actor->GetPackage(), ELLMTagSet::Assets)
3524     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Actor->GetClass(), ELLMTagSet::AssetClasses)
3525     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Actor, Actor->GetClass())
3526     Вызывает Actor->PostNetInit()
3530     Если (RepLayout.IsValid() && ReceivingRepState)
3532       Если (ReceivingRepState->RepNotifies.Num() > 0)
3534         Вызывает RepLayout->CallRepNotifies(ReceivingRepState, Actor)
3536         Вызывает Actor->PostRepNotifies()
3540     Если (bValidObjReferences)
3543       Перебор — for (UActorComponent* ActorComp : Actor->GetComponents())
3545         Если (ActorComp)
3547           Объявляет — TSharedPtr<FRepLayout> SubObjLayout = GetObjectClassRepLayout(ActorComp->GetClass());
3548           Если (SubObjLayout.IsValid())
3550             Объявляет — TSharedPtr<FRepState> RepState = RollbackActor.SubObjRepState.FindRef(ActorComp->GetFullName());
3551             Объявляет — FReceivingRepState* SubObjReceivingRepState = RepState.IsValid() ? RepState->GetReceivingRepState() : nullptr;
3553             Если (SubObjReceivingRepState && SubObjReceivingRepState->RepNotifies.Num() > 0)
3555               Вызывает SubObjLayout->CallRepNotifies(SubObjReceivingRepState, ActorComp)
3557               Вызывает ActorComp->PostRepNotifies()
3564     Вызывает check(Actor->GetRemoteRole() == ROLE_Authority)
3566     Вызывает SpawnedActors.Add(Actor)
3569   Вызывает RollbackIt.RemoveCurrent()
3572 Вызывает RollbackNetStartupActors.Compact()
```

<a id="sym-1325172"></a>

## UDemoNetDriver::PrepFastForwardLevels

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3575 · function

```
void UDemoNetDriver::PrepFastForwardLevels()
```

AST · строки 3575–3614

```
3577 Если (!HasLevelStreamingFixes() || ReplayHelper.NewStreamingLevelsThisFrame.Num() == 0)
3579   Завершает вызов без значения
3582 Вызывает check(!bIsFastForwarding)
3583 Вызывает check(!ReplayHelper.bIsLoadingCheckpoint)
3586 Перебор — for (TWeakObjectPtr<UObject>& WeakLevel : ReplayHelper.NewStreamingLevelsThisFrame)
3589   Если (ULevel* Level = CastChecked<ULevel>(WeakLevel.Get()))
3591     Если (!ensure(!ReplayHelper.LevelsPendingFastForward.Contains(Level)))
3593       Вызывает UE_LOGF(LogDemo, Warning, "FastForwardLevels - NewStreamingLevel found in Pending list! %ls", *GetFullName(Level))
3594       Переходит к следующей итерации — continue;
3597     Вызывает ReplayHelper.LevelsPendingFastForward.Add(Level)
3601 Вызывает ReplayHelper.NewStreamingLevelsThisFrame.Empty()
3603 Если (ReplayHelper.LevelsPendingFastForward.Num() == 0 || LastProcessedPacketTime == 0.f || // If there's already a FastForwardLevelsTask or GotoTimeTask, then we don't need // to add another (as the levels will get picked up by either of those). IsNamedTaskInQueue(ReplayTaskNames::GotoTimeInSecondsTask) || IsNamedTaskInQueue(ReplayTaskNames::FastForwardLevelsTask))
3610   Завершает вызов без значения
3613 Вызывает AddReplayTask(new FFastForwardLevelsTask(this))
```

<a id="sym-1325173"></a>

## UDemoNetDriver::ProcessFastForwardPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3616 · function

```
bool UDemoNetDriver::ProcessFastForwardPackets(TArrayView<FPlaybackPacket> Packets,const TSet<int32> & LevelIndices)
```

AST · строки 3616–3658

```
3619 Перебор — for (FPlaybackPacket& Packet : Packets)
3622   Если (Packet.SeenLevelIndex == 0)
3624     Вызывает UE_LOGF(LogDemo, Warning, "ProcessFastForwardPackets: Skipping packet with no seen level index")
3625     Переходит к следующей итерации — continue;
3630   Если (!ensureMsgf(Packet.TimeSeconds <= GetDemoCurrentTime(), TEXT("UDemoNetDriver::FastForwardLevels: Read packet beyond DemoCurrentTime DemoTime = %f PacketTime = %f"), GetDemoCurrentTime(), Packet.TimeSeconds))
3632     Выходит из ближайшего цикла или switch — break;
3635   Если (ReplayHelper.SeenLevelStatuses.IsValidIndex(Packet.SeenLevelIndex - 1))
3637     Объявляет — const FReplayHelper::FLevelStatus& LevelStatus = ReplayHelper.GetLevelStatus(Packet.SeenLevelIndex);
3638     Объявляет — const bool bCareAboutLevel = LevelIndices.Contains(LevelStatus.LevelIndex);
3640     Если (bCareAboutLevel)
3644       Если (!ProcessPacket(Packet.Data.GetData(), Packet.Data.Num()))
3646         Вызывает UE_LOGF(LogDemo, Warning, "FastForwardLevel failed to process packet")
3647         Возвращает false
3651   Иначе
3653     Вызывает UE_LOGF(LogDemo, Warning, "FastForwardLevel could not process packet with invalid seen level index")
3657 Возвращает true
```

<a id="sym-1325174"></a>

## UDemoNetDriver::FastForwardLevels

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3660 · function

```
bool UDemoNetDriver::FastForwardLevels(const FGotoResult & GotoResult)
```

AST · строки 3660–4011

```
3662 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FastForwardLevels time"), STAT_FastForwardLevelTime, STATGROUP_Net)
3664 Объявляет — FArchive* CheckpointArchive = GetReplayStreamer()->GetCheckpointArchive();
3666 Вызывает PauseChannels(false)
3671 Если (GetNextQueuedTaskName() == ReplayTaskNames::GotoTimeInSecondsTask)
3676   Вызывает ActiveReplayTask.Reset()
3677   Возвращает false
3682 Объявляет — TSet<int32> LevelIndices;
3683 Объявляет — TSet<TWeakObjectPtr<AActor>> StartupActors;
3684 Объявляет — TSet<ULevel*> LocalLevels;
3687 Вызывает LevelIndices.Reserve(ReplayHelper.LevelsPendingFastForward.Num())
3688 Вызывает StartupActors.Reserve(ReplayHelper.LevelsPendingFastForward.Num() * 4)
3690 Объявляет — struct FLocalReadPacketsHelper { FLocalReadPacketsHelper(UDemoNetDriver& InDriver, const float InLastPacketTime): Driver(InDriver), LastPacketTime(InLastPacketTime) { } // @return True if another read can be attempted, false otherwise. bool ReadPackets(FArchive& Ar) { // Grab the packets, and make sure the stream is OK. PreFramePos = Ar.Tell(); NumPackets = Packets.Num(); if (!Driver.ReadDemoFrameIntoPlaybackPackets(Ar, Packets, true, &LastReadTime)) { bErrorOccurred = true; return false; } // In case the archive had more data than we needed, we'll try to leave it where we left off
			// before the level fast forward.
			else if (LastReadTime > LastPacketTime)
			{
				Ar.Seek(PreFramePos);
				if (ensure(NumPackets != 0))
				{
					Packets.RemoveAt(NumPackets, Packets.Num() - NumPackets);
				}
				return false;
			}

			return true;
		}

		bool IsError() const
		{
			return bErrorOccurred;
		}

		TArray<FPlaybackPacket> Packets;

	private:

		UDemoNetDriver& Driver;
		const float LastPacketTime;

		// We only want to process packets that are before anything we've currently processed. // Further, we want to make sure that we leave the archive in a good state for later use. int32 NumPackets = 0; float LastReadTime = 0; FArchivePos PreFramePos = 0; bool bErrorOccurred = false; } ReadPacketsHelper(*this, LastProcessedPacketTime);
3747 Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Empty()
3749 Вызывает PlaybackDeltaCheckpointData.Empty()
3751 Объявляет — TArray<TInterval<int32>> DeltaCheckpointPacketIntervals;
3752 Объявляет — const bool bDeltaCheckpoint = HasDeltaCheckpoints();
3755 Объявляет — auto IgnoreReceivedExportGUIDs = Cast<UPackageMapClient>(ServerConnection->PackageMap)->ScopedIgnoreReceivedExportGUIDs();
3758 Если (CheckpointArchive->TotalSize() != 0)
3760   Вызывает ReplayHelper.SetPlaybackNetworkVersions(*CheckpointArchive)
3762   Записывает в CheckpointArchive->ArMaxSerializeSize значение FReplayHelper::MAX_DEMO_STRING_SERIALIZATION_SIZE
3764   Объявляет — TGuardValue<bool> LoadingCheckpointGuard(ReplayHelper.bIsLoadingCheckpoint, true);
3766   Объявляет — FReplayCustomVersion::Type PlaybackReplayVersion = GetPlaybackReplayVersion();
3768   Тело цикла — do
3770     Объявляет — FArchivePos MaxArchivePos = 0;
3772     Если (bDeltaCheckpoint)
3774       Объявляет — uint32 CheckpointSize = 0;
3775       Операция — *CheckpointArchive << CheckpointSize
3777       Записывает в MaxArchivePos значение CheckpointArchive->Tell() + CheckpointSize
3780     Объявляет — TGuardValue<int64> MaxArchivePosGuard(MaxArchiveReadPos, MaxArchivePos);
3782     Объявляет — FArchivePos PacketOffset = 0;
3783     Операция — *CheckpointArchive << PacketOffset
3785     Обновляет PacketOffset операцией += с CheckpointArchive->Tell()
3787     Объявляет — int32 LevelIndex = INDEX_NONE;
3788     Операция — *CheckpointArchive << LevelIndex
3790     Если (bDeltaCheckpoint)
3792       Объявляет — TUniquePtr<FDeltaCheckpointData>& CheckpointData = PlaybackDeltaCheckpointData.Emplace_GetRef(new FDeltaCheckpointData());
3794       Вызывает ReplayHelper.ReadDeletedStartupActors(ServerConnection, *CheckpointArchive, CheckpointData->DestroyedNetStartupActors)
3795       Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Append(CheckpointData->DestroyedNetStartupActors)
3797       Операция — *CheckpointArchive << CheckpointData->DestroyedDynamicActors
3798       Операция — *CheckpointArchive << CheckpointData->ChannelsToClose
3800     Иначе
3802       Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Empty()
3804       Вызывает ReplayHelper.ReadDeletedStartupActors(ServerConnection, *CheckpointArchive, ReplayHelper.PlaybackDeletedNetStartupActors)
3807     Вызывает CheckpointArchive->Seek(PacketOffset)
3809     Объявляет — int32 DeltaPacketStartIndex = INDEX_NONE;
3810     Если (bDeltaCheckpoint)
3812       Записывает в DeltaPacketStartIndex значение ReadPacketsHelper.Packets.Num()
3815     Если (!ReadPacketsHelper.ReadPackets(*CheckpointArchive) && ReadPacketsHelper.IsError())
3817       Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetDriver::FastForwardLevels: Failed to read packets from Checkpoint.")
3818       Вызывает ReplayHelper.NotifyReplayError(EReplayResult::Unknown)
3819       Возвращает false
3822     Если (bDeltaCheckpoint)
3824       Объявляет — const int32 DeltaPacketEndIndex = ReadPacketsHelper.Packets.Num() - 1;
3825       Если (DeltaPacketEndIndex >= DeltaPacketStartIndex)
3827         Вызывает DeltaCheckpointPacketIntervals.Emplace(DeltaPacketStartIndex, DeltaPacketEndIndex)
3768   Условие продолжения — (!CheckpointArchive->IsError() && (CheckpointArchive->Tell() < CheckpointArchive->TotalSize()))
3835 Объявляет — FArchive* StreamingAr = GetReplayStreamer()->GetStreamingArchive();
3836 Вызывает check(StreamingAr)
3838 Вызывает ReplayHelper.SetPlaybackNetworkVersions(*StreamingAr)
3840 Объявляет — int32 StreamPacketStartIndex = INDEX_NONE;
3841 Если (bDeltaCheckpoint)
3843   Записывает в StreamPacketStartIndex значение ReadPacketsHelper.Packets.Num()
3846 Цикл с условием — while (!StreamingAr->AtEnd() && GetReplayStreamer()->IsDataAvailable() && ReadPacketsHelper.ReadPackets(*StreamingAr))
3846   Операция — ;
3848 Если (ReadPacketsHelper.IsError())
3850   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetDriver::FastForwardLevels: Failed to read packets from Stream.")
3851   Вызывает ReplayHelper.NotifyReplayError(EReplayResult::Serialization)
3852   Возвращает false
3855 Если (bDeltaCheckpoint)
3857   Объявляет — const int32 StreamPacketEndIndex = ReadPacketsHelper.Packets.Num() - 1;
3858   Если (StreamPacketEndIndex >= StreamPacketStartIndex)
3860     Вызывает DeltaCheckpointPacketIntervals.Emplace(StreamPacketStartIndex, StreamPacketEndIndex)
3866 Вызывает check(ReadPacketsHelper.Packets.Num() > 0)
3869 Объявляет — TGuardValue<bool> RestoringStartupActors(bIsRestoringStartupActors, true);
3870 Перебор — for (ULevel* Level : ReplayHelper.LevelsPendingFastForward)
3873   Объявляет — FReplayHelper::FLevelStatus& LevelStatus = ReplayHelper.GetLevelStatus(ReplayHelper.GetLevelPackageName(*Level));
3874   Вызывает LevelIndices.Add(LevelStatus.LevelIndex)
3875   Записывает в LevelStatus.bIsReady значение true
3877   Объявляет — TSet<TWeakObjectPtr<AActor>> LevelActors;
3878   Перебор — for (AActor* Actor : Level->Actors)
3880     Если (Actor == nullptr || !Actor->IsNetStartupActor())
3882       Переходит к следующей итерации — continue;
3884     Иначе
3884       Если (ReplayHelper.PlaybackDeletedNetStartupActors.Contains(Actor->GetFullName()))
3888         Вызывает QueueNetStartupActorForRollbackViaDeletion(Actor)
3889         Вызывает World->DestroyActor(Actor, true)
3891       Иначе
3893         Если (RollbackNetStartupActors.Contains(Actor->GetFullName()))
3895           Вызывает World->DestroyActor(Actor, true)
3897         Иначе
3899           Вызывает StartupActors.Add(Actor)
3904   Объявляет — TArray<AActor*> SpawnedActors;
3905   Вызывает RespawnNecessaryNetStartupActors(SpawnedActors, Level)
3907   Перебор — for (AActor* Actor : SpawnedActors)
3909     Вызывает StartupActors.Add(Actor)
3912   Вызывает LocalLevels.Add(Level)
3916 Вызывает ReplayHelper.LevelsPendingFastForward.Reset()
3919 Объявляет — TGuardValue<bool> FastForward(bIsFastForwarding, true);
3920 Объявляет — FScopedAllowExistingChannelIndex ScopedAllowExistingChannelIndex(ServerConnection);
3922 Если (bDeltaCheckpoint)
3924   Объявляет — UDemoNetConnection* DemoConnection = CastChecked<UDemoNetConnection>(ServerConnection);
3926   Цикл — for (int32 i = 0; i < DeltaCheckpointPacketIntervals.Num(); ++i)
3928     Если (PlaybackDeltaCheckpointData.IsValidIndex(i))
3930       Вызывает check(PlaybackDeltaCheckpointData[i].IsValid())
3932       Перебор — for (auto& ChannelPair : PlaybackDeltaCheckpointData[i]->ChannelsToClose)
3934         Если (UActorChannel* ActorChannel = DemoConnection->GetOpenChannelMap().FindRef(ChannelPair.Key))
3936           Если (AActor* Actor = ActorChannel->GetActor())
3938             Если (LocalLevels.Contains(Actor->GetLevel()))
3940               Вызывает ActorChannel->ConditionalCleanUp(true, ChannelPair.Value)
3947     Вызывает check(DeltaCheckpointPacketIntervals[i].IsValid())
3948     Вызывает check(ReadPacketsHelper.Packets.IsValidIndex(DeltaCheckpointPacketIntervals[i].Min))
3949     Вызывает check(ReadPacketsHelper.Packets.IsValidIndex(DeltaCheckpointPacketIntervals[i].Min + DeltaCheckpointPacketIntervals[i].Size()))
3951     Вызывает ProcessFastForwardPackets(MakeArrayView<FPlaybackPacket>(&ReadPacketsHelper.Packets[DeltaCheckpointPacketIntervals[i].Min], DeltaCheckpointPacketIntervals[i].Size() + 1), LevelIndices)
3954 Иначе
3956   Вызывает ProcessFastForwardPackets(ReadPacketsHelper.Packets, LevelIndices)
3960 Если (ensure(ServerConnection != nullptr))
3966   Объявляет — TArray<UActorChannel*> ChannelsToUpdate;
3967   Вызывает ChannelsToUpdate.Reserve(StartupActors.Num())
3969   Перебор — for (UChannel* Channel : ServerConnection->OpenChannels)
3972     Если (Channel == nullptr || Channel->ChName != NAME_Actor)
3974       Переходит к следующей итерации — continue;
3978     Объявляет — UActorChannel* const ActorChannel = static_cast<UActorChannel*>(Channel);
3979     Если (AActor* Actor = ActorChannel->GetActor())
3981       Объявляет — const bool bDynamicInLevel = !Actor->IsNetStartupActor() && LocalLevels.Contains(Actor->GetLevel());
3985       Если (bDynamicInLevel || StartupActors.Contains(Actor))
3987         Вызывает ChannelsToUpdate.Add(ActorChannel)
3989         Вызывает DiffActorProperties(ActorChannel)
3994   Перебор — for (UActorChannel* Channel : ChannelsToUpdate)
3996     Перебор — for (auto& ReplicatorPair : Channel->ReplicationMap)
3998       Вызывает ReplicatorPair.Value->CallRepNotifies(true)
4002   Объявляет — auto CallRepNotifies = [](FObjectKey OwnerActorKey, FObjectKey ObjectKey, const TSharedRef<FObjectReplicator>& ReplicatorRef) { ReplicatorRef->CallRepNotifies(true); };
4007   Вызывает ServerConnection->ExecuteOnAllDormantReplicators(CallRepNotifies)
4010 Возвращает true
```

<a id="sym-1325175"></a>

## UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::FLocalReadPacketsHelper

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3692 · function

```
UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::FLocalReadPacketsHelper(UDemoNetDriver & InDriver,const float InLastPacketTime)
```

AST · строки 3692–3696

```
3692 Инициализирует — : Driver(InDriver), LastPacketTime(InLastPacketTime)
3695 Пустое тело функции.
```

<a id="sym-1325176"></a>

## UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::ReadPackets

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3699 · function

```
bool UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::ReadPackets(FArchive & Ar)
```

AST · строки 3699–3723

```
3702 Записывает в PreFramePos значение Ar.Tell()
3703 Записывает в NumPackets значение Packets.Num()
3704 Если (!Driver.ReadDemoFrameIntoPlaybackPackets(Ar, Packets, true, &LastReadTime))
3706   Записывает в bErrorOccurred значение true
3707   Возвращает false
3712 Иначе
3712   Если (LastReadTime > LastPacketTime)
3714     Вызывает Ar.Seek(PreFramePos)
3715     Если (ensure(NumPackets != 0))
3717       Вызывает Packets.RemoveAt(NumPackets, Packets.Num() - NumPackets)
3719     Возвращает false
3722 Возвращает true
```

<a id="sym-1325177"></a>

## UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::IsError

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 3725 · function

```
bool UDemoNetDriver::FastForwardLevels::FLocalReadPacketsHelper::IsError() const
```

AST · строки 3725–3728

```
3727 Возвращает bErrorOccurred
```

<a id="sym-1325178"></a>

## UDemoNetDriver::FastForwardLevels::__anon0f5212d00f02

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4003 · function

```
UDemoNetDriver::FastForwardLevels::__anon0f5212d00f02(FObjectKey OwnerActorKey, FObjectKey ObjectKey, const TSharedRef<FObjectReplicator>& ReplicatorRef)
```

Лямбда AST · строки 4003–4005

```
4002 Захват лямбды — []
4004 Вызывает ReplicatorRef->CallRepNotifies(true)
```

<a id="sym-1325179"></a>

## UDemoNetDriver::LoadCheckpoint

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4013 · function

```
bool UDemoNetDriver::LoadCheckpoint(const FGotoResult & GotoResult)
```

AST с фрагментами · строки 4013–4622

```
4015 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("LoadCheckpoint time"), STAT_ReplayCheckpointLoadTime, STATGROUP_Net)
4017 Объявляет — FArchive* GotoCheckpointArchive = GetReplayStreamer()->GetCheckpointArchive();
4019 Вызывает check(GotoCheckpointArchive != nullptr)
4020 Вызывает check(!bIsFastForwardingForCheckpoint)
4021 Вызывает check(!bIsFastForwarding)
4023 Вызывает ReplayHelper.SetPlaybackNetworkVersions(*GotoCheckpointArchive)
4025 Записывает в GotoCheckpointArchive->ArMaxSerializeSize значение FReplayHelper::MAX_DEMO_STRING_SERIALIZATION_SIZE
4027 Объявляет — int32 LevelForCheckpoint = 0;
4029 Объявляет — const bool bDeltaCheckpoint = HasDeltaCheckpoints();
4031 Если (bDeltaCheckpoint)
4033   Если (GotoCheckpointArchive->TotalSize() > 0)
4035     Объявляет — uint32 CheckpointSize = 0;
4036     Операция — *GotoCheckpointArchive << CheckpointSize
4040 Если (HasLevelStreamingFixes())
4043   Если (GotoCheckpointArchive->TotalSize() > 0)
4045     Объявляет — FArchivePos PacketOffset = 0;
4046     Операция — *GotoCheckpointArchive << PacketOffset
4049   Вызывает ReplayHelper.ResetLevelStatuses()
4052 Вызывает ReplayHelper.ResetLevelMap()
4054 Записывает в LastProcessedPacketTime значение 0.f
4055 Записывает в ReplayHelper.LatestReadFrameTime значение 0.f
4057 Объявляет — FReplayCustomVersion::Type PlaybackReplayVersion = GetPlaybackReplayVersion();
4059 Если (GotoCheckpointArchive->TotalSize() > 0)
4061   Операция — *GotoCheckpointArchive << LevelForCheckpoint
4064 Вызывает check(World)
4066 Если (LevelForCheckpoint != GetCurrentLevelIndex())
4068   Вызывает World->GetGameInstance()->OnSeamlessTravelDuringReplay()
4070   Цикл — for (FActorIterator ActorIt(World); ActorIt; ++ActorIt)
4072     Вызывает World->DestroyActor(*ActorIt, true)
4076   Вызывает GetNetGuidCache()->ResetCacheForDemo()
4080   Вызывает SpectatorControllers.Empty(CleanUpSplitscreenConnections(true) + 1)
4081   Записывает в SpectatorController значение nullptr
4083   Вызывает ServerConnection->Close()
4084   Вызывает ServerConnection->CleanUp()
4088   Записывает в ServerConnection значение NewObject<UNetConnection>(GetTransientPackage(), UDemoNetConnection::StaticClass())
4090   Объявляет — FURL ConnectURL;
4091   Записывает в ConnectURL.Map значение ReplayHelper.DemoURL.Map
4092   Вызывает ServerConnection->InitConnection(this, USOCK_Pending, ConnectURL, 1000000)
4094   Вызывает GEngine->ForceGarbageCollection(true)
4096   Вызывает ProcessSeamlessTravel(LevelForCheckpoint)
4097   Вызывает SetCurrentLevelIndex(LevelForCheckpoint)
4099   Если (GotoCheckpointArchive->TotalSize() != 0 && GotoCheckpointArchive->TotalSize() != INDEX_NONE)
4101     Вызывает GotoCheckpointArchive->Seek(0)
4104   Возвращает false
4109 Если (SpectatorController != nullptr)
4112   Вызывает AddNonQueuedActorForScrubbing(SpectatorController)
4116 Объявляет — FNetworkGUID ViewTargetGUID;
4118 Если (SpectatorController && SpectatorController->GetViewTarget())
4120   Записывает в ViewTargetGUID значение GetNetGuidCache()->NetGUIDLookup.FindRef(SpectatorController->GetViewTarget())
4122   Если (ViewTargetGUID.IsValid())
4124     Вызывает AddNonQueuedActorForScrubbing(SpectatorController->GetViewTarget())
4128 Вызывает PauseChannels(false)
4130 Вызывает FNetworkReplayDelegates::OnPreScrub.Broadcast(World)
4132 Записывает в ReplayHelper.bIsLoadingCheckpoint значение true
4134 Операция — struct FPreservedNetworkGUIDEntry { FPreservedNetworkGUIDEntry(const FNetworkGUID InNetGUID, const AActor* const InActor) : NetGUID(InNetGUID), Actor(InActor) {} FNetworkGUID NetGUID; const AActor* Actor; }
4145 Объявляет — TArray<FPreservedNetworkGUIDEntry> NetGUIDsToPreserve;
4147 Если (!ensureMsgf(TrackedRewindActorsByGUID.Num() == 0, TEXT("LoadCheckpoint: TrackedRewindAcotrsByGUID list not empty!")))
4149   Вызывает TrackedRewindActorsByGUID.Empty()
4152 Объявляет — TSet<const AActor*> KeepAliveActors;
4156 Объявляет — auto HasPlayerSpectatorRef = [this](const AActor* InActor) -> bool { for (const APlayerController* CurSpectator : SpectatorControllers) { if (IsValid(CurSpectator) && (InActor == CurSpectator || InActor == CurSpectator->GetSpectatorPawn() || InActor->IsOwnedBy(CurSpectator))) { return true; } } return false; };
4171 Цикл — for (FActorIterator ActorIt(World); ActorIt; ++ActorIt)
4173   Объявляет — AActor* CurrentActor = *ActorIt;
4180   Если (CurrentActor->bAlwaysRelevant)
4182     Вызывает AddNonQueuedActorForScrubbing(CurrentActor)
4185   Объявляет — const bool bShouldPreserveForPlayerController = HasPlayerSpectatorRef(CurrentActor);
4186   Объявляет — const bool bShouldPreserveForRewindability = (CurrentActor->bReplayRewindable && !CurrentActor->IsNetStartupActor());
4188   Если (bShouldPreserveForPlayerController || bShouldPreserveForRewindability)
4193     Объявляет — const FNetworkGUID FoundGUID = GetNetGuidCache()->NetGUIDLookup.FindRef(CurrentActor);
4195     Если (FoundGUID.IsValid())
4197       Вызывает NetGUIDsToPreserve.Emplace(FoundGUID, CurrentActor)
4199       Если (bShouldPreserveForRewindability)
4201         Вызывает TrackedRewindActorsByGUID.Add(FoundGUID)
4205     Вызывает KeepAliveActors.Add(CurrentActor)
4206     Переходит к следующей итерации — continue;
4211   Если (CurrentActor->IsNetStartupActor())
4214     Если (CurrentActor->bReplayRewindable)
4216       Вызывает CurrentActor->RewindForReplay()
4218     Вызывает KeepAliveActors.Add(CurrentActor)
4219     Переходит к следующей итерации — continue;
4222   Вызывает World->DestroyActor(CurrentActor, true)
4226 Вызывает World->HandleTimelineScrubbed()
4229 Цикл — for (int32 i = ServerConnection->OpenChannels.Num() - 1; i >= 0; i--)
4231   Объявляет — UChannel* OpenChannel = ServerConnection->OpenChannels[i];
4232   Если ( OpenChannel != nullptr )
4234     Объявляет — UActorChannel* ActorChannel = Cast<UActorChannel>(OpenChannel);
4235     Если (ActorChannel != nullptr && KeepAliveActors.Contains(ActorChannel->Actor))
4237       Вызывает ActorChannel->ReleaseReferences(false)
4242 Если (ServerConnection->OwningActor == SpectatorController)
4244   Записывает в ServerConnection->OwningActor значение nullptr
4247 Вызывает ReplayHelper.ExternalDataToObjectMap.Empty()
4249 Вызывает PlaybackPackets.Empty()
4250 Вызывает ReplayHelper.PlaybackFrames.Empty()
4253 Объявляет — TGuardValue<bool> RestoringStartupActors(bIsRestoringStartupActors, true);
4256 Цикл — for (FActorIterator ActorIt(World); ActorIt; ++ActorIt)
4258   Если (RollbackNetStartupActors.Contains(ActorIt->GetFullName()))
4260     Вызывает World->DestroyActor(*ActorIt, true)
4266 Вызывает CleanUpSplitscreenConnections(false)
4267 Вызывает ServerConnection->Close()
4268 Вызывает ServerConnection->CleanUp()
4270 Вызывает FNetworkReplayDelegates::OnScrubTeardown.Broadcast(World)
4273 Если (CVarDemoLoadCheckpointGarbageCollect.GetValueOnGameThread() != 0)
4275   Вызывает GEngine->ForceGarbageCollection(true)
4278 Объявляет — FURL ConnectURL;
4279 Записывает в ConnectURL.Map значение ReplayHelper.DemoURL.Map
4281 Записывает в ServerConnection значение NewObject<UNetConnection>(GetTransientPackage(), UDemoNetConnection::StaticClass())
4282 Вызывает ServerConnection->InitConnection( this, USOCK_Pending, ConnectURL, 1000000 )
4285 Вызывает ReplayHelper.SetPlaybackNetworkVersions(ServerConnection)
4288 Вызывает CreateInitialClientChannels()
4291 Перебор — for (APlayerController* CurController : SpectatorControllers)
4293   Если (CurController != SpectatorController)
4295     Вызывает RestoreConnectionPostScrub(CurController, CreateChild(ServerConnection))
4302 Если (!ensure(GetNetGuidCache()->NetGUIDLookup.FindRef(SpectatorController).IsValid() == (SpectatorController != nullptr)))
4304   Вызывает UE_LOGF(LogDemo, Log, "LoadCheckpoint: SpectatorController is null and a valid GUID for null was found in the GuidCache. SpectatorController = %ls", *GetFullNameSafe(SpectatorController))
4309 Вызывает FlushAsyncLoading()
4310 Вызывает GetNetGuidCache()->ResetCacheForDemo()
4313 Перебор — for (const FPreservedNetworkGUIDEntry& PreservedEntry : NetGUIDsToPreserve)
4315   Вызывает check(PreservedEntry.NetGUID.IsValid())
4317   Объявляет — FNetGuidCacheObject& CacheObject = GetNetGuidCache()->ObjectLookup.FindOrAdd(PreservedEntry.NetGUID);
4319   Записывает в CacheObject.Object значение MakeWeakObjectPtr(const_cast<AActor*>(PreservedEntry.Actor))
4320   Вызывает check(CacheObject.Object != nullptr)
4321   Записывает в CacheObject.bNoLoad значение true
4322   Вызывает GetNetGuidCache()->NetGUIDLookup.Add(CacheObject.Object, PreservedEntry.NetGUID)
4325 Если (GotoCheckpointArchive->TotalSize() == 0 || GotoCheckpointArchive->TotalSize() == INDEX_NONE)
4328   Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Empty()
4331   Объявляет — TArray<AActor*> SpawnedActors;
4332   Вызывает RespawnNecessaryNetStartupActors(SpawnedActors)
4335   Вызывает SetDemoCurrentTime(0.0f)
4336   Записывает в ReplayHelper.bIsLoadingCheckpoint значение false
4338   Если (GotoResult.ExtraTimeMS != -1)
4340     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkipTimeInternal((float)GotoResult.ExtraTimeMS / 1000.0f, true, true);
4342     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4344   Иначе
4348     Вызывает CleanupOutstandingRewindActors()
4351   Возвращает true
4354 Вызывает GotoCheckpointArchive->Seek(0)
4356 Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Empty()
4358 Вызывает PlaybackDeltaCheckpointData.Empty()
4360 Объявляет — TArray<TInterval<int32>> DeltaCheckpointPacketIntervals;
4361 Объявляет — TArray<FName> PathNameTable;
4363 Тело цикла — do
4365   Объявляет — FArchivePos MaxArchivePos = 0;
4367   Если (bDeltaCheckpoint)
4369     Объявляет — uint32 CheckpointSize = 0;
4370     Операция — *GotoCheckpointArchive << CheckpointSize
4372     Записывает в MaxArchivePos значение GotoCheckpointArchive->Tell() + CheckpointSize
4375   Объявляет — TGuardValue<int64> MaxArchivePosGuard(MaxArchiveReadPos, MaxArchivePos);
4377   Если (HasLevelStreamingFixes())
4379     Объявляет — FArchivePos PacketOffset = 0;
4380     Операция — *GotoCheckpointArchive << PacketOffset
4383   Объявляет — int32 LevelIndex = INDEX_NONE;
4384   Операция — *GotoCheckpointArchive << LevelIndex
4387   Если (bDeltaCheckpoint)
4389     Объявляет — TUniquePtr<FDeltaCheckpointData>& CheckpointData = PlaybackDeltaCheckpointData.Emplace_GetRef(new FDeltaCheckpointData());
4391     Вызывает ReplayHelper.ReadDeletedStartupActors(ServerConnection, *GotoCheckpointArchive, CheckpointData->DestroyedNetStartupActors)
4393     Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Append(CheckpointData->DestroyedNetStartupActors)
4395     Операция — *GotoCheckpointArchive << CheckpointData->DestroyedDynamicActors
4396     Операция — *GotoCheckpointArchive << CheckpointData->ChannelsToClose
4398   Иначе
4400     Вызывает ReplayHelper.PlaybackDeletedNetStartupActors.Empty()
4402     Вызывает ReplayHelper.ReadDeletedStartupActors(ServerConnection, *GotoCheckpointArchive, ReplayHelper.PlaybackDeletedNetStartupActors)
4405   Объявляет — int32 NumValues = 0;
4406   Операция — *GotoCheckpointArchive << NumValues
4408   Цикл — for (int32 i = 0; i < NumValues; i++)
4410     Объявляет — FNetworkGUID Guid;
4412     Операция — *GotoCheckpointArchive << Guid
4414     Объявляет — FNetGuidCacheObject CacheObject;
4416     Операция — *GotoCheckpointArchive << CacheObject.OuterGUID
4418     Объявляет — FString PathName;
4420     Если (PlaybackReplayVersion < FReplayCustomVersion::GuidNameTable)
4422       Операция — *GotoCheckpointArchive << PathName
4424     Иначе
4426       Объявляет — uint8 bExported = 0;
4427       Операция — *GotoCheckpointArchive << bExported
4429       Если (bExported == 1)
4431         Операция — *GotoCheckpointArchive << PathName
4433         Вызывает PathNameTable.Add(FName(*PathName))
4435       Иначе
4437         Объявляет — uint32 PathNameIndex = 0;
4438         Вызывает GotoCheckpointArchive->SerializeIntPacked(PathNameIndex)
4440         Если (PathNameTable.IsValidIndex(PathNameIndex))
4442           Записывает в PathName значение PathNameTable[PathNameIndex].ToString()
4444         Иначе
4446           Вызывает GotoCheckpointArchive->SetError()
4447           Вызывает UE_LOGF(LogDemo, Error, "Invalid guid path table index while serializing checkpoint.")
4448           Выходит из ближайшего цикла или switch — break;
4454     Вызывает GEngine->NetworkRemapPath(ServerConnection, PathName, true)
4456     Записывает в CacheObject.PathName значение FName(*PathName)
4458     Если (PlaybackReplayVersion < FReplayCustomVersion::GuidCacheChecksums)
4460       Операция — *GotoCheckpointArchive << CacheObject.NetworkChecksum
4463     Объявляет — uint8 Flags = 0;
4464     Операция — *GotoCheckpointArchive << Flags
4466     Записывает в CacheObject.bNoLoad значение (Flags & (1 << 0)) ? true : false
4467     Записывает в CacheObject.bIgnoreWhenMissing значение (Flags & (1 << 1)) ? true : false
4469     Вызывает GetNetGuidCache()->ObjectLookup.Add(Guid, CacheObject)
4471     Если (GotoCheckpointArchive->IsError())
4473       Вызывает UE_LOGF(LogDemo, Error, "Guid cache serialization error while loading checkpoint.")
4474       Возвращает true
4478   Объявляет — int32 DeltaPacketStartIndex = INDEX_NONE;
4481   Если (bDeltaCheckpoint)
4483     Вызывает CastChecked<UPackageMapClient>(ServerConnection->PackageMap)->SerializeNetFieldExportDelta(*GotoCheckpointArchive)
4485     Записывает в DeltaPacketStartIndex значение PlaybackPackets.Num()
4487   Иначе
4489     Вызывает CastChecked<UPackageMapClient>(ServerConnection->PackageMap)->SerializeNetFieldExportGroupMap(*GotoCheckpointArchive)
4492   Если (bDeltaCheckpoint)
4495     Вызывает ReplayHelper.SeenLevelStatuses.Reset()
4498   Вызывает ReadDemoFrameIntoPlaybackPackets(*GotoCheckpointArchive)
4500   Если (bDeltaCheckpoint)
4502     Объявляет — const int32 DeltaPacketEndIndex = PlaybackPackets.Num() - 1;
4503     Если (DeltaPacketEndIndex >= DeltaPacketStartIndex)
4505       Вызывает DeltaCheckpointPacketIntervals.Emplace(DeltaPacketStartIndex, DeltaPacketEndIndex)
4363 Условие продолжения — (!GotoCheckpointArchive->IsError() && (GotoCheckpointArchive->Tell() < GotoCheckpointArchive->TotalSize()))
4511 Если (World != nullptr)
4513   Объявляет — TGuardValue<bool> RestoringStartupActors(bIsRestoringStartupActors, true);
4515   Цикл — for (FActorIterator ActorIt( World ); ActorIt; ++ActorIt)
4517     Объявляет — AActor* CurrentActor = *ActorIt;
4519     Объявляет — const FString FullName = CurrentActor->GetFullName();
4521     Если (ReplayHelper.PlaybackDeletedNetStartupActors.Contains(FullName))
4523       Если (CurrentActor->bReplayRewindable)
4527         Вызывает UE_LOGF(LogDemo, Warning, "Replay Rewindable Actor found in the DeletedNetStartupActors. Replay may show artifacts (%ls)", *FullName)
4528         Переходит к следующей итерации — continue;
4532       Вызывает QueueNetStartupActorForRollbackViaDeletion(CurrentActor)
4534       Вызывает UE_LOGF(LogDemo, Verbose, "LoadCheckpoint: deleting startup actor %ls", *FullName)
4537       Вызывает World->DestroyActor(CurrentActor, true)
4542   Объявляет — TArray<AActor*> SpawnedActors;
4543   Вызывает RespawnNecessaryNetStartupActors(SpawnedActors)
4546 Вызывает SetDemoCurrentTime((PlaybackPackets.Num() > 0) ? PlaybackPackets.Last().TimeSeconds : 0.0f)
4548 Если (GotoResult.ExtraTimeMS != -1)
4550   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If we need to skip more time for fine scrubbing, set that up now SkipTimeInternal((float)GotoResult.ExtraTimeMS / 1000.0f, true, true);
4553   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4555 Иначе
4559   Вызывает CleanupOutstandingRewindActors()
4563 Если (bDeltaCheckpoint)
4565   Объявляет — UDemoNetConnection* DemoConnection = Cast<UDemoNetConnection>(ServerConnection);
4567   Цикл — for (int32 i = 0; i < DeltaCheckpointPacketIntervals.Num(); ++i)
4569     Если (DemoConnection && PlaybackDeltaCheckpointData.IsValidIndex(i))
4571       Вызывает check(PlaybackDeltaCheckpointData[i].IsValid())
4573       Перебор — for (auto& ChannelPair : PlaybackDeltaCheckpointData[i]->ChannelsToClose)
4575         Если (UActorChannel* ActorChannel = DemoConnection->GetOpenChannelMap().FindRef(ChannelPair.Key))
4577           Вызывает ActorChannel->ConditionalCleanUp(true, ChannelPair.Value)
4582     Вызывает check(DeltaCheckpointPacketIntervals[i].IsValid())
4583     Вызывает check(PlaybackPackets.IsValidIndex(DeltaCheckpointPacketIntervals[i].Min))
4584     Вызывает check(PlaybackPackets.IsValidIndex(DeltaCheckpointPacketIntervals[i].Min + DeltaCheckpointPacketIntervals[i].Size()))
4587     Вызывает ProcessPlaybackPackets(MakeArrayView<FPlaybackPacket>(&PlaybackPackets[DeltaCheckpointPacketIntervals[i].Min], DeltaCheckpointPacketIntervals[i].Size() + 1))
4590   Вызывает PlaybackPackets.Empty()
4591   Вызывает ReplayHelper.PlaybackFrames.Empty()
4593 Иначе
4595   Вызывает ProcessAllPlaybackPackets()
4599 Записывает в ReplayHelper.bIsLoadingCheckpoint значение false
4602 Если (World != nullptr)
4604   Объявляет — const AGameStateBase* const GameState = World->GetGameState();
4605   Если (GameState != nullptr)
4607     Записывает в SavedReplicatedWorldTimeSeconds значение GameState->ReplicatedWorldTimeSecondsDouble
4611 Если (SpectatorController && ViewTargetGUID.IsValid())
4613   Объявляет — AActor* ViewTarget = Cast<AActor>(GetNetGuidCache()->GetObjectFromNetGUID(ViewTargetGUID, false));
4615   Если (ViewTarget)
4617     Вызывает SpectatorController->SetViewTarget(ViewTarget)
4621 Возвращает true
```

<a id="sym-1325180"></a>

## UDemoNetDriver::LoadCheckpoint::FPreservedNetworkGUIDEntry::FPreservedNetworkGUIDEntry

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4136 · function

```
UDemoNetDriver::LoadCheckpoint::FPreservedNetworkGUIDEntry::FPreservedNetworkGUIDEntry(const FNetworkGUID InNetGUID,const AActor * const InActor)
```

AST · строки 4136–4137

```
4137 Инициализирует — : NetGUID(InNetGUID), Actor(InActor)
4137 Пустое тело функции.
```

<a id="sym-1325181"></a>

## UDemoNetDriver::LoadCheckpoint::__anon0f5212d01002

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4157 · function

```
bool UDemoNetDriver::LoadCheckpoint::__anon0f5212d01002(const AActor* InActor)
```

Лямбда AST · строки 4157–4167

```
4156 Захват лямбды — [this]
4158 Перебор — for (const APlayerController* CurSpectator : SpectatorControllers)
4160   Если (IsValid(CurSpectator) && (InActor == CurSpectator || InActor == CurSpectator->GetSpectatorPawn() || InActor->IsOwnedBy(CurSpectator)))
4163     Возвращает true
4166 Возвращает false
```

<a id="sym-1325182"></a>

## UDemoNetDriver::IsSavingCheckpoint

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4624 · function

```
bool UDemoNetDriver::IsSavingCheckpoint() const
```

AST · строки 4624–4636

```
4626 Если (ClientConnections.Num() > 0)
4628   Объявляет — UNetConnection* const NetConnection = ClientConnections[0];
4629   Если (NetConnection)
4631     Возвращает (NetConnection->ResendAllDataState != EResendAllDataState::None)
4635 Возвращает false
```

<a id="sym-1325183"></a>

## UDemoNetDriver::ShouldQueueBunchesForActorGUID

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4638 · function

```
bool UDemoNetDriver::ShouldQueueBunchesForActorGUID(FNetworkGUID InGUID) const
```

AST · строки 4638–4652

```
4640 Если (CVarDemoQueueCheckpointChannels.GetValueOnGameThread() == 0)
4642   Возвращает false
4646 Если (bIsFastForwardingForCheckpoint)
4648   Возвращает !NonQueuedGUIDsForScrubbing.Contains(InGUID)
4651 Возвращает false
```

<a id="sym-1325184"></a>

## UDemoNetDriver::ShouldIgnoreRPCs

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4654 · function

```
bool UDemoNetDriver::ShouldIgnoreRPCs() const
```

AST · строки 4654–4657

```
4656 Возвращает (CVarDemoFastForwardIgnoreRPCs.GetValueOnAnyThread() && (ReplayHelper.bIsLoadingCheckpoint || bIsFastForwarding))
```

<a id="sym-1325185"></a>

## UDemoNetDriver::GetGUIDForActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4659 · function

```
FNetworkGUID UDemoNetDriver::GetGUIDForActor(const AActor * InActor) const
```

AST · строки 4659–4675

```
4661 Объявляет — UNetConnection* Connection = ServerConnection;
4663 Если (ClientConnections.Num() > 0)
4665   Записывает в Connection значение ClientConnections[0]
4668 Если (!Connection)
4670   Возвращает FNetworkGUID()
4673 Объявляет — FNetworkGUID Guid = Connection->PackageMap->GetNetGUIDFromObject(InActor);
4674 Возвращает Guid
```

<a id="sym-1325186"></a>

## UDemoNetDriver::GetActorForGUID

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4677 · function

```
AActor * UDemoNetDriver::GetActorForGUID(FNetworkGUID InGUID) const
```

AST · строки 4677–4694

```
4679 Объявляет — UNetConnection* Connection = ServerConnection;
4681 Если (ClientConnections.Num() > 0)
4683   Записывает в Connection значение ClientConnections[0]
4686 Если (!Connection)
4688   Возвращает nullptr
4691 Объявляет — UObject* FoundObject = Connection->PackageMap->GetObjectFromNetGUID(InGUID, true);
4692 Возвращает Cast<AActor>(FoundObject)
```

<a id="sym-1325187"></a>

## UDemoNetDriver::ShouldReceiveRepNotifiesForObject

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4696 · function

```
bool UDemoNetDriver::ShouldReceiveRepNotifiesForObject(UObject * Object) const
```

AST · строки 4696–4711

```
4702 Если (!ReplayHelper.bIsLoadingCheckpoint && !bIsFastForwardingForCheckpoint)
4704   Возвращает true
4707 Объявляет — const AActor* const Actor = Cast<AActor>(Object);
4708 Объявляет — const bool bIsStartupActor = Actor != nullptr && Actor->IsNetStartupActor();
4710 Возвращает !bIsStartupActor
```

<a id="sym-1325188"></a>

## UDemoNetDriver::AddNonQueuedActorForScrubbing

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4713 · function

```
void UDemoNetDriver::AddNonQueuedActorForScrubbing(AActor const * Actor)
```

AST · строки 4713–4721

```
4715 Объявляет — UActorChannel const* const* const FoundChannel = ServerConnection->FindActorChannel(MakeWeakObjectPtr(const_cast<AActor*>(Actor)));
4716 Если (FoundChannel != nullptr && *FoundChannel != nullptr)
4718   Объявляет — FNetworkGUID const ActorGUID = (*FoundChannel)->ActorNetGUID;
4719   Вызывает NonQueuedGUIDsForScrubbing.Add(ActorGUID)
```

<a id="sym-1325189"></a>

## UDemoNetDriver::AddNonQueuedGUIDForScrubbing

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4723 · function

```
void UDemoNetDriver::AddNonQueuedGUIDForScrubbing(FNetworkGUID InGUID)
```

AST · строки 4723–4729

```
4725 Если (InGUID.IsValid())
4727   Вызывает NonQueuedGUIDsForScrubbing.Add(InGUID)
```

<a id="sym-1325190"></a>

## FDemoSavedRepObjectState::FDemoSavedRepObjectState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4731 · function

```
FDemoSavedRepObjectState::FDemoSavedRepObjectState(const TWeakObjectPtr<const UObject> & InObject,const TSharedRef<const FRepLayout> & InRepLayout,FRepStateStaticBuffer && InPropertyData)
```

AST · строки 4731–4740

```
4734 Инициализирует — : Object(InObject), RepLayout(InRepLayout), PropertyData(MoveTemp(InPropertyData))
4739 Пустое тело функции.
```

<a id="sym-1325191"></a>

## FDemoSavedRepObjectState::~FDemoSavedRepObjectState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4742 · function

```
FDemoSavedRepObjectState::~FDemoSavedRepObjectState()
```

AST · строки 4742–4744

```
4743 Пустое тело функции.
```

<a id="sym-1325192"></a>

## UDemoNetDriver::SavePropertyState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4746 · function

```
FDemoSavedPropertyState UDemoNetDriver::SavePropertyState() const
```

AST · строки 4746–4779

```
4748 Объявляет — FDemoSavedPropertyState State;
4750 Если (IsRecording())
4752   Объявляет — const UNetConnection* const RecordingConnection = ClientConnections[0];
4753   Цикл — for (auto ChannelPair = RecordingConnection->ActorChannelConstIterator(); ChannelPair; ++ChannelPair)
4755     Объявляет — const UActorChannel* const Channel = ChannelPair.Value();
4756     Если (Channel)
4758       Перебор — for (const auto& ReplicatorPair : Channel->ReplicationMap)
4760         Объявляет — TWeakObjectPtr<UObject> WeakObjectPtr = ReplicatorPair.Value->GetWeakObjectPtr();
4761         Если (const UObject* const RepObject = WeakObjectPtr.Get())
4763           Объявляет — const TSharedRef<const FRepLayout> RepLayout = ReplicatorPair.Value->RepLayout.ToSharedRef();
4764           Объявляет — FDemoSavedRepObjectState& SavedObject = State.Emplace_GetRef(WeakObjectPtr, RepLayout, RepLayout->CreateShadowBuffer((const uint8*)RepObject));
4768           Объявляет — FRepShadowDataBuffer ShadowData(SavedObject.PropertyData.GetData());
4769           Объявляет — FConstRepObjectDataBuffer RepObjectData(RepObject);
4771           Вызывает SavedObject.RepLayout->DiffProperties(nullptr, ShadowData, RepObjectData, EDiffPropertiesFlags::Sync | EDiffPropertiesFlags::IncludeConditionalProperties)
4778 Возвращает State
```

<a id="sym-1325193"></a>

## UDemoNetDriver::ComparePropertyState

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4781 · function

```
bool UDemoNetDriver::ComparePropertyState(const FDemoSavedPropertyState & State) const
```

AST · строки 4781–4809

```
4783 Объявляет — bool bWasDifferent = false;
4785 Если (IsRecording())
4787   Перебор — for (const FDemoSavedRepObjectState& ObjectState : State)
4789     Объявляет — const UObject* const RepObject = ObjectState.Object.Get();
4790     Если (RepObject)
4792       Объявляет — FRepObjectDataBuffer RepObjectData(const_cast<UObject* const>(RepObject));
4793       Объявляет — FConstRepShadowDataBuffer ShadowData(ObjectState.PropertyData.GetData());
4795       Если (ObjectState.RepLayout->DiffProperties(nullptr, RepObjectData, ShadowData, EDiffPropertiesFlags::IncludeConditionalProperties))
4797         Записывает в bWasDifferent значение true
4800     Иначе
4802       Вызывает UE_LOGF(LogDemo, Warning, "A replicated object was destroyed or marked pending kill since its state was saved!")
4803       Записывает в bWasDifferent значение true
4808 Возвращает bWasDifferent
```

<a id="sym-1325194"></a>

## UDemoNetDriver::RestoreConnectionPostScrub

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4811 · function

```
void UDemoNetDriver::RestoreConnectionPostScrub(APlayerController * PC,UNetConnection * NetConnection)
```

AST · строки 4811–4824

```
4813 Вызывает check(NetConnection != nullptr)
4814 Вызывает check(PC != nullptr)
4816 Вызывает PC->SetRole(ROLE_AutonomousProxy)
4817 Записывает в PC->NetConnection значение NetConnection
4818 Записывает в NetConnection->LastReceiveTime значение GetElapsedTime()
4819 Записывает в NetConnection->LastReceiveRealtime значение FPlatformTime::Seconds()
4820 Записывает в NetConnection->LastGoodPacketRealtime значение FPlatformTime::Seconds()
4821 Вызывает NetConnection->SetConnectionState(USOCK_Open)
4822 Записывает в NetConnection->PlayerController значение PC
4823 Записывает в NetConnection->OwningActor значение PC
```

<a id="sym-1325195"></a>

## UDemoNetDriver::SetSpectatorController

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4826 · function

```
void UDemoNetDriver::SetSpectatorController(APlayerController * PC)
```

AST · строки 4826–4833

```
4828 Записывает в SpectatorController значение PC
4829 Если (PC != nullptr)
4831   Вызывает SpectatorControllers.AddUnique(PC)
```

<a id="sym-1325196"></a>

## UDemoNetConnection::UDemoNetConnection

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4841 · function

```
UDemoNetConnection::UDemoNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4841–4848

```
4841 Инициализирует — : Super( ObjectInitializer )
4843 Записывает в MaxPacket значение FReplayHelper::MAX_DEMO_READ_WRITE_BUFFER
4844 Вызывает SetInternalAck(true)
4845 Вызывает SetReplay(true)
4846 Вызывает SetAutoFlush(true)
4847 Вызывает SetUnlimitedBunchSizeAllowed(true)
```

<a id="sym-1325197"></a>

## UDemoNetConnection::InitConnection

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4850 · function

```
void UDemoNetConnection::InitConnection(UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed,int32 InMaxPacket)
```

AST · строки 4850–4865

```
4853 Вызывает Super::InitConnection( InDriver, InState, InURL, InConnectionSpeed )
4855 Записывает в MaxPacket значение (InMaxPacket == 0 || InMaxPacket > FReplayHelper::MAX_DEMO_READ_WRITE_BUFFER) ? FReplayHelper::MAX_DEMO_READ_WRITE_BUFFER : InMaxPacket
4856 Вызывает SetInternalAck(true)
4857 Вызывает SetReplay(true)
4858 Вызывает SetAutoFlush(true)
4859 Вызывает SetUnlimitedBunchSizeAllowed(true)
4861 Вызывает InitSendBuffer()
4864 Вызывает check( InDriver->IsA( UDemoNetDriver::StaticClass() ) )
```

<a id="sym-1325198"></a>

## UDemoNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4867 · function

```
FString UDemoNetConnection::LowLevelGetRemoteAddress(bool bAppendPort)
```

Возвращает результат TEXT с аргументами "UDemoNetConnection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4867–4870

```
4869 Возвращает TEXT("UDemoNetConnection")
```

<a id="sym-1325199"></a>

## UDemoNetConnection::LowLevelSend

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4872 · function

```
void UDemoNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 4872–4908

```
4874 Объявляет — uint32 CountBytes = FMath::DivideAndRoundUp(CountBits, 8);
4876 Если (CountBytes == 0)
4878   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetConnection::LowLevelSend: Ignoring empty packet.")
4879   Завершает вызов без значения
4882 Объявляет — UDemoNetDriver* DemoDriver = GetDriver();
4883 Если (!DemoDriver)
4885   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetConnection::LowLevelSend: No driver found.")
4886   Завершает вызов без значения
4889 Если (CountBytes > FReplayHelper::MAX_DEMO_READ_WRITE_BUFFER)
4891   Вызывает UE_LOGF(LogDemo, Fatal, "UDemoNetConnection::LowLevelSend: CountBytes > MAX_DEMO_READ_WRITE_BUFFER.")
4894 Вызывает TrackSendForProfiler(Data, CountBytes)
4896 Объявляет — TArray<FQueuedDemoPacket>& QueuedPackets = (ResendAllDataState != EResendAllDataState::None) ? DemoDriver->ReplayHelper.QueuedCheckpointPackets : DemoDriver->ReplayHelper.QueuedDemoPackets;
4898 Объявляет — int32 NewIndex = QueuedPackets.Emplace((uint8*)Data, CountBits, Traits);
4900 Если (ULevel* Level = GetRepContextLevel())
4902   Записывает в QueuedPackets[NewIndex].SeenLevelIndex значение DemoDriver->ReplayHelper.FindOrAddLevelStatus(*Level).LevelIndex + 1
4904 Иначе
4906   Вызывает UE_LOGF(LogDemo, Warning, "UDemoNetConnection::LowLevelSend: Missing rep context.")
```

<a id="sym-1325200"></a>

## UDemoNetConnection::TrackSendForProfiler

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4910 · function

```
void UDemoNetConnection::TrackSendForProfiler(const void * Data,int32 NumBytes)
```

AST · строки 4910–4916

```
4912 Вызывает NETWORK_PROFILER(GNetworkProfiler.FlushOutgoingBunches(this))
4915 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackSocketSendToCore(TEXT("Unreal"), Data, NumBytes, NumPacketIdBits, NumBunchBits, NumAckBits, NumPaddingBits, this))
```

<a id="sym-1325201"></a>

## UDemoNetConnection::LowLevelDescribe

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4918 · function

```
FString UDemoNetConnection::LowLevelDescribe()
```

Возвращает результат TEXT с аргументами "Demo recording/playback driver connection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4918–4921

```
4920 Возвращает TEXT("Demo recording/playback driver connection")
```

<a id="sym-1325202"></a>

## UDemoNetConnection::IsNetReady

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4923 · function

```
int32 UDemoNetConnection::IsNetReady(bool Saturate)
```

AST · строки 4923–4926

```
4925 Возвращает 1
```

<a id="sym-1325203"></a>

## UDemoNetConnection::FlushNet

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4928 · function

```
void UDemoNetConnection::FlushNet(bool bIgnoreSimulation)
```

AST · строки 4928–4940

```
4932 Если (GetDriver()->ServerConnection != nullptr)
4934   Вызывает InitSendBuffer()
4936 Иначе
4938   Вызывает Super::FlushNet(bIgnoreSimulation)
```

<a id="sym-1325204"></a>

## UDemoNetConnection::HandleClientPlayer

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4942 · function

```
void UDemoNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

AST · строки 4942–4984

```
4944 Объявляет — UDemoNetDriver* DemoDriver = GetDriver();
4948 Если (DemoDriver->SpectatorController == PC)
4950   Вызывает DemoDriver->RestoreConnectionPostScrub(PC, NetConnection)
4951   Вызывает DemoDriver->SetSpectatorController(PC)
4952   Завершает вызов без значения
4955 Объявляет — ULocalPlayer* LocalPlayer = nullptr;
4956 Объявляет — uint8 PlayerIndex = 0;
4958 Цикл — for (FLocalPlayerIterator LocalPlayerIt(GEngine, Driver->GetWorld()); LocalPlayerIt; ++LocalPlayerIt, PlayerIndex++)
4960   Если (PC->NetPlayerIndex == PlayerIndex)
4962     Записывает в LocalPlayer значение *LocalPlayerIt
4963     Выходит из ближайшего цикла или switch — break;
4967 Если (LocalPlayer != nullptr)
4969   Вызывает Super::HandleClientPlayer(PC, NetConnection)
4971 Иначе
4973   Вызывает DemoDriver->RestoreConnectionPostScrub(PC, NetConnection)
4977 Вызывает DemoDriver->SetSpectatorController(PC)
4980 Если (TActorIterator<APlayerStart> PlayerStartIt(Driver->World); PlayerStartIt)
4982   Вызывает PC->SetInitialLocationAndRotation(PlayerStartIt->GetActorLocation(), PlayerStartIt->GetActorRotation())
```

<a id="sym-1325205"></a>

## UDemoNetConnection::GetRemoteAddr

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4986 · function

```
TSharedPtr<const FInternetAddr> UDemoNetConnection::GetRemoteAddr()
```

AST · строки 4986–4989

```
4988 Возвращает FInternetAddrDemo::DemoInternetAddr
```

<a id="sym-1325206"></a>

## UDemoNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4991 · function

```
bool UDemoNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

AST · строки 4991–4997

```
4996 Возвращает (GetDriver()->GetDemoFrameNum() > 2 || Super::ClientHasInitializedLevel(TestLevel))
```

<a id="sym-1325207"></a>

## UDemoNetConnection::CreateReplicatorForNewActorChannel

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 4999 · function

```
TSharedPtr<FObjectReplicator> UDemoNetConnection::CreateReplicatorForNewActorChannel(UObject * Object)
```

AST · строки 4999–5033

```
5001 Объявляет — TSharedPtr<FObjectReplicator> NewReplicator = MakeShareable(new FObjectReplicator());
5006 Объявляет — UDemoNetDriver* NetDriver = GetDriver();
5007 Объявляет — AActor* Actor = Cast<AActor>(Object);
5009 Объявляет — const bool bIsCheckpointStartupActor = NetDriver && NetDriver->IsLoadingCheckpoint() && Actor && Actor->IsNetStartupActor();
5010 Объявляет — const bool bUseDefaultState = !bIsCheckpointStartupActor;
5012 Вызывает NewReplicator->InitWithObject(Object, this, bUseDefaultState)
5015 Если (bIsCheckpointStartupActor && NewReplicator->RepLayout.IsValid() && Object->GetClass())
5017   Объявляет — FRepObjectDataBuffer ObjectData(Object);
5018   Объявляет — FConstRepObjectDataBuffer ShadowData(Object->GetClass()->GetDefaultObject());
5020   Вызывает NewReplicator->RepLayout->DiffProperties(nullptr, ObjectData, ShadowData, EDiffPropertiesFlags::Sync)
5024   Если (Actor && (Actor->GetLocalRole() == ROLE_Authority))
5026     Вызывает Actor->SwapRoles()
5030 Вызывает QueueNetStartupActorForRewind(Actor)
5032 Возвращает NewReplicator
```

<a id="sym-1325208"></a>

## UDemoNetConnection::DestroyIgnoredActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5035 · function

```
void UDemoNetConnection::DestroyIgnoredActor(AActor * Actor)
```

AST · строки 5035–5040

```
5037 Вызывает QueueNetStartupActorForRewind(Actor)
5039 Вызывает Super::DestroyIgnoredActor(Actor)
```

<a id="sym-1325209"></a>

## UDemoNetConnection::QueueNetStartupActorForRewind

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5042 · function

```
void UDemoNetConnection::QueueNetStartupActorForRewind(AActor * Actor)
```

AST · строки 5042–5052

```
5044 Объявляет — UDemoNetDriver* NetDriver = GetDriver();
5047 Объявляет — const bool bIsStartupActor = NetDriver && Actor && Actor->IsNetStartupActor() && !Actor->bReplayRewindable;
5048 Если (bIsStartupActor)
5050   Вызывает NetDriver->QueueNetStartupActorForRollbackViaDeletion(Actor)
```

<a id="sym-1325210"></a>

## UDemoNetConnection::NotifyActorNetGUID

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5054 · function

```
void UDemoNetConnection::NotifyActorNetGUID(UActorChannel * Channel)
```

AST · строки 5054–5062

```
5056 Объявляет — const UDemoNetDriver* const NetDriver = GetDriver();
5058 Если (Channel && NetDriver && NetDriver->HasDeltaCheckpoints())
5060   Вызывает GetOpenChannelMap().Add(Channel->ActorNetGUID, Channel)
```

<a id="sym-1325211"></a>

## UDemoNetConnection::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5064 · function

```
void UDemoNetConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

AST · строки 5064–5072

```
5066 Объявляет — const UDemoNetDriver* const NetDriver = GetDriver();
5068 Если (Channel && NetDriver && NetDriver->HasDeltaCheckpoints())
5070   Вызывает GetOpenChannelMap().Remove(Channel->ActorNetGUID)
```

<a id="sym-1325212"></a>

## UDemoNetDriver::IsLevelInitializedForActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5074 · function

```
bool UDemoNetDriver::IsLevelInitializedForActor(const AActor * InActor,const UNetConnection * InConnection) const
```

AST · строки 5074–5077

```
5076 Возвращает (GetDemoFrameNum() > 2 || Super::IsLevelInitializedForActor(InActor, InConnection))
```

<a id="sym-1325213"></a>

## UDemoNetDriver::IsPlayingClientReplay

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5079 · function

```
bool UDemoNetDriver::IsPlayingClientReplay() const
```

AST · строки 5079–5082

```
5081 Возвращает IsPlaying() && EnumHasAnyFlags(ReplayHelper.PlaybackDemoHeader.HeaderFlags, EReplayHeaderFlags::ClientRecorded)
```

<a id="sym-1325214"></a>

## UDemoNetDriver::NotifyGotoTimeFinished

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5084 · function

```
void UDemoNetDriver::NotifyGotoTimeFinished(bool bWasSuccessful)
```

AST · строки 5084–5096

```
5087 Вызывает OnGotoTimeDelegate_Transient.ExecuteIfBound(bWasSuccessful)
5088 Вызывает OnGotoTimeDelegate_Transient.Unbind()
5092 Если (bWasSuccessful)
5094   Вызывает FNetworkReplayDelegates::OnReplayScrubComplete.Broadcast(World)
```

<a id="sym-1325215"></a>

## UDemoNetDriver::OnSeamlessTravelStartDuringRecording

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5098 · function

```
void UDemoNetDriver::OnSeamlessTravelStartDuringRecording(const FString & LevelName)
```

AST · строки 5098–5104

```
5100 Если (ClientConnections.Num() > 0)
5102   Вызывает ReplayHelper.OnSeamlessTravelStart(World, LevelName, ClientConnections[0])
```

<a id="sym-1325216"></a>

## UDemoNetDriver::InitDestroyedStartupActors

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5106 · function

```
void UDemoNetDriver::InitDestroyedStartupActors()
```

AST · строки 5106–5129

```
5108 Вызывает Super::InitDestroyedStartupActors()
5110 Если (World)
5112   Вызывает check(ReplayHelper.RecordingDeletedNetStartupActors.Num() == 0)
5113   Вызывает check(ReplayHelper.RecordingDeltaCheckpointData.RecordingDeletedNetStartupActors.Num() == 0)
5116   Цикл — for (FConstLevelIterator LevelIt(World->GetLevelIterator()); LevelIt; ++LevelIt)
5118     Если (const ULevel* Level = *LevelIt)
5120       Объявляет — const TArray<FReplicatedStaticActorDestructionInfo>& DestroyedReplicatedStaticActors = Level->GetDestroyedReplicatedStaticActors();
5121       Перебор — for (const FReplicatedStaticActorDestructionInfo& Info : DestroyedReplicatedStaticActors)
5123         Вызывает ReplayHelper.RecordingDeletedNetStartupActors.Add(Info.FullName)
5124         Вызывает ReplayHelper.RecordingDeltaCheckpointData.RecordingDeletedNetStartupActors.Add(Info.FullName)
```

<a id="sym-1325217"></a>

## UDemoNetDriver::OnActorPreDestroy

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5131 · function

```
void UDemoNetDriver::OnActorPreDestroy(AActor * DestroyedActor)
```

AST · строки 5131–5139

```
5133 Вызывает check(DestroyedActor)
5135 Если (IsRecording())
5137   Вызывает ReplayHelper.RemoveActorFromCheckpoint(ClientConnections[0], DestroyedActor)
```

<a id="sym-1325218"></a>

## UDemoNetDriver::NotifyActorDestroyed

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5141 · function

```
void UDemoNetDriver::NotifyActorDestroyed(AActor * Actor,bool IsSeamlessTravel,EChannelCloseReason CloseReason)
```

AST · строки 5141–5198

```
5143 Вызывает check(Actor != nullptr)
5145 Объявляет — const bool bIsRecording = IsRecording();
5146 Объявляет — const bool bNetStartup = Actor->IsNetStartupActor();
5147 Объявляет — const bool bActorRewindable = Actor->bReplayRewindable;
5149 Если (bActorRewindable && !IsSeamlessTravel && !bIsRecording)
5151   Если (bNetStartup || !TrackedRewindActorsByGUID.Contains(GetNetGuidCache()->NetGUIDLookup.FindRef(Actor)))
5156     Вызывает UE_LOGF(LogDemo, Warning, "Replay Rewindable Actor destroyed during playback. Replay may show artifacts (%ls)", *Actor->GetFullName())
5160 Если (bIsRecording)
5164   Если (bNetStartup && IsSeamlessTravel)
5168     Если (UNetConnection* Connection = ClientConnections[0])
5170       Если (Actor->bNetTemporary)
5172         Вызывает Connection->SentTemporaries.Remove(Actor)
5175       Если (UActorChannel* Channel = Connection->FindActorChannelRef(Actor))
5177         Вызывает check(Channel->OpenedLocally)
5178         Записывает в Channel->bClearRecentActorRefs значение false
5179         Вызывает Channel->SetClosingFlag()
5180         Вызывает Channel->ReleaseReferences(false)
5183       Вызывает Connection->NotifyActorDestroyed(Actor, IsSeamlessTravel)
5186     Вызывает GetNetworkObjectList().Remove(Actor)
5187     Вызывает RenamedStartupActors.Remove(Actor->GetFName())
5188     Завершает вызов без значения
5191   Если (!IsSeamlessTravel)
5193     Вызывает ReplayHelper.NotifyActorDestroyed(ClientConnections[0], Actor)
5197 Вызывает Super::NotifyActorDestroyed(Actor, IsSeamlessTravel, CloseReason)
```

<a id="sym-1325219"></a>

## UDemoNetDriver::NotifyActorTornOff

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5200 · function

```
void UDemoNetDriver::NotifyActorTornOff(AActor * Actor)
```

AST · строки 5200–5214

```
5202 Если (IsRecording() && IsValid(Actor))
5204   Вызывает ForcePropertyCompare(Actor)
5207   Вызывает ReplayHelper.ReplicateActor(Actor, ClientConnections[0], true)
5210   Вызывает ReplayHelper.RemoveActorFromCheckpoint(ClientConnections[0], Actor)
5213 Вызывает Super::NotifyActorTornOff(Actor)
```

<a id="sym-1325220"></a>

## UDemoNetDriver::CleanupOutstandingRewindActors

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5216 · function

```
void UDemoNetDriver::CleanupOutstandingRewindActors()
```

AST · строки 5216–5247

```
5218 Если (World)
5220   Перебор — for (const FNetworkGUID& NetGUID : TrackedRewindActorsByGUID)
5222     Если (FNetGuidCacheObject* CacheObject = GetNetGuidCache()->ObjectLookup.Find(NetGUID))
5224       Если (AActor* Actor = Cast<AActor>(CacheObject->Object))
5227         Вызывает World->DestroyActor(Actor, true)
5229         Вызывает ensureMsgf(GetNetGuidCache()->NetGUIDLookup.Remove(CacheObject->Object) > 0, TEXT("CleanupOutstandingRewindActors: No entry found for %s in NetGUIDLookup"), *NetGUID.ToString())
5230         Вызывает GetNetGuidCache()->ObjectLookup.Remove(NetGUID)
5231         Записывает в CacheObject->bNoLoad значение false
5233       Иначе
5235         Вызывает UE_LOGF(LogDemo, Warning, "CleanupOutstandingRewindActors - Invalid object for %ls, skipping.", *NetGUID.ToString())
5236         Переходит к следующей итерации — continue;
5239     Иначе
5241       Вызывает UE_LOGF(LogDemo, Warning, "CleanupOutstandingRewindActors - CacheObject not found for %ls", *NetGUID.ToString())
5246 Вызывает TrackedRewindActorsByGUID.Empty()
```

<a id="sym-1325221"></a>

## UDemoNetDriver::NotifyActorChannelOpen

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5249 · function

```
void UDemoNetDriver::NotifyActorChannelOpen(UActorChannel * Channel,AActor * Actor)
```

AST · строки 5249–5266

```
5251 Объявляет — const bool bValidChannel = ensureMsgf(Channel, TEXT("NotifyActorChannelOpen called with invalid channel"));
5252 Объявляет — const bool bValidActor = ensureMsgf(Actor, TEXT("NotifyActorChannelOpen called with invalid actor"));
5256 Если (bValidChannel && bValidActor && TrackedRewindActorsByGUID.Remove(Channel->ActorNetGUID) > 0)
5258   Вызывает Actor->RewindForReplay()
5262 Если (bValidChannel && bValidActor && IsRecording() && HasDeltaCheckpoints())
5264   Вызывает ReplayHelper.RecordingDeltaCheckpointData.DestroyedDynamicActors.Remove(Channel->ActorNetGUID)
```

<a id="sym-1325222"></a>

## UDemoNetDriver::NotifyActorClientDormancyChanged

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5268 · function

```
void UDemoNetDriver::NotifyActorClientDormancyChanged(AActor * Actor,ENetDormancy OldDormancyState)
```

AST · строки 5268–5278

```
5270 Если (IsRecording() && (Actor->NetDormancy <= DORM_Awake))
5272   Вызывает AddNetworkActor(Actor)
5273   Вызывает FlushActorDormancy(Actor)
5275   Вызывает GetNetworkObjectList().MarkActive(Actor, ClientConnections[0], this)
5276   Вызывает GetNetworkObjectList().ClearRecentlyDormantConnection(Actor, ClientConnections[0], this)
```

<a id="sym-1325223"></a>

## UDemoNetDriver::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5280 · function

```
void UDemoNetDriver::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

AST · строки 5280–5292

```
5283 Если (IsRecording() && HasDeltaCheckpoints() && (ReplayHelper.GetCheckpointSaveState() == FReplayHelper::ECheckpointSaveState::Idle))
5285   Если (Channel && Channel->bOpenedForCheckpoint)
5287     Вызывает ReplayHelper.RecordingDeltaCheckpointData.ChannelsToClose.Add(Channel->ActorNetGUID, CloseReason)
5291 Вызывает Super::NotifyActorChannelCleanedUp(Channel, CloseReason)
```

<a id="sym-1325224"></a>

## UDemoNetDriver::NotifyActorLevelUnloaded

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5294 · function

```
void UDemoNetDriver::NotifyActorLevelUnloaded(AActor * Actor)
```

AST · строки 5294–5309

```
5296 Если (ServerConnection != nullptr)
5300   Если (UActorChannel* ActorChannel = ServerConnection->FindActorChannelRef(Actor))
5302     Вызывает ServerConnection->RemoveActorChannel(Actor)
5303     Вызывает ActorChannel->ReleaseReferences(false)
5304     Вызывает ActorChannel->ConditionalCleanUp(false, EChannelCloseReason::LevelUnloaded)
5308 Вызывает Super::NotifyActorLevelUnloaded(Actor)
```

<a id="sym-1325225"></a>

## UDemoNetDriver::QueueNetStartupActorForRollbackViaDeletion

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5311 · function

```
void UDemoNetDriver::QueueNetStartupActorForRollbackViaDeletion(AActor * Actor)
```

AST · строки 5311–5397

```
5313 Если (!IsPlaying())
5315   Завершает вызов без значения
5318 Если (bSkipStartupActorRollback)
5320   Завершает вызов без значения
5323 Вызывает check(Actor != nullptr)
5325 Если (!Actor->IsNetStartupActor())
5327   Завершает вызов без значения
5330 Если (Actor->bReplayRewindable)
5332   Вызывает UE_LOGF(LogDemo, Warning, "Attempted to queue a Replay Rewindable Actor for Rollback Via Deletion. Replay may have artifacts (%ls)", *GetFullNameSafe(Actor))
5333   Завершает вызов без значения
5336 Объявляет — FString ActorFullName = Actor->GetFullName();
5337 Если (RollbackNetStartupActors.Contains(ActorFullName))
5339   Завершает вызов без значения
5342 Объявляет — FRollbackNetStartupActorInfo& RollbackActor = RollbackNetStartupActors.Add(MoveTemp(ActorFullName));
5344 Записывает в RollbackActor.Name значение Actor->GetFName()
5345 Записывает в RollbackActor.Archetype значение Actor->GetArchetype()
5346 Записывает в RollbackActor.Location значение Actor->GetActorLocation()
5347 Записывает в RollbackActor.Rotation значение Actor->GetActorRotation()
5348 Записывает в RollbackActor.Scale3D значение Actor->GetActorScale3D()
5350 Если (ULevel* ActorLevel = Actor->GetLevel())
5352   Записывает в RollbackActor.LevelName значение ActorLevel->GetOutermost()->GetFName()
5355 Если (GDemoSaveRollbackActorState != 0)
5359   Объявляет — TSharedPtr<FObjectReplicator> NewReplicator = MakeShared<FObjectReplicator>();
5360   Вызывает NewReplicator->InitWithObject(Actor->GetArchetype(), ServerConnection, false)
5362   Если (NewReplicator->RepLayout.IsValid() && NewReplicator->RepState.IsValid())
5364     Объявляет — FReceivingRepState* ReceivingRepState = NewReplicator->RepState->GetReceivingRepState();
5365     Объявляет — FRepShadowDataBuffer ShadowData(ReceivingRepState->StaticBuffer.GetData());
5366     Объявляет — FConstRepObjectDataBuffer ActorData(Actor);
5368     Если (NewReplicator->RepLayout->DiffStableProperties(nullptr, ToRawPtr(MutableView(RollbackActor.ObjReferences)), ShadowData, ActorData))
5370       Записывает в RollbackActor.RepState значение MakeShareable(NewReplicator->RepState.Release())
5376   Перебор — for (UActorComponent* ActorComp : Actor->GetComponents())
5378     Если (ActorComp)
5380       Объявляет — TSharedPtr<FObjectReplicator> SubObjReplicator = MakeShared<FObjectReplicator>();
5381       Вызывает SubObjReplicator->InitWithObject(ActorComp->GetArchetype(), ServerConnection, false)
5383       Если (SubObjReplicator->RepLayout.IsValid() && SubObjReplicator->RepState.IsValid())
5385         Объявляет — FReceivingRepState* ReceivingRepState = SubObjReplicator->RepState->GetReceivingRepState();
5386         Объявляет — FRepShadowDataBuffer ShadowData(ReceivingRepState->StaticBuffer.GetData());
5387         Объявляет — FConstRepObjectDataBuffer ActorCompData(ActorComp);
5389         Если (SubObjReplicator->RepLayout->DiffStableProperties(nullptr, ToRawPtr(MutableView(RollbackActor.ObjReferences)), ShadowData, ActorCompData))
5391           Вызывает RollbackActor.SubObjRepState.Add(ActorComp->GetFullName(), MakeShareable(SubObjReplicator->RepState.Release()))
```

<a id="sym-1325226"></a>

## UDemoNetDriver::ForceNetUpdate

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5399 · function

```
void UDemoNetDriver::ForceNetUpdate(AActor * Actor)
```

AST с фрагментами · строки 5399–5416

```
5401 Объявляет — UReplicationDriver* RepDriver = GetReplicationDriver();
5402 Если (RepDriver)
5404   Вызывает RepDriver->ForceNetUpdate(Actor)
5406 Иначе
5408   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5414   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1325227"></a>

## UDemoNetDriver::InternalCreateChannelByName

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5418 · function

```
UChannel * UDemoNetDriver::InternalCreateChannelByName(const FName & ChName)
```

AST · строки 5418–5430

```
5424 Объявляет — UChannel* NewChannel = Super::InternalCreateChannelByName(ChName);
5425 Если (NewChannel)
5427   Вызывает NewChannel->ClearInternalFlags(EInternalObjectFlags::Async)
5429 Возвращает NewChannel
```

<a id="sym-1325228"></a>

## UDemoNetDriver::NotifyDemoPlaybackFailure

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5433 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDemoNetDriver::NotifyDemoPlaybackFailure(EDemoPlayFailure::Type FailureType)
```

AST · строки 5433–5452

```
5435 Вызывает UE_LOGF(LogDemo, Warning, "NotifyDemoPlaybackFailure: %ls", EDemoPlayFailure::ToString(FailureType))
5437 Объявляет — const bool bIsPlaying = IsPlaying();
5440 Вызывает FNetworkReplayDelegates::OnReplayStartFailure.Broadcast(World, FailureType)
5441 Вызывает FNetworkReplayDelegates::OnReplayPlaybackFailure.Broadcast(World, EReplayResult::Unknown)
5443 Вызывает StopDemo()
5445 Если (bIsPlaying && World)
5447   Если (UGameInstance* GameInstance = World->GetGameInstance())
5449     Вызывает GameInstance->HandleDemoPlaybackFailure(EReplayResult::Unknown)
```

<a id="sym-1325229"></a>

## UDemoNetDriver::NotifyDemoPlaybackError

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5455 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDemoNetDriver::NotifyDemoPlaybackError(const UE::Net::TNetResult<EReplayResult> & Result)
```

AST с фрагментами · строки 5455–5474

```
5457 Объявляет — const bool bIsPlaying = IsPlaying();
5460 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FNetworkReplayDelegates::OnReplayStartFailure.Broadcast(World, EDemoPlayFailure::Generic);
5462 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FNetworkReplayDelegates::OnReplayPlaybackFailure.Broadcast(World, Result);
5465 Вызывает StopDemo()
5467 Если (bIsPlaying && World)
5469   Если (UGameInstance* GameInstance = World->GetGameInstance())
5471     Вызывает GameInstance->HandleDemoPlaybackFailure(Result)
```

<a id="sym-1325230"></a>

## UDemoNetDriver::NotifyDemoRecordFailure

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5476 · function

```
void UDemoNetDriver::NotifyDemoRecordFailure(const UE::Net::TNetResult<EReplayResult> & Result)
```

AST · строки 5476–5486

```
5478 Объявляет — const bool bIsRecording = IsRecording();
5480 Вызывает StopDemo()
5482 Если (bIsRecording && !PendingRecordFailure.IsSet())
5484   Вызывает PendingRecordFailure.Emplace(Result)
```

<a id="sym-1325231"></a>

## UDemoNetDriver::GetDemoPath

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5488 · function

```
FString UDemoNetDriver::GetDemoPath() const
```

AST · строки 5488–5500

```
5490 Если (ReplayHelper.ReplayStreamer.IsValid())
5492   Объявляет — FString DemoPath;
5493   Если (ReplayHelper.ReplayStreamer->GetDemoPath(DemoPath) == EStreamingOperationResult::Success)
5495     Возвращает DemoPath
5499 Возвращает FString()
```

<a id="sym-1325232"></a>

## UDemoNetDriver::ShouldReplicateFunction

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5502 · function

```
bool UDemoNetDriver::ShouldReplicateFunction(AActor * Actor,UFunction * Function) const
```

AST · строки 5502–5524

```
5505 Объявляет — bool bShouldRecordMulticast = (Function && Function->FunctionFlags & FUNC_NetMulticast) && IsRecording();
5506 Если (bShouldRecordMulticast)
5508   Объявляет — const FString FuncPathName = GetPathNameSafe(Function);
5509   Объявляет — const int32 Idx = MulticastRecordOptions.IndexOfByPredicate([FuncPathName](const FMulticastRecordOptions& Options) { return (Options.FuncPathName == FuncPathName); });
5510   Если (Idx != INDEX_NONE)
5512     Если (World && World->IsRecordingClientReplay())
5514       Записывает в bShouldRecordMulticast значение bShouldRecordMulticast && !MulticastRecordOptions[Idx].bClientSkip
5516     Иначе
5518       Записывает в bShouldRecordMulticast значение bShouldRecordMulticast && !MulticastRecordOptions[Idx].bServerSkip
5523 Возвращает bShouldRecordMulticast || Super::ShouldReplicateFunction(Actor, Function)
```

<a id="sym-1325233"></a>

## UDemoNetDriver::ShouldReplicateFunction::__anon0f5212d01102

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5509 · function

```
UDemoNetDriver::ShouldReplicateFunction::__anon0f5212d01102(const FMulticastRecordOptions& Options)
```

Лямбда AST · строки 5509–5509

```
5509 Захват лямбды — [FuncPathName]
5509 Возвращает (Options.FuncPathName == FuncPathName)
```

<a id="sym-1325234"></a>

## UDemoNetDriver::ShouldReplicateActor

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5526 · function

```
bool UDemoNetDriver::ShouldReplicateActor(AActor * Actor) const
```

AST · строки 5526–5530

```
5529 Возвращает (Actor && (Actor->GetIsReplicated() || Actor->GetTearOff())) && (Super::ShouldReplicateActor(Actor) || (Actor->GetNetDriverName() == NAME_GameNetDriver))
```

<a id="sym-1325235"></a>

## UDemoNetDriver::AdjustConsiderTime

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5547 · function

```
void UDemoNetDriver::AdjustConsiderTime(const float ReplicatedPercent)
```

AST с фрагментами · строки 5547–5582

```
5549 Если (MaxDesiredRecordTimeMS > 0.f)
5551   Объявляет — auto ConditionallySwap = [](float& Less, float& More) { if (More < Less) { Swap(Less, More); } };
5559   Объявляет — float DecreaseThreshold = CVarDemoDecreaseRepPrioritizeThreshold.GetValueOnAnyThread();
5560   Объявляет — float IncreaseThreshold = CVarDemoIncreaseRepPrioritizeThreshold.GetValueOnAnyThread();
5561   Вызывает ConditionallySwap(DecreaseThreshold, IncreaseThreshold)
5563   Объявляет — float MinRepTime = CVarDemoMinimumRepPrioritizeTime.GetValueOnAnyThread();
5564   Объявляет — float MaxRepTime = CVarDemoMaximumRepPrioritizeTime.GetValueOnAnyThread();
5565   Вызывает ConditionallySwap(MinRepTime, MaxRepTime)
5566   Записывает в MinRepTime значение FMath::Clamp<float>(MinRepTime, 0.1, 1.0)
5567   Записывает в MaxRepTime значение FMath::Clamp<float>(MaxRepTime, 0.1, 1.0)
5569   Если (ReplicatedPercent > IncreaseThreshold)
5571     Обновляет RecordBuildConsiderAndPrioritizeTimeSlice операцией += с 0.1f
5572     Вызывает UE_LOGF(LogDemo, Verbose, "AdjustConsiderTime: RecordBuildConsiderAndPrioritizeTimeSlice is now %0.1f", RecordBuildConsiderAndPrioritizeTimeSlice)
5574   Иначе
5574     Если (ReplicatedPercent < DecreaseThreshold)
5576       Обновляет RecordBuildConsiderAndPrioritizeTimeSlice операцией *= с (1.f - ReplicatedPercent) * 0.5f
5577       Вызывает UE_LOGF(LogDemo, Verbose, "AdjustConsiderTime: RecordBuildConsiderAndPrioritizeTimeSlice is now %0.1f", RecordBuildConsiderAndPrioritizeTimeSlice)
5580   Записывает в RecordBuildConsiderAndPrioritizeTimeSlice значение FMath::Clamp<float>(RecordBuildConsiderAndPrioritizeTimeSlice, MinRepTime, MaxRepTime)
```

<a id="sym-1325236"></a>

## UDemoNetDriver::AdjustConsiderTime::__anon0f5212d01202

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5552 · function

```
UDemoNetDriver::AdjustConsiderTime::__anon0f5212d01202(float& Less, float& More)
```

Лямбда AST · строки 5552–5557

```
5551 Захват лямбды — []
5553 Если (More < Less)
5555   Вызывает Swap(Less, More)
```

<a id="sym-1325237"></a>

## UDemoPendingNetGame::UDemoPendingNetGame

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5588 · function

```
UDemoPendingNetGame::UDemoPendingNetGame(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5588–5590

```
5588 Инициализирует — : Super(ObjectInitializer)
5589 Пустое тело функции.
```

<a id="sym-1325238"></a>

## UDemoPendingNetGame::Tick

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5592 · function

```
void UDemoPendingNetGame::Tick(float DeltaTime)
```

AST · строки 5592–5595

```
5593 Пустое тело функции.
```

<a id="sym-1325239"></a>

## UDemoPendingNetGame::SendJoin

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5597 · function

```
void UDemoPendingNetGame::SendJoin()
```

AST · строки 5597–5600

```
5598 Пустое тело функции.
```

<a id="sym-1325240"></a>

## UDemoPendingNetGame::LoadMapCompleted

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5602 · function

```
bool UDemoPendingNetGame::LoadMapCompleted(UEngine * Engine,FWorldContext & Context,bool bInLoadedMapSuccessfully,const FString & LoadMapError)
```

AST · строки 5602–5636

```
5604 Записывает в bLoadedMapSuccessfully значение bInLoadedMapSuccessfully
5605 Объявляет — UDemoNetDriver* TheDriver = GetDemoNetDriver();
5608 Вызывает check(TheDriver)
5610 Если (!bLoadedMapSuccessfully)
5612   Вызывает TheDriver->StopDemo()
5617   Если (Context.World() == nullptr)
5619     Вызывает GEngine->DestroyNamedNetDriver(Context.PendingNetGame, TheDriver->NetDriverName)
5622   Записывает в Context.PendingNetGame значение nullptr
5624   Вызывает GEngine->BrowseToDefaultMap(Context)
5626   Вызывает UE_LOGF(LogDemo, Error, "UDemoPendingNetGame::HandlePostLoadMap: LoadMap failed: %ls", *LoadMapError)
5628   Если (Context.OwningGameInstance)
5630     Вызывает Context.OwningGameInstance->HandleDemoPlaybackFailure(EReplayResult::LoadMap)
5633   Возвращает true
5635 Возвращает true
```

<a id="sym-1325241"></a>

## UDemoNetDriver::Serialize

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5638 · function

```
void UDemoNetDriver::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 5638–5678

```
5640 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UDemoNetDriver::Serialize")
5642 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Super", Super::Serialize(Ar))
5644 Если (Ar.IsCountingMemory())
5652   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PlaybackPackets", PlaybackPackets.CountBytes(Ar)
5654   Перебор — for (const FPlaybackPacket& Packet : PlaybackPackets)
5656     Вызывает Packet.CountBytes(Ar)
5658   Фрагмент с неоднозначным синтаксисом — )
5658   Операция — ;
5660   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("NonQueuedGUIDsForScrubbing", NonQueuedGUIDsForScrubbing.CountBytes(Ar))
5661   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedReplayTasks", QueuedReplayTasks.CountBytes(Ar))
5662   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("DemoSessionID", DemoSessionID.CountBytes(Ar))
5663   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PrioritizedActors", PrioritizedActors.CountBytes(Ar))
5665   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("LevelInternals", LevelIntervals.CountBytes(Ar))
5666   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("TrackedRewindActorsByGUID", TrackedRewindActorsByGUID.CountBytes(Ar))
5668   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedPacketsBeforeTravel", QueuedPacketsBeforeTravel.CountBytes(Ar)
5670   Перебор — for (const FQueuedDemoPacket& QueuedPacket : QueuedPacketsBeforeTravel)
5672     Вызывает QueuedPacket.CountBytes(Ar)
5674   Фрагмент с неоднозначным синтаксисом — )
5674   Операция — ;
5676   Вызывает ReplayHelper.Serialize(Ar)
```

<a id="sym-1325242"></a>

## UDemoNetConnection::Serialize

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5680 · function

```
void UDemoNetConnection::Serialize(FArchive & Ar)
```

AST · строки 5680–5685

```
5682 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UDemoNetConnection::Serialize")
5684 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Super", Super::Serialize(Ar))
```

<a id="sym-1325243"></a>

## UDemoNetDriver::SetAnalyticsProvider

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5687 · function

```
void UDemoNetDriver::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

AST · строки 5687–5692

```
5689 Вызывает Super::SetAnalyticsProvider(InProvider)
5691 Вызывает ReplayHelper.SetAnalyticsProvider(InProvider)
```

<a id="sym-1325244"></a>

## UDemoNetDriver::SetWorld

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5694 · function

```
void UDemoNetDriver::SetWorld(UWorld * InWorld)
```

AST · строки 5694–5709

```
5696 Если (World)
5698   Вызывает World->RemoveOnActorDestroyedHandler(DelegateHandleActorPreDestroy)
5701 Вызывает Super::SetWorld(InWorld)
5703 Записывает в ReplayHelper.World значение InWorld
5705 Если (InWorld)
5707   Записывает в DelegateHandleActorPreDestroy значение InWorld->AddOnActorDestroyedHandler(FOnActorDestroyed::FDelegate::CreateUObject(this, &UDemoNetDriver::OnActorPreDestroy))
```

<a id="sym-1325245"></a>

## UDemoNetDriver::ShouldForwardFunction

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5711 · function

```
bool UDemoNetDriver::ShouldForwardFunction(AActor * Actor,UFunction * Function,void * Parms) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5711–5715

```
5714 Возвращает false
```

<a id="sym-1325246"></a>

## UDemoNetDriver::RequestCheckpoint

Source/Runtime/Engine/Private/DemoNetDriver.cpp, строка 5717 · function

```
void UDemoNetDriver::RequestCheckpoint()
```

AST · строки 5717–5723

```
5719 Если (IsRecording())
5721   Вызывает ReplayHelper.RequestCheckpoint()
```

<a id="sym-1325247"></a>

## UE::DerivedData::FCacheKeyProxy::FCacheKeyProxy

Source/Runtime/Engine/Private/DerivedDataCacheKeyProxy.cpp, строка 15 · function

```
UE::DerivedData::FCacheKeyProxy::FCacheKeyProxy(const FCacheKey & InKey)
```

AST · строки 15–18

```
17 Операция — new(AsCacheKey()) FCacheKey(InKey)
```

<a id="sym-1325248"></a>

## UE::DerivedData::FCacheKeyProxy::~FCacheKeyProxy

Source/Runtime/Engine/Private/DerivedDataCacheKeyProxy.cpp, строка 20 · function

```
UE::DerivedData::FCacheKeyProxy::~FCacheKeyProxy()
```

AST · строки 20–23

```
22 Вызывает AsCacheKey()->~FCacheKey()
```

<a id="sym-1325249"></a>

## UDestructibleInterface::UDestructibleInterface

Source/Runtime/Engine/Private/DestructibleInterface.cpp, строка 7 · function

```
UDestructibleInterface::UDestructibleInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1325250"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDeviceProfile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1325251"></a>

## UDeviceProfileFragment::UDeviceProfileFragment

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 17 · function

```
UDeviceProfileFragment::UDeviceProfileFragment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1325252"></a>

## UDeviceProfile::UDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 23 · function

```
UDeviceProfile::UDeviceProfile(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–34

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в BaseProfileName значение TEXT("")
27 Записывает в DeviceType значение TEXT("")
28 Записывает в bIsVisibleForAssets значение false
30 Записывает в bVisible значение true
32 Объявляет — FString DeviceProfileFileName = FPaths::EngineConfigDir() + TEXT("Deviceprofiles.ini");
```

<a id="sym-1325253"></a>

## UDeviceProfile::GetFragmentByTag

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 36 · function

```
const FSelectedFragmentProperties * UDeviceProfile::GetFragmentByTag(FName & FragmentTag) const
```

AST · строки 36–46

```
38 Перебор — for (const FSelectedFragmentProperties& SelectedFragment : SelectedFragments)
40   Если (SelectedFragment.Tag == FragmentTag)
42     Возвращает &SelectedFragment
45 Возвращает nullptr
```

<a id="sym-1325254"></a>

## UDeviceProfile::GatherParentCVarInformationRecursively

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 48 · function

```
void UDeviceProfile::GatherParentCVarInformationRecursively(OUT TMap<FString,FString> & CVarInformation) const
```

AST · строки 48–70

```
51 Если (!BaseProfileName.IsEmpty())
53   Объявляет — UDeviceProfile* ParentProfile = GetParentProfile(false);
54   Вызывает check(ParentProfile != nullptr)
56   Перебор — for (auto& CurrentCVar : ParentProfile->CVars)
58     Объявляет — FString CVarKey, CVarValue;
59     Если (CurrentCVar.Split(TEXT("="), &CVarKey, &CVarValue))
61       Если (CVarInformation.Find(CVarKey) == nullptr)
63         Вызывает CVarInformation.Add(CVarKey, *CurrentCVar)
68   Вызывает ParentProfile->GatherParentCVarInformationRecursively(CVarInformation)
```

<a id="sym-1325255"></a>

## UDeviceProfile::SetPreviewTextureGroupRedirect

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 74 · function

```
void UDeviceProfile::SetPreviewTextureGroupRedirect(const UTextureLODSettings * InPreviewTextureGroupRedirect)
```

Выполняет присваивание PreviewTextureGroupRedirect из InPreviewTextureGroupRedirect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в PreviewTextureGroupRedirect значение InPreviewTextureGroupRedirect
```

<a id="sym-1325256"></a>

## UDeviceProfile::GetTextureLODSettings

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 80 · function

```
UTextureLODSettings * UDeviceProfile::GetTextureLODSettings() const
```

AST · строки 80–92

```
82 Объявляет — const UTextureLODSettings * Ret = this;
84 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
85   Если ( PreviewTextureGroupRedirect )
87     Записывает в Ret значение PreviewTextureGroupRedirect
91 Возвращает const_cast<UTextureLODSettings *>(Ret)
```

<a id="sym-1325257"></a>

## UDeviceProfile::GetParentProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 94 · function

```
UDeviceProfile * UDeviceProfile::GetParentProfile(bool bIncludeDefaultObject) const
```

AST · строки 94–117

```
96 Объявляет — UDeviceProfile* ParentProfile = nullptr;
98 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
100   Если (Parent != nullptr)
102     Возвращает Parent
104   Если (!BaseProfileName.IsEmpty())
106     Записывает в ParentProfile значение FindObject<UDeviceProfile>(GetTransientPackage(), *BaseProfileName)
110   Если (!ParentProfile && bIncludeDefaultObject && GetName() != TEXT("GlobalDefaults"))
112     Записывает в ParentProfile значение FindObject<UDeviceProfile>(GetTransientPackage(), TEXT("GlobalDefaults"))
116 Возвращает ParentProfile
```

<a id="sym-1325258"></a>

## UDeviceProfile::BeginDestroy

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 119 · function

```
void UDeviceProfile::BeginDestroy()
```

AST · строки 119–124

```
121 Вызывает UE_LOGF(LogDeviceProfile, Verbose, "Device profile begin destroy: [%p] %ls", this, *GetName())
123 Вызывает Super::BeginDestroy()
```

<a id="sym-1325259"></a>

## UDeviceProfile::ValidateProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 126 · function

```
void UDeviceProfile::ValidateProfile()
```

Передаёт управление ValidateTextureLODGroups без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает ValidateTextureLODGroups()
```

<a id="sym-1325260"></a>

## UDeviceProfile::ValidateTextureLODGroups

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 131 · function

```
void UDeviceProfile::ValidateTextureLODGroups()
```

AST с фрагментами · строки 131–170

```
134 Вызывает TextureLODGroups.Sort([] (const FTextureLODGroup& Lhs, const FTextureLODGroup& Rhs) { return (int32)Lhs.Group < (int32)Rhs.Group; } )
142 Объявляет — UDeviceProfile* ParentProfile = GetParentProfile(true);
144 Цикл — for (int32 GroupId = 0; GroupId < (int32)TEXTUREGROUP_MAX; ++GroupId)
146   Если (TextureLODGroups.Num() < (GroupId + 1) || TextureLODGroups[GroupId].Group > GroupId)
148     Если (ParentProfile && (ParentProfile->TextureLODGroups.Num() > GroupId))
150       Вызывает TextureLODGroups.Insert(ParentProfile->TextureLODGroups[GroupId], GroupId)
152     Иначе
154       Вызывает TextureLODGroups.Insert(FTextureLODGroup(), GroupId)
157     Записывает в TextureLODGroups[GroupId].Group значение (TextureGroup)GroupId
161 Операция — #define SETUPLODGROUP(GroupId) SetupLODGroup(GroupId);
162 Вызывает FOREACH_ENUM_TEXTUREGROUP(SETUPLODGROUP)
163 Операция — #undef SETUPLODGROUP
166 Если (ParentProfile && (TextureGroupOptionalQualityLevel == -1))
168   Записывает в TextureGroupOptionalQualityLevel значение ParentProfile->TextureGroupOptionalQualityLevel
```

<a id="sym-1325261"></a>

## UDeviceProfile::ValidateTextureLODGroups::__anon6e89101c0102

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 136 · function

```
UDeviceProfile::ValidateTextureLODGroups::__anon6e89101c0102(const FTextureLODGroup& Lhs, const FTextureLODGroup& Rhs)
```

Лямбда AST · строки 136–138

```
134 Захват лямбды — []
137 Возвращает (int32)Lhs.Group < (int32)Rhs.Group
```

<a id="sym-1325262"></a>

## UDeviceProfile::HandleCVarsChanged

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 174 · function

```
void UDeviceProfile::HandleCVarsChanged()
```

AST · строки 174–179

```
176 Вызывает OnCVarsUpdated().ExecuteIfBound()
177 Объявляет — FScopeLock Lock(&CVarsLock);
178 Вызывает ConsolidatedCVars.Reset()
```

<a id="sym-1325263"></a>

## UDeviceProfile::PostEditChangeProperty

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 181 · function

```
void UDeviceProfile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 181–252

```
183 Вызывает Super::PostEditChangeProperty( PropertyChangedEvent )
185 Если ( PropertyChangedEvent.Property->GetFName() == TEXT("BaseProfileName") )
187   Объявляет — FString NewParentName = *PropertyChangedEvent.Property->ContainerPtrToValuePtr<FString>( this );
189   Если ( UObject* ParentRef = FindObject<UDeviceProfile>( GetTransientPackage(), *NewParentName ) )
192     Объявляет — TMap<UDeviceProfile*,int32> DependentProfiles;
194     Объявляет — int32 NumGenerations = 1;
195     Вызывает DependentProfiles.Add(this,0)
197     Цикл — for( TObjectIterator<UDeviceProfile> DeviceProfileIt; DeviceProfileIt; ++DeviceProfileIt )
199       Объявляет — UDeviceProfile* ParentProfile = *DeviceProfileIt;
201       Если ( IsValid(ParentProfile) )
203         Объявляет — int32 ProfileGeneration = 1;
204         Тело цикла — do
206           Если ( this->GetName() == ParentProfile->BaseProfileName )
208             Записывает в NumGenerations значение NumGenerations > ProfileGeneration ? NumGenerations : ProfileGeneration
209             Вызывает DependentProfiles.Add(*DeviceProfileIt,ProfileGeneration)
210             Выходит из ближайшего цикла или switch — break;
213           Записывает в ParentProfile значение ParentProfile->GetParentProfile(false)
214           Операция — ++ProfileGeneration
204         Условие продолжения — ( ParentProfile )
220     Объявляет — UDeviceProfile* ClassCDO = CastChecked<UDeviceProfile>(GetClass()->GetDefaultObject());
222     Цикл — for( int32 CurrentGeneration = 0; CurrentGeneration < NumGenerations; CurrentGeneration++ )
224       Цикл — for( TMap<UDeviceProfile*,int32>::TIterator DeviceProfileIt(DependentProfiles); DeviceProfileIt; ++DeviceProfileIt )
226         Если ( CurrentGeneration == DeviceProfileIt.Value() )
228           Объявляет — UDeviceProfile* CurrentGenerationProfile = DeviceProfileIt.Key();
229           Объявляет — UDeviceProfile* ParentProfile = CurrentGenerationProfile->GetParentProfile(true);
231           Цикл — for (TFieldIterator<FProperty> CurrentObjPropertyIter( GetClass() ); CurrentObjPropertyIter; ++CurrentObjPropertyIter)
233             Объявляет — bool bIsSameParent = CurrentObjPropertyIter->Identical_InContainer( ClassCDO, CurrentGenerationProfile );
234             Если ( bIsSameParent )
236               Объявляет — void* CurrentGenerationProfilePropertyAddress = CurrentObjPropertyIter->ContainerPtrToValuePtr<void>( CurrentGenerationProfile );
237               Объявляет — void* ParentPropertyAddr = CurrentObjPropertyIter->ContainerPtrToValuePtr<void>( ParentRef );
239               Вызывает CurrentObjPropertyIter->CopyCompleteValue( CurrentGenerationProfilePropertyAddress, ParentPropertyAddr )
246   Вызывает HandleCVarsChanged()
248 Иначе
248   Если (PropertyChangedEvent.Property->GetFName() == TEXT("CVars"))
250     Вызывает HandleCVarsChanged()
```

<a id="sym-1325264"></a>

## UDeviceProfile::ModifyCVarValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 254 · function

```
bool UDeviceProfile::ModifyCVarValue(const FString & ChangeCVarName,const FString & NewCVarValue,bool bAddIfNonExistant)
```

AST · строки 254–282

```
256 Объявляет — auto Index = CVars.IndexOfByPredicate( [&ChangeCVarName](const FString& CVar) { FString CVarName; CVar.Split(TEXT("="), &CVarName, NULL); return CVarName == ChangeCVarName; } );
263 Если (Index != INDEX_NONE)
265   Объявляет — FString CVarName;
266   Вызывает CVars[Index].Split(TEXT("="), &CVarName, NULL)
267   Вызывает check(CVarName == ChangeCVarName)
268   Записывает в CVars[Index] значение FString::Printf(TEXT("%s=%s"), *CVarName, *NewCVarValue)
270   Вызывает HandleCVarsChanged()
271   Возвращает true
273 Иначе
273   Если (bAddIfNonExistant)
275     Вызывает CVars.Add(FString::Printf(TEXT("%s=%s"), *ChangeCVarName, *NewCVarValue))
277     Вызывает HandleCVarsChanged()
278     Возвращает true
281 Возвращает false
```

<a id="sym-1325265"></a>

## UDeviceProfile::ModifyCVarValue::__anon6e89101c0202

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 257 · function

```
UDeviceProfile::ModifyCVarValue::__anon6e89101c0202(const FString& CVar)
```

Лямбда AST · строки 257–261

```
257 Захват лямбды — [&ChangeCVarName]
258 Объявляет — FString CVarName;
259 Вызывает CVar.Split(TEXT("="), &CVarName, NULL)
260 Возвращает CVarName == ChangeCVarName
```

<a id="sym-1325266"></a>

## UDeviceProfile::GetCVarValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 284 · function

```
FString UDeviceProfile::GetCVarValue(const FString & CVarName) const
```

AST · строки 284–303

```
286 Объявляет — auto Index = CVars.IndexOfByPredicate( [&CVarName](const FString& CVar) { FString Name; CVar.Split(TEXT("="), &Name, NULL); return Name == CVarName; });
293 Если (Index != INDEX_NONE)
295   Объявляет — FString Value;
296   Вызывает CVars[Index].Split(TEXT("="), NULL, &Value)
297   Возвращает Value
299 Иначе
301   Возвращает FString()
```

<a id="sym-1325267"></a>

## UDeviceProfile::GetCVarValue::__anon6e89101c0302

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 287 · function

```
UDeviceProfile::GetCVarValue::__anon6e89101c0302(const FString& CVar)
```

Лямбда AST · строки 287–291

```
287 Захват лямбды — [&CVarName]
288 Объявляет — FString Name;
289 Вызывает CVar.Split(TEXT("="), &Name, NULL)
290 Возвращает Name == CVarName
```

<a id="sym-1325268"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 305 · function

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,FString & OutString,bool bCheckDefaults) const
```

AST с фрагментами · строки 305–328

```
307 Объявляет — FScopeLock Lock(&CVarsLock);
308 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString* FoundValue = GetConsolidatedCVars().Find(CVarName);
310 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
317 Если (bCheckDefaults)
319   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarName))
321     Записывает в OutString значение CVar->GetString()
322     Возвращает true
326 Вызывает OutString.Empty()
327 Возвращает false
```

<a id="sym-1325269"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 330 · function

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,int32 & OutValue,bool bCheckDefaults) const
```

AST · строки 330–350

```
332 Объявляет — FString StringValue;
333 Если (GetConsolidatedCVarValue(CVarName, StringValue))
335   Записывает в OutValue значение FCString::Atoi(*StringValue)
336   Возвращает true
339 Если (bCheckDefaults)
341   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarName))
343     Записывает в OutValue значение CVar->GetInt()
344     Возвращает true
348 Записывает в OutValue значение 0
349 Возвращает false
```

<a id="sym-1325270"></a>

## UDeviceProfile::GetConsolidatedCVarValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 352 · function

```
bool UDeviceProfile::GetConsolidatedCVarValue(const TCHAR * CVarName,float & OutValue,bool bCheckDefaults) const
```

AST · строки 352–372

```
354 Объявляет — FString StringValue;
355 Если (GetConsolidatedCVarValue(CVarName, StringValue))
357   Записывает в OutValue значение FCString::Atof(*StringValue)
358   Возвращает true
361 Если (bCheckDefaults)
363   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarName))
365     Записывает в OutValue значение CVar->GetFloat()
366     Возвращает true
370 Записывает в OutValue значение 0.0f
371 Возвращает false
```

<a id="sym-1325271"></a>

## UDeviceProfile::GetConsolidatedCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 374 · function

```
const TMap<FString,FString> & UDeviceProfile::GetConsolidatedCVars() const
```

Границы Ctags · строки 374–409

```
377 Объявляет — auto BuildCVarMap = [](const UDeviceProfile* InProfile, TMap<FString, FString>& InOutMap) { for (const auto& CurrentCVar : InProfile->CVars) { FString CVarKey, CVarValue; if (CurrentCVar.Split(TEXT("="), &CVarKey, &CVarValue)) { //Prevent parents from overwriting the values in child profiles. if (InOutMap.Find(CVarKey) == nullptr) { InOutMap.Add(CVarKey, CVarValue); } } } };
394 Объявляет — FScopeLock Lock(&CVarsLock);
395 Если (ConsolidatedCVars.Num() == 0)
397   Вызывает BuildCVarMap(this, ConsolidatedCVars)
400   Объявляет — const UDeviceProfile* ParentProfile = GetParentProfile(false);
401   Цикл с условием — while (ParentProfile)
403     Вызывает BuildCVarMap(ParentProfile, ConsolidatedCVars)
404     Записывает в ParentProfile значение ParentProfile->GetParentProfile(false)
408 Возвращает ConsolidatedCVars
```

<a id="sym-1325272"></a>

## UDeviceProfile::GetConsolidatedCVars::__anon6e89101c0402

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 378 · function

```
UDeviceProfile::GetConsolidatedCVars::__anon6e89101c0402(const UDeviceProfile* InProfile, TMap<FString, FString>& InOutMap)
```

Лямбда AST · строки 378–391

```
377 Захват лямбды — []
379 Перебор — for (const auto& CurrentCVar : InProfile->CVars)
381   Объявляет — FString CVarKey, CVarValue;
382   Если (CurrentCVar.Split(TEXT("="), &CVarKey, &CVarValue))
385     Если (InOutMap.Find(CVarKey) == nullptr)
387       Вызывает InOutMap.Add(CVarKey, CVarValue)
```

<a id="sym-1325273"></a>

## UDeviceProfile::ForEachConsolidatedCVar

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 411 · function

```
void UDeviceProfile::ForEachConsolidatedCVar(const TFunctionRef<bool (const FString &,const FString &)> & FuncRef) const
```

AST с фрагментами · строки 411–424

```
413 Объявляет — FScopeLock Lock(&CVarsLock);
414 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TMap<FString, FString>& ConsolidatedCvars = GetConsolidatedCVars();
416 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1325274"></a>

## UDeviceProfile::ExpandDeviceProfileCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 431 · function

```
void UDeviceProfile::ExpandDeviceProfileCVars()
```

AST · строки 431–451

```
434 Операция — static_assert(Scalability::DefaultQualityLevel == 3, "If this trips, update this and IConsoleManager::VisitPlatformCVarsForEmulation with the new value!");
436 Вызывает IConsoleManager::VisitPlatformCVarsForEmulation(*DeviceType, GetName(), [this](const FString& CVarName, const FString& CVarValue, EConsoleVariableFlags SetByAndPreview) { // don't add scalabiliy groups to the expanded, but do add them to the preview set (this is to maintain same // functionality for GetAllExpandedCVars(), but allow to see what Preview will set the SGs to in the SetByPreview mode) if (!CVarName.StartsWith(TEXT("sg."))) { AllExpandedCVars.Add(CVarName, CVarValue); } if (SetByAndPreview & EConsoleVariableFlags::ECVF_Preview) { AllPreviewCVars.Add(CVarName, CVarValue); } })
```

<a id="sym-1325275"></a>

## UDeviceProfile::ExpandDeviceProfileCVars::__anon6e89101c0502

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 438 · function

```
UDeviceProfile::ExpandDeviceProfileCVars::__anon6e89101c0502(const FString& CVarName, const FString& CVarValue, EConsoleVariableFlags SetByAndPreview)
```

Лямбда AST · строки 438–450

```
437 Захват лямбды — [this]
441 Если (!CVarName.StartsWith(TEXT("sg.")))
443   Вызывает AllExpandedCVars.Add(CVarName, CVarValue)
446 Если (SetByAndPreview & EConsoleVariableFlags::ECVF_Preview)
448   Вызывает AllPreviewCVars.Add(CVarName, CVarValue)
```

<a id="sym-1325276"></a>

## UDeviceProfile::GetAllExpandedCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 453 · function

```
const TMap<FString,FString> & UDeviceProfile::GetAllExpandedCVars()
```

Границы Ctags · строки 453–462

```
456 Если (AllExpandedCVars.Num() == 0)
458   Вызывает ExpandDeviceProfileCVars()
461 Возвращает AllExpandedCVars
```

<a id="sym-1325277"></a>

## UDeviceProfile::GetAllPreviewCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 464 · function

```
const TMap<FString,FString> & UDeviceProfile::GetAllPreviewCVars()
```

Границы Ctags · строки 464–473

```
467 Если (AllPreviewCVars.Num() == 0)
469   Вызывает ExpandDeviceProfileCVars()
472 Возвращает AllPreviewCVars
```

<a id="sym-1325278"></a>

## UDeviceProfile::ClearAllExpandedCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 475 · function

```
void UDeviceProfile::ClearAllExpandedCVars()
```

AST · строки 475–479

```
477 Вызывает AllExpandedCVars.Empty()
478 Вызывает AllPreviewCVars.Empty()
```

<a id="sym-1325279"></a>

## UDeviceProfile::SetPreviewMemorySizeBucket

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 481 · function

```
void UDeviceProfile::SetPreviewMemorySizeBucket(EPlatformMemorySizeBucket PreviewMemorySizeBucketIn)
```

AST · строки 481–489

```
483 Если (PreviewMemorySizeBucket != PreviewMemorySizeBucketIn)
485   Записывает в PreviewMemorySizeBucket значение PreviewMemorySizeBucketIn
487   Вызывает ClearAllExpandedCVars()
```

<a id="sym-1325280"></a>

## UDeviceProfile::GetPreviewMemorySizeBucket

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfile.cpp, строка 491 · function

```
EPlatformMemorySizeBucket UDeviceProfile::GetPreviewMemorySizeBucket() const
```

AST · строки 491–494

```
493 Возвращает PreviewMemorySizeBucket
```

<a id="sym-1325281"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDeviceProfileManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1325282"></a>

## OnCVarDeviceProfileLogActiveDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 38 · function

```
void OnCVarDeviceProfileLogActiveDeviceProfile(IConsoleVariable *)
```

AST · строки 38–50

```
40 Объявляет — UDeviceProfileManager& DPManager = UDeviceProfileManager::Get();
41 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "ActiveDeviceProfileName= %ls", *DPManager.GetActiveDeviceProfileName())
43 Объявляет — TArray<TTuple<FName, FString>> DPChain = DPManager.GetDPChain(DPManager.GetActiveDeviceProfileName(), GConfig);
45 Перебор — for (const auto& DP : DPChain)
47   Объявляет — const FName& DPName = DP.Get<0>();
48   Вызывает UE_LOGF(LogDeviceProfileManager, Log, "   %ls", *DPName.ToString())
```

<a id="sym-1325283"></a>

## __anond8ac1e170102

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 77 · function

```
__anond8ac1e170102
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Вызывает UDeviceProfileManager::Get()
```

<a id="sym-1325284"></a>

## CVarSetMode

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 79 · function

```
int32 CVarSetMode()
```

AST · строки 79–89

```
81 Объявляет — static int32 Mode = -1;
82 Если (Mode == -1)
84   Записывает в Mode значение 0
86   Вызывает FParse::Value(FCommandLine::Get(), TEXT("DPApplyMode="), Mode)
88 Возвращает Mode
```

<a id="sym-1325285"></a>

## UDeviceProfileManager::Get

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 91 · function

```
UDeviceProfileManager & UDeviceProfileManager::Get(bool bFromPostCDOContruct)
```

Границы Ctags · строки 91–141

```
93 Если (DeviceProfileManagerSingleton == nullptr)
95   Вызывает UE_SCOPED_ENGINE_ACTIVITY("Loading Device Profiles")
96   Объявляет — static bool bEntered = false;
97   Если (bEntered && bFromPostCDOContruct)
99     Возвращает *(UDeviceProfileManager*)0x3
101   Записывает в bEntered значение true
102   Записывает в DeviceProfileManagerSingleton значение NewObject<UDeviceProfileManager>()
104   Вызывает DeviceProfileManagerSingleton->AddToRoot()
105   Вызывает DeviceProfileManagerSingleton->LoadProfiles()
108   Объявляет — UDeviceProfile* ActiveProfile = DeviceProfileManagerSingleton->FindProfile(GetPlatformDeviceProfileName());
109   Вызывает DeviceProfileManagerSingleton->SetActiveDeviceProfile(ActiveProfile)
112   Вызывает CVarDeviceProfileOverride.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* Variable) { UDeviceProfileManager::Get().HandleDeviceProfileOverrideChange(); }))
117   Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("dp.Override.Restore"), TEXT("Restores any cvars set by dp.Override to their previous value"), FConsoleCommandDelegate::CreateLambda([]() { UDeviceProfileManager::Get().RestoreDefaultDeviceProfile(); }), ECVF_Default )
127   Вызывает InitializeSharedSamplerStates()
129   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
130     Вызывает FCoreDelegates::GatherDeviceProfileCVars.BindLambda([](const FString& DeviceProfileName) { return UDeviceProfileManager::Get().GatherDeviceProfileCVars(DeviceProfileName, EDeviceProfileMode::DPM_CacheValues); })
134   Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::DeviceProfileManagerReady)
137   Объявляет — void UpdateCVarsAfterDynamicConfig(const FConfigModificationTracker* ChangeTracker);
138   Вызывает UE::DynamicConfig::UpdateCVarsAndDeviceProfiles.AddStatic(UpdateCVarsAfterDynamicConfig)
140 Возвращает *DeviceProfileManagerSingleton
```

<a id="sym-1325286"></a>

## UDeviceProfileManager::Get::__anond8ac1e170202

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 113 · function

```
UDeviceProfileManager::Get::__anond8ac1e170202(IConsoleVariable* Variable)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Вызывает UDeviceProfileManager::Get().HandleDeviceProfileOverrideChange()
```

<a id="sym-1325287"></a>

## UDeviceProfileManager::Get::__anond8ac1e170302

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 121 · function

```
UDeviceProfileManager::Get::__anond8ac1e170302()
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Вызывает UDeviceProfileManager::Get().RestoreDefaultDeviceProfile()
```

<a id="sym-1325288"></a>

## UDeviceProfileManager::Get::__anond8ac1e170402

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 130 · function

```
UDeviceProfileManager::Get::__anond8ac1e170402(const FString& DeviceProfileName)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает UDeviceProfileManager::Get().GatherDeviceProfileCVars(DeviceProfileName, EDeviceProfileMode::DPM_CacheValues)
```

<a id="sym-1325289"></a>

## UDeviceProfileManager::GetDPChain

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 143 · function

```
TArray<TTuple<FName,FString>> UDeviceProfileManager::GetDPChain(const FString & DeviceProfileName,FConfigCacheIni * ConfigSystem)
```

AST · строки 143–207

```
145 Объявляет — static FString DPSectionSuffix = *FString::Printf(TEXT(" %s"), *UDeviceProfile::StaticClass()->GetName());
146 Объявляет — static FString FragmentSectionSuffix = *FString::Printf(TEXT(" %s"), *UDeviceProfileFragment::StaticClass()->GetName());
151 Объявляет — FString BaseDeviceProfileName = DeviceProfileName;
152 Объявляет — bool bReachedEndOfTree = BaseDeviceProfileName.IsEmpty();
153 Объявляет — TArray<FString> ParentChain;
154 Цикл с условием — while (bReachedEndOfTree == false)
156   Объявляет — FString CurrentSectionName = BaseDeviceProfileName + DPSectionSuffix;
158   Вызывает ParentChain.Add(BaseDeviceProfileName)
161   Объявляет — const FConfigSection* CurrentSection = ConfigSystem->GetSection(*CurrentSectionName, false, GDeviceProfilesIni);
162   Если (CurrentSection != nullptr)
165     Объявляет — FString NextBaseDeviceProfileName;
166     Вызывает ConfigSystem->GetString(*CurrentSectionName, TEXT("BaseProfileName"), NextBaseDeviceProfileName, GDeviceProfilesIni)
167     Записывает в BaseDeviceProfileName значение NextBaseDeviceProfileName
171   Записывает в bReachedEndOfTree значение CurrentSection == nullptr || BaseDeviceProfileName.IsEmpty()
174 Объявляет — TArray<TTuple<FName, FString>> DPChain;
177 Цикл — for (int Index = ParentChain.Num() - 1; Index >= 0; Index--)
179   Объявляет — const FString& DPName = ParentChain[Index];
180   Объявляет — FString CurrentSectionName = DPName + DPSectionSuffix;
183   Объявляет — TArray<FString> PreFragmentIncludes, PostFragmentIncludes;
184   Вызывает ConfigSystem->GetArray(*CurrentSectionName, TEXT("FragmentIncludes"), PreFragmentIncludes, GDeviceProfilesIni)
185   Вызывает ConfigSystem->GetArray(*CurrentSectionName, TEXT("OverrideFragmentIncludes"), PostFragmentIncludes, GDeviceProfilesIni)
187   Перебор — for (const FString& PreFragmentName : PreFragmentIncludes)
189     Вызывает DPChain.Emplace(*PreFragmentName, PreFragmentName + FragmentSectionSuffix)
191   Вызывает DPChain.Emplace(*DPName, CurrentSectionName)
192   Перебор — for (const FString& PostFragmentName : PostFragmentIncludes)
194     Вызывает DPChain.Emplace(*PostFragmentName, PostFragmentName + FragmentSectionSuffix)
199 Объявляет — TArray<FSelectedFragmentProperties> DynamicFragments = FindMatchingFragments(DeviceProfileName, ConfigSystem);
200 Цикл — for (int Index = DynamicFragments.Num() - 1; Index >= 0; Index--)
203   Вызывает DPChain.Emplace(*DynamicFragments[Index].Fragment, DynamicFragments[Index].Fragment + FragmentSectionSuffix)
206 Возвращает DPChain
```

<a id="sym-1325290"></a>

## UpdateCVarsAfterDynamicConfig

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 209 · function

```
void UpdateCVarsAfterDynamicConfig(const FConfigModificationTracker * ChangeTracker)
```

AST · строки 209–312

```
212 Перебор — for (const auto& SectionPair : ChangeTracker->CVars)
214   Объявляет — const FConfigModificationTracker::FCVarTracker& CVars = SectionPair.Value;
215   Объявляет — EConsoleVariableFlags Priority = (EConsoleVariableFlags)CVars.CVarPriority;
218   Перебор — for (const auto& TagPair : CVars.CVarEntriesPerBranchPerTag)
220     Перебор — for (const auto& BranchPair : TagPair.Value)
222       Объявляет — const FConfigSection& Section = BranchPair.Value;
224       Перебор — for (const auto& CVarPair : Section)
226         Объявляет — FString KeyString = CVarPair.Key.ToString();
228         Если (KeyString.StartsWith(TEXT("sg.")))
230           Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(*FString::Printf(TEXT("%s@%s"), *KeyString.Mid(3), *CVarPair.Value.GetValue()), *GScalabilityIni, Priority, false, TagPair.Key)
232         Иначе
234           Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(TEXT("DynamicLayer"), *CVarPair.Key.ToString(), *CVarPair.Value.GetValue(), Priority, false, false, TagPair.Key)
241 Объявляет — const TSet<FString>* DeviceProfileSections = ChangeTracker->ModifiedSectionsPerBranch.Find(*GDeviceProfilesIni);
242 Если (DeviceProfileSections != nullptr)
244   Если (CVarSetMode() > 0)
246     Объявляет — UDeviceProfileManager& DPManager = UDeviceProfileManager::Get();
247     Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
250     Объявляет — TArray<TTuple<FName, FString>> DPChain = UDeviceProfileManager::Get().GetDPChain(DPManager.GetActiveDeviceProfileName(), GConfig);
252     Перебор — for (const auto& DP : DPChain)
255       Объявляет — const FName& DPName = DP.Get<0>();
256       Объявляет — const FString& DPSectionName = DP.Get<1>();
257       Если (DeviceProfileSections->Contains(DPSectionName))
260         Если (CVarSetMode() == 1)
262           Вызывает ConsoleManager.UnsetAllConsoleVariablesWithTag(DP.Get<0>())
265         Объявляет — const bool bIsFragment = DPSectionName.EndsWith(UDeviceProfileFragment::StaticClass()->GetName());
266         Объявляет — const UDeviceProfileManager::EDeviceProfileMode DeviceProfileMode = bIsFragment ? UDeviceProfileManager::EDeviceProfileMode::DPM_SetCVarsForSingleFragment : UDeviceProfileManager::EDeviceProfileMode::DPM_SetCVarsForSingleDP;
270         Объявляет — TMap<FName, FString> DeviceProfileCVars = DPManager.GatherDeviceProfileCVars(DPName.ToString(), DeviceProfileMode);
271         Вызывает ConsoleManager.BatchUpdateTag(DPName, DeviceProfileCVars)
275   Иначе
277     Объявляет — TSet<FString> DeviceProfilesToQuery;
278     Объявляет — int32 DeviceProfilePatternLength = UDeviceProfile::StaticClass()->GetName().Len() + 1;
279     Перебор — for (const FString& Section : *DeviceProfileSections)
281       Вызывает DeviceProfilesToQuery.Add(Section.LeftChop(DeviceProfilePatternLength))
284     Если (UDeviceProfileManager::Get().DoActiveProfilesReference(DeviceProfilesToQuery))
286       Вызывает UDeviceProfileManager::Get().ReapplyDeviceProfile()
292 Объявляет — const TSet<FString>* ScalabilitySections = ChangeTracker->ModifiedSectionsPerBranch.Find(*GScalabilityIni);
293 Если (ScalabilitySections != nullptr)
295   Перебор — for (const FString& SectionName : *ScalabilitySections)
297     Объявляет — FString Group, Level;
298     Если (SectionName.Split(TEXT("@"), &Group, &Level))
300       Объявляет — FString SGName = FString::Printf(TEXT("sg.%s"), *Group);
301       Объявляет — IConsoleVariable* SGVar = IConsoleManager::Get().FindConsoleVariable(*SGName);
302       Если (SGVar != nullptr)
304         Если (SGVar->GetString() == Level)
306           Вызывает SGVar->SetWithCurrentPriority(*Level)
```

<a id="sym-1325291"></a>

## GetFragmentCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 315 · function

```
bool GetFragmentCVars(const FString & FragmentName,const FString & CVarArrayName,TArray<FString> & FragmentCVarsINOUT,FConfigCacheIni * ConfigSystem)
```

AST · строки 315–331

```
317 Объявляет — FString FragmentSectionName = FString::Printf(TEXT("%s %s"), *FragmentName, *UDeviceProfileFragment::StaticClass()->GetName());
318 Если (ConfigSystem->DoesSectionExist(*FragmentSectionName, GDeviceProfilesIni))
320   Объявляет — TArray<FString> FragmentCVars;
321   Вызывает ConfigSystem->GetArray(*FragmentSectionName, *CVarArrayName, FragmentCVars, GDeviceProfilesIni)
322   Вызывает UE_CLOGF(FragmentCVars.Num() > 0, LogInit, Log, "Including %ls from fragment: %ls", *CVarArrayName, *FragmentName)
323   Обновляет FragmentCVarsINOUT операцией += с FragmentCVars
325 Иначе
327   Вызывает UE_LOGF(LogInit, Error, "Could not find device profile fragment %ls.", *FragmentName)
328   Возвращает false
330 Возвращает true
```

<a id="sym-1325292"></a>

## GetCVarsFromDPFragmentIncludes

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 334 · function

```
void GetCVarsFromDPFragmentIncludes(const FString & CurrentSectionName,const FString & CVarArrayName,TArray<FString> & FragmentCVarsINOUT,FConfigCacheIni * ConfigSystem,bool bForAppending)
```

AST · строки 334–344

```
336 Объявляет — const FString FragmentIncludes = bForAppending ? TEXT("OverrideFragmentIncludes") : TEXT("FragmentIncludes");
337 Объявляет — TArray<FString> FragmentIncludeArray;
338 Вызывает ConfigSystem->GetArray(*CurrentSectionName, *FragmentIncludes, FragmentIncludeArray, GDeviceProfilesIni)
340 Перебор — for(const FString& FragmentInclude : FragmentIncludeArray)
342   Вызывает GetFragmentCVars(FragmentInclude, CVarArrayName, FragmentCVarsINOUT, ConfigSystem)
```

<a id="sym-1325293"></a>

## ExpandScalabilityCVar

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 347 · function

```
void ExpandScalabilityCVar(FConfigCacheIni * ConfigSystem,const FString & CVarKey,const FString CVarValue,TMap<FString,FString> & ExpandedCVars,bool bOverwriteExistingValue)
```

AST · строки 347–365

```
351 Объявляет — FString SectionName = FString::Printf(TEXT("%s@%s"), *CVarKey.Mid(3), *CVarValue);
353 Объявляет — const FConfigSection* ScalabilitySection = ConfigSystem->GetSection(*SectionName, false, GScalabilityIni);
354 Если (ScalabilitySection != nullptr)
356   Перебор — for (const auto& Pair : *ScalabilitySection)
358     Объявляет — FString ScalabilityKey = Pair.Key.ToString();
359     Если (bOverwriteExistingValue || !ExpandedCVars.Contains(ScalabilityKey))
361       Вызывает ExpandedCVars.Add(ScalabilityKey, Pair.Value.GetValue())
```

<a id="sym-1325294"></a>

## UDeviceProfileManager::GatherDeviceProfileCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 367 · function

```
TMap<FName,FString> UDeviceProfileManager::GatherDeviceProfileCVars(const FString & DeviceProfileName,EDeviceProfileMode GatherMode)
```

AST · строки 367–568

```
369 Объявляет — FConfigCacheIni* ConfigSystem = GConfig;
371 Объявляет — TMap<FName, FString> DeviceProfileCVars;
372 Объявляет — TArray<FSelectedFragmentProperties> FragmentsSelected;
373 Объявляет — TSet<FString> FragmentCVarKeys;
374 Объявляет — TArray<FString> SelectedFragmentCVars;
375 Объявляет — bool bSingleSectionMode = GatherMode == EDeviceProfileMode::DPM_SetCVarsForSingleDP || GatherMode == EDeviceProfileMode::DPM_SetCVarsForSingleFragment;
378 Объявляет — EPlatformMemorySizeBucket MemBucket = FPlatformMemory::GetMemorySizeBucket();
380 Если (GatherMode == EDeviceProfileMode::DPM_CacheValues || GatherMode == EDeviceProfileMode::DPM_CacheValuesIgnoreMatchingRules )
382   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
384     Объявляет — UDeviceProfile* Profile = UDeviceProfileManager::Get().FindProfile(DeviceProfileName, true);
385     Если (Profile == nullptr)
387       Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Unable to find DeviceProfile '%ls' for gathering cvars for caching. Aborting....", *DeviceProfileName)
388       Вызывает check(Profile)
389       Возвращает DeviceProfileCVars
393     Записывает в ConfigSystem значение FConfigCacheIni::ForPlatform(*Profile->DeviceType)
395     Записывает в MemBucket значение Profile->GetPreviewMemorySizeBucket()
396     Если (GatherMode == EDeviceProfileMode::DPM_CacheValues)
398       Записывает в FragmentsSelected значение FindMatchingFragments(DeviceProfileName, ConfigSystem)
400     Ветка препроцессора — #else
401       Вызывает checkNoEntry()
405 Иначе
405   Если (!bSingleSectionMode)
408     Если (PlatformFragmentsSelected.Num() == 0)
410       Записывает в PlatformFragmentsSelected значение FindMatchingFragments(DeviceProfileName, GConfig)
411       Если (PlatformFragmentsSelected.Num())
414         Объявляет — FString MatchedFragmentString = FragmentPropertyArrayToFragmentString(PlatformFragmentsSelected, false, false, true);
415         Вызывает FGenericCrashContext::SetEngineData(TEXT("DeviceProfile.MatchedFragmentsSorted"), MatchedFragmentString)
418     Записывает в FragmentsSelected значение PlatformFragmentsSelected
424 Объявляет — TArray<FString> AvailableProfiles;
425 Вызывает ConfigSystem->GetSectionNames(GDeviceProfilesIni, AvailableProfiles)
426 Вызывает AvailableProfiles.Remove(TEXT("DeviceProfiles"))
429 Если (!bSingleSectionMode)
432   Цикл — for (int i = FragmentsSelected.Num() - 1; i >= 0; i--)
434     Объявляет — const FSelectedFragmentProperties& SelectedFragment = FragmentsSelected[i];
435     Если (SelectedFragment.bEnabled)
437       Объявляет — TArray<FString> FragmentCVars;
438       Вызывает GetFragmentCVars(*SelectedFragment.Fragment, TEXT("CVars"), FragmentCVars, ConfigSystem)
439       Цикл — for (int j = FragmentCVars.Num() - 1; j >= 0; j--)
441         Объявляет — const FString& FragCVar = FragmentCVars[j];
443         Объявляет — FString CVarKey, CVarValue;
444         Если (FragCVar.Split(TEXT("="), &CVarKey, &CVarValue))
446           Если (!FragmentCVarKeys.Find(CVarKey))
448             Вызывает FragmentCVarKeys.Add(CVarKey)
449             Вызывает SelectedFragmentCVars.Add(FragCVar)
457 Объявляет — const TCHAR* SectionSuffix = GatherMode == EDeviceProfileMode::DPM_SetCVarsForSingleFragment ? TEXT(" DeviceProfileFragment") : TEXT(" DeviceProfile");
460 Объявляет — FString BaseDeviceProfileName = DeviceProfileName;
461 Объявляет — bool bReachedEndOfTree = BaseDeviceProfileName.IsEmpty();
462 Цикл с условием — while (bReachedEndOfTree == false)
464   Объявляет — FString CurrentSectionName = BaseDeviceProfileName + SectionSuffix;
467   Объявляет — const FConfigSection* CurrentSection = ConfigSystem->GetSection(*CurrentSectionName, false, GDeviceProfilesIni);
468   Если (CurrentSection != nullptr)
471     Объявляет — const TCHAR* BucketNames[] = { TEXT("_Largest"), TEXT("_Larger"), TEXT("_Default"), TEXT("_Smaller"), TEXT("_Smallest"), TEXT("_Tiniest"), };
480     Цикл — for (int Pass = 0; Pass < 2; Pass++)
483       Объявляет — FString ArrayName = "CVars";
484       Если (Pass == 0)
486         Обновляет ArrayName операцией += с BucketNames[(int32)MemBucket]
489       Объявляет — TArray< FString > CurrentProfilesCVars, FragmentCVars, OverrideFragmentCVars;
490       Если (!bSingleSectionMode)
492         Вызывает GetCVarsFromDPFragmentIncludes(*CurrentSectionName, *ArrayName, FragmentCVars, ConfigSystem, false)
493         Вызывает GetCVarsFromDPFragmentIncludes(*CurrentSectionName, *ArrayName, OverrideFragmentCVars, ConfigSystem, true)
495       Вызывает CurrentSection->MultiFind(*ArrayName, CurrentProfilesCVars, true)
497       Если (FragmentCVars.Num())
500         Вызывает Swap(CurrentProfilesCVars, FragmentCVars)
501         Обновляет CurrentProfilesCVars операцией += с FragmentCVars
504       Обновляет CurrentProfilesCVars операцией += с OverrideFragmentCVars
507       Обновляет CurrentProfilesCVars операцией += с SelectedFragmentCVars
508       Вызывает SelectedFragmentCVars.Empty()
512       Объявляет — TMap< FString, FString > ValidCVars;
513       Цикл — for (TArray< FString >::TConstIterator CVarIt(CurrentProfilesCVars); CVarIt; ++CVarIt)
515         Объявляет — FString CVarKey, CVarValue;
516         Если ((*CVarIt).Split(TEXT("="), &CVarKey, &CVarValue))
518           Вызывает UE_LOGF(LogDeviceProfileManager, VeryVerbose, "ValidCVars: %ls=%ls", *CVarKey, *CVarValue)
519           Вызывает ValidCVars.Add(CVarKey, CVarValue)
524       Вызывает CurrentProfilesCVars.Empty()
526       Цикл — for (TMap< FString, FString >::TConstIterator ProcessedCVarIt(ValidCVars); ProcessedCVarIt; ++ProcessedCVarIt)
528         Вызывает UE_LOGF(LogDeviceProfileManager, VeryVerbose, "CurrentProfilesCVars: %ls=%ls", *ProcessedCVarIt.Key(), *ProcessedCVarIt.Value())
529         Вызывает CurrentProfilesCVars.Add(FString::Printf(TEXT("%s=%s"), *ProcessedCVarIt.Key(), *ProcessedCVarIt.Value()))
535       Цикл — for (TArray< FString >::TConstIterator CVarIt(CurrentProfilesCVars); CVarIt; ++CVarIt)
537         Объявляет — FString CVarKey, CVarValue;
538         Если ((*CVarIt).Split(TEXT("="), &CVarKey, &CVarValue))
540           Объявляет — FName CVarKeyName(*CVarKey);
541           Если (!DeviceProfileCVars.Find(CVarKeyName))
543             Вызывает UE_LOGF(LogDeviceProfileManager, VeryVerbose, "DeviceProfileCVars: %ls=%ls", *CVarKey, *CVarValue)
544             Вызывает DeviceProfileCVars.Add(CVarKeyName, CVarValue)
551     Объявляет — FString NextBaseDeviceProfileName;
552     Если (!bSingleSectionMode && ConfigSystem->GetString(*CurrentSectionName, TEXT("BaseProfileName"), NextBaseDeviceProfileName, GDeviceProfilesIni))
554       Записывает в BaseDeviceProfileName значение NextBaseDeviceProfileName
555       Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Going up to parent DeviceProfile [%ls]", *BaseDeviceProfileName)
557     Иначе
559       Вызывает BaseDeviceProfileName.Empty()
564   Записывает в bReachedEndOfTree значение bSingleSectionMode || CurrentSection == nullptr || BaseDeviceProfileName.IsEmpty()
567 Возвращает DeviceProfileCVars
```

<a id="sym-1325295"></a>

## UDeviceProfileManager::GetAllReferencedDeviceProfileCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 570 · function

```
TMap<FName,TSet<FString>> UDeviceProfileManager::GetAllReferencedDeviceProfileCVars(UDeviceProfile * DeviceProfile)
```

AST · строки 570–619

```
572 Объявляет — FConfigCacheIni* ConfigSystem = GConfig;
574 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
576   Записывает в ConfigSystem значение FConfigCacheIni::ForPlatform(*DeviceProfile->DeviceType)
579 Объявляет — TMap<FName, FString> DeviceProfileCVars = GatherDeviceProfileCVars(DeviceProfile->GetName(), EDeviceProfileMode::DPM_CacheValuesIgnoreMatchingRules);
583 Объявляет — TArray<FString> AllReferencedMatchedFragments = FindAllReferencedFragmentsFromMatchedRules(DeviceProfile->GetName(), ConfigSystem);
585 Объявляет — TMap<FName, TSet<FString>> AllCVarsAndValues;
587 Перебор — for (const auto& Pair : DeviceProfileCVars)
589   Вызывает AllCVarsAndValues.FindOrAdd(Pair.Key).Add(Pair.Value)
592 Перебор — for (const FString& Fragment : AllReferencedMatchedFragments)
594   Объявляет — TArray<FString> FragmentCVars;
595   Вызывает GetFragmentCVars(Fragment, TEXT("CVars"), FragmentCVars, ConfigSystem)
596   Перебор — for (const FString& FragCVar : FragmentCVars)
598     Объявляет — FString CVarKey, CVarValue;
599     Если (FragCVar.Split(TEXT("="), &CVarKey, &CVarValue))
601       Если (CVarKey.StartsWith(TEXT("sg.")))
603         Объявляет — TMap<FString, FString> ScalabilityCVars;
604         Вызывает ExpandScalabilityCVar(ConfigSystem, CVarKey, CVarValue, ScalabilityCVars, true)
605         Перебор — for (const auto& ScalabilityPair : ScalabilityCVars)
607           Вызывает AllCVarsAndValues.FindOrAdd(*ScalabilityPair.Key).Add(ScalabilityPair.Value)
610       Иначе
612         Вызывает AllCVarsAndValues.FindOrAdd(FName(CVarKey)).Add(CVarValue)
618 Возвращает AllCVarsAndValues
```

<a id="sym-1325296"></a>

## UDeviceProfileManager::SetDeviceProfileCVars

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 621 · function

```
void UDeviceProfileManager::SetDeviceProfileCVars(const FString & DeviceProfileName)
```

AST · строки 621–776

```
623 Если (CVarSetMode() > 0)
625   Объявляет — FConfigCacheIni* ConfigSystem = GConfig;
626   Объявляет — TArray<TTuple<FName, FString>> DPChain = UDeviceProfileManager::Get().GetDPChain(DeviceProfileName, ConfigSystem);
629   Перебор — for (const TTuple<FName, FString>& DP : DPChain)
631     Объявляет — FName DPName = DP.Get<0>();
632     Объявляет — const FString& SectionName = DP.Get<1>();
633     Объявляет — EDeviceProfileMode GatherMode = EDeviceProfileMode::DPM_SetCVarsForSingleDP;
634     Если (SectionName.EndsWith(UDeviceProfileFragment::StaticClass()->GetName()))
636       Записывает в GatherMode значение EDeviceProfileMode::DPM_SetCVarsForSingleFragment
640     Объявляет — TMap<FName, FString> DeviceProfileCVars = GatherDeviceProfileCVars(DPName.ToString(), GatherMode);
642     Перебор — for (const TPair<FName, FString>& Pair : DeviceProfileCVars)
644       Объявляет — const FString CVarKey = Pair.Key.ToString();
645       Объявляет — const FString& CVarValue = Pair.Value;
648       Объявляет — bool bIsScalabilityBucket = CVarKey.StartsWith(TEXT("sg."));
655       Объявляет — uint32 CVarPriority = bIsScalabilityBucket ? ECVF_SetByScalability : ECVF_SetByDeviceProfile;
656       Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*GDeviceProfilesIni, *CVarKey, *CVarValue, CVarPriority, false, true, DPName)
660 Иначе
663   Объявляет — TMap<FName, FString> DeviceProfileCVars = GatherDeviceProfileCVars(DeviceProfileName, EDeviceProfileMode::DPM_SetCVars);
666   Вызывает DeviceProfileScalabilityCVars.Empty()
669   Вызывает check(PushedSettings.Num() == 0)
672   Если (const FConfigSection* Section = GConfig->GetSection(TEXT("ConsoleVariables"), false, *GEngineIni))
674     Объявляет — static FName AllowScalabilityAtRuntimeName = "dp.AllowScalabilityGroupsToChangeAtRuntime";
675     Если (const FConfigValue* Value = Section->Find(AllowScalabilityAtRuntimeName))
677       Объявляет — const FString& KeyString = AllowScalabilityAtRuntimeName.ToString();
678       Объявляет — const FString& ValueString = Value->GetValue();
679       Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*GEngineIni, *KeyString, *ValueString, ECVF_SetBySystemSettingsIni)
684   Перебор — for (TPair<FName, FString>& Pair : DeviceProfileCVars)
686     Объявляет — const FString CVarKey = Pair.Key.ToString();
687     Объявляет — const FString& CVarValue = Pair.Value;
690     Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarKey);
691     Если (CVar)
694       Объявляет — FPushedCVarSetting OldSetting = FPushedCVarSetting(CVar->GetString(), CVar->GetFlags());
695       Вызывает PushedSettings.Add(CVarKey, OldSetting)
698       Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Pushing Device Profile CVar: [[%ls:%ls -> %ls]]", *CVarKey, *OldSetting.Value, *CVarValue)
700     Иначе
702       Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Creating unregistered Device Profile CVar: [[%ls:%ls]]", *CVarKey, *Pair.Value)
706     Объявляет — bool bIsScalabilityBucket = CVarKey.StartsWith(TEXT("sg."));
707     Если (bIsScalabilityBucket && CVarAllowScalabilityGroupsToChangeAtRuntime.GetValueOnGameThread() > 0)
709       Вызывает DeviceProfileScalabilityCVars.Add(*CVarKey, *CVarValue)
713     Объявляет — uint32 CVarPriority = bIsScalabilityBucket ? ECVF_SetByScalability : ECVF_SetByDeviceProfile;
714     Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*GDeviceProfilesIni, *CVarKey, *CVarValue, CVarPriority, false, true)
719 Ветка препроцессора — #if !UE_BUILD_SHIPPING
721   Объявляет — const TMap<FString, FString>& ConfigRules = FPlatformMisc::GetConfigRuleVars();
722   Перебор — for (const TPair<FString, FString>& Pair : ConfigRules)
724     Объявляет — FString Key = Pair.Key;
725     Если (Key.StartsWith("cvar_"))
727       Объявляет — FString CVarKey = Key.RightChop(5);
728       Объявляет — FString CVarValue = Pair.Value;
730       Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Setting ConfigRules Device Profile CVar: [[%ls:%ls]]", *CVarKey, *CVarValue)
733       Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*GDeviceProfilesIni, *CVarKey, *CVarValue, ECVF_SetByDeviceProfile)
739   Объявляет — static const TCHAR* DPCVarTags[]{ TEXT("DPCVars="), TEXT("DPCVar="), TEXT("ForceDPCVars=") };
740   Объявляет — static const EConsoleVariableFlags DPCVarPri[] = { ECVF_SetByDeviceProfile, ECVF_SetByDeviceProfile, ECVF_SetByCommandline };
741   Операция — static_assert(UE_ARRAY_COUNT(DPCVarTags) == UE_ARRAY_COUNT(DPCVarPri));
743   Цикл — for (int i = 0; i<UE_ARRAY_COUNT(DPCVarTags) ; i++)
745     Объявляет — const EConsoleVariableFlags RequestedPri = DPCVarPri[i];
746     Объявляет — const TCHAR* Tag = DPCVarTags[i];
747     Объявляет — const TCHAR* RequestedPriDesc = GetConsoleVariableSetByName(RequestedPri);
748     Объявляет — FString DPCVarString;
749     Цикл — for (const TCHAR* Cursor = FCommandLine::Get(); (Cursor != nullptr) && FParse::Value(Cursor, Tag, DPCVarString, false, &Cursor);)
752       Объявляет — TArray<FString> DPCVars;
753       Вызывает DPCVarString.ParseIntoArray(DPCVars, TEXT(","), true)
754       Перебор — for (const FString& DPCVar : DPCVars)
757         Объявляет — FString CVarKey, CVarValue;
758         Если (DPCVar.Split(TEXT("="), &CVarKey, &CVarValue))
760           Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Setting CommandLine Device Profile CVar: [[%ls:%ls]]", *CVarKey, *CVarValue)
763           Вызывает UE::ConfigUtilities::OnSetCVarFromIniEntry(*GDeviceProfilesIni, *CVarKey, *CVarValue, RequestedPri)
766           Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarKey))
768             Объявляет — const EConsoleVariableFlags ExistingPri = (EConsoleVariableFlags)(CVar->GetFlags() & ECVF_SetByMask);
769             Вызывает UE_CLOG(RequestedPri < ExistingPri, LogDeviceProfileManager, Warning, TEXT("-%s%s=%s requested priority is too low (%s < %s), value remains %s"), Tag, *CVarKey, *CVarValue, GetConsoleVariableSetByName(RequestedPri), GetConsoleVariableSetByName(ExistingPri), *CVar->GetString() )
```

<a id="sym-1325297"></a>

## RestorePushedState

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 781 · function

```
void RestorePushedState(TMap<FString,FPushedCVarSetting> & PushedSettings)
```

AST · строки 781–820

```
783 Если (CVarSetMode() > 0)
785   Объявляет — IConsoleManager& ConsoleManager = IConsoleManager::Get();
786   Объявляет — TArray<TTuple<FName, FString>> DPChain = UDeviceProfileManager::Get().GetDPChain(UDeviceProfileManager::Get().GetActiveDeviceProfileName(), GConfig);
787   Перебор — for (const auto& DP : DPChain)
789     Вызывает ConsoleManager.UnsetAllConsoleVariablesWithTag(DP.Get<0>())
792 Иначе
795   Цикл — for (TMap<FString, FPushedCVarSetting>::TIterator It(PushedSettings); It; ++It)
797     Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*It.Key());
798     Если (CVar)
800       Объявляет — const FPushedCVarSetting& Setting = It.Value();
803       Объявляет — EConsoleVariableFlags CurrentPriority = EConsoleVariableFlags(int32(CVar->GetFlags()) & (int32)ECVF_SetByMask);
804       Если (CurrentPriority > ECVF_SetByDeviceProfile && CurrentPriority > Setting.SetBy )
806         Вызывает UE_LOGF(LogDeviceProfileManager, Warning, "Popping Device Profile CVar skipped because priority has been overridden to higher than ECVF_SetByDeviceProfile since the last push [[%ls:%ls]]", *It.Key(), *Setting.Value)
808       Иначе
811         Вызывает CVar->SetWithCurrentPriority(*Setting.Value)
812         Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Popping Device Profile CVar: [[%ls:%ls]]", *It.Key(), *Setting.Value)
818   Вызывает PushedSettings.Reset()
```

<a id="sym-1325298"></a>

## UDeviceProfileManager::GetActiveDeviceProfileFragmentByTag

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 822 · function

```
const FSelectedFragmentProperties * UDeviceProfileManager::GetActiveDeviceProfileFragmentByTag(FName & FragmentTag) const
```

AST · строки 822–832

```
824 Перебор — for (const FSelectedFragmentProperties& SelectedFragment : PlatformFragmentsSelected)
826   Если (SelectedFragment.Tag == FragmentTag)
828     Возвращает &SelectedFragment
831 Возвращает nullptr
```

<a id="sym-1325299"></a>

## UDeviceProfileManager::ChangeTaggedFragmentState

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 835 · function

```
void UDeviceProfileManager::ChangeTaggedFragmentState(FName FragmentTag,bool bNewState)
```

AST · строки 835–853

```
837 Перебор — for (FSelectedFragmentProperties& Fragment : PlatformFragmentsSelected)
839   Если (Fragment.Tag == FragmentTag)
841     Если (bNewState != Fragment.bEnabled)
843       Вызывает UE_LOGF(LogInit, Log, "ChangeTaggedFragmentState: %ls=%d", *FragmentTag.ToString(), bNewState)
845       Вызывает RestorePushedState(PushedSettings)
847       Записывает в Fragment.bEnabled значение bNewState
848       Вызывает SetDeviceProfileCVars(GetActiveDeviceProfileName())
850     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325300"></a>

## UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 855 · function

```
void UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile(bool bPushSettings,bool bIsDeviceProfilePreview,bool bForceReload)
```

AST · строки 855–876

```
857 Объявляет — FString ActiveProfileName;
859 Если (DeviceProfileManagerSingleton)
861   Записывает в ActiveProfileName значение DeviceProfileManagerSingleton->ActiveDeviceProfile->GetName()
864   Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
865   Записывает в Context.bForceReload значение bForceReload
866   Вызывает Context.Load(TEXT("DeviceProfiles"), GDeviceProfilesIni)
868 Иначе
870   Записывает в ActiveProfileName значение GetPlatformDeviceProfileName()
873 Вызывает UE_LOGF(LogInit, Log, "Selected Device Profile: [%ls]", *ActiveProfileName)
875 Вызывает SetDeviceProfileCVars(ActiveProfileName)
```

<a id="sym-1325301"></a>

## UDeviceProfileManager::DoActiveProfilesReference

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 879 · function

```
bool UDeviceProfileManager::DoActiveProfilesReference(const TSet<FString> & DeviceProfilesToQuery)
```

AST · строки 879–922

```
881 Объявляет — TArray< FString > AvailableProfiles;
882 Вызывает GConfig->GetSectionNames(GDeviceProfilesIni, AvailableProfiles)
884 Объявляет — auto DoesProfileReference = [&AvailableProfiles, GDeviceProfilesIni = GDeviceProfilesIni](const FString& SearchProfile, const TSet<FString>& InDeviceProfilesToQuery) { // For each device profile, starting with the selected and working our way up the BaseProfileName tree, FString BaseDeviceProfileName = SearchProfile; bool bReachedEndOfTree = BaseDeviceProfileName.IsEmpty(); while (bReachedEndOfTree == false) { FString CurrentSectionName = FString::Printf(TEXT("%s %s"), *BaseDeviceProfileName, *UDeviceProfile::StaticClass()->GetName()); bool bProfileExists = AvailableProfiles.Contains(CurrentSectionName); if (bProfileExists) { if (InDeviceProfilesToQuery.Contains(BaseDeviceProfileName)) { return true; } // Get the next device profile name FString NextBaseDeviceProfileName; if (GConfig->GetString(*CurrentSectionName, TEXT("BaseProfileName"), NextBaseDeviceProfileName, GDeviceProfilesIni)) { BaseDeviceProfileName = NextBaseDeviceProfileName; } else { BaseDeviceProfileName.Empty(); } } bReachedEndOfTree = !bProfileExists || BaseDeviceProfileName.IsEmpty(); } return false; };
916 Объявляет — bool bDoActiveProfilesReferenceQuerySet = DoesProfileReference(DeviceProfileManagerSingleton->GetActiveProfile()->GetName(), DeviceProfilesToQuery);
917 Если (!bDoActiveProfilesReferenceQuerySet && DeviceProfileManagerSingleton->BaseDeviceProfile != nullptr)
919   Записывает в bDoActiveProfilesReferenceQuerySet значение DoesProfileReference(DeviceProfileManagerSingleton->BaseDeviceProfile->GetName(), DeviceProfilesToQuery)
921 Возвращает bDoActiveProfilesReferenceQuerySet
```

<a id="sym-1325302"></a>

## UDeviceProfileManager::DoActiveProfilesReference::__anond8ac1e170502

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 885 · function

```
UDeviceProfileManager::DoActiveProfilesReference::__anond8ac1e170502(const FString& SearchProfile, const TSet<FString>& InDeviceProfilesToQuery)
```

Лямбда AST · строки 885–914

```
884 Захват лямбды — [&AvailableProfiles, GDeviceProfilesIni = GDeviceProfilesIni]
887 Объявляет — FString BaseDeviceProfileName = SearchProfile;
888 Объявляет — bool bReachedEndOfTree = BaseDeviceProfileName.IsEmpty();
889 Цикл с условием — while (bReachedEndOfTree == false)
891   Объявляет — FString CurrentSectionName = FString::Printf(TEXT("%s %s"), *BaseDeviceProfileName, *UDeviceProfile::StaticClass()->GetName());
892   Объявляет — bool bProfileExists = AvailableProfiles.Contains(CurrentSectionName);
893   Если (bProfileExists)
895     Если (InDeviceProfilesToQuery.Contains(BaseDeviceProfileName))
897       Возвращает true
901     Объявляет — FString NextBaseDeviceProfileName;
902     Если (GConfig->GetString(*CurrentSectionName, TEXT("BaseProfileName"), NextBaseDeviceProfileName, GDeviceProfilesIni))
904       Записывает в BaseDeviceProfileName значение NextBaseDeviceProfileName
906     Иначе
908       Вызывает BaseDeviceProfileName.Empty()
911   Записывает в bReachedEndOfTree значение !bProfileExists || BaseDeviceProfileName.IsEmpty()
913 Возвращает false
```

<a id="sym-1325303"></a>

## UDeviceProfileManager::ReapplyDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 924 · function

```
void UDeviceProfileManager::ReapplyDeviceProfile(bool bForceReload,TSet<FString> * ModifiedCVars)
```

AST · строки 924–974

```
926 Объявляет — UDeviceProfile* OverrideProfile = DeviceProfileManagerSingleton->BaseDeviceProfile ? DeviceProfileManagerSingleton->GetActiveProfile() : nullptr;
927 Объявляет — UDeviceProfile* BaseProfile = DeviceProfileManagerSingleton->BaseDeviceProfile ? DeviceProfileManagerSingleton->BaseDeviceProfile : DeviceProfileManagerSingleton->GetActiveProfile();
929 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "ReapplyDeviceProfile applying profile: [%ls]", *BaseProfile->GetName())
931 Вызывает PreReapplyDeviceProfilesDelegate.Broadcast()
933 Если (ModifiedCVars != nullptr)
936   Если (OverrideProfile)
938     Перебор — for (const FString& CVarName : *ModifiedCVars)
940       Если (!PushedSettings.Contains(CVarName))
942         Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
943         Если (CVar)
945           Объявляет — FPushedCVarSetting OldSetting = FPushedCVarSetting(CVar->GetString(), CVar->GetFlags());
946           Вызывает PushedSettings.Add(CVarName, OldSetting)
950     Вызывает SetDeviceProfileCVars(DeviceProfileManagerSingleton->GetActiveProfile()->GetName())
953 Иначе
953   Если (OverrideProfile)
955     Вызывает UE_LOGF(LogDeviceProfileManager, Log, "ReapplyDeviceProfile applying override profile: [%ls]", *OverrideProfile->GetName())
957     Вызывает SetOverrideDeviceProfile(OverrideProfile)
959   Иначе
962     Вызывает PlatformFragmentsSelected.Empty()
964     Вызывает RestorePushedState(PushedSettings)
967     Вызывает InitializeCVarsForActiveDeviceProfile(false, false, bForceReload)
970     Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
973 Вызывает PostReapplyDeviceProfilesDelegate.Broadcast()
```

<a id="sym-1325304"></a>

## TestProfileForCircularReferences

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 976 · function

```
void TestProfileForCircularReferences(const FString & ProfileName,const FString & ParentName,const FConfigFile & PlatformConfigFile)
```

AST · строки 976–995

```
978 Объявляет — TArray<FString> ProfileDependancies;
979 Вызывает ProfileDependancies.Add(ProfileName)
980 Объявляет — FString CurrentParent = ParentName;
981 Цикл с условием — while (!CurrentParent.IsEmpty())
983   Если (ProfileDependancies.FindByPredicate([CurrentParent](const FString& InName) { return InName.Equals(CurrentParent); }))
985     Вызывает UE_LOGF(LogDeviceProfileManager, Fatal, "Device Profile %ls has a circular dependency on %ls", *ProfileName, *CurrentParent)
987   Иначе
989     Вызывает ProfileDependancies.Add(CurrentParent)
990     Объявляет — const FString SectionName = FString::Printf(TEXT("%s %s"), *CurrentParent, *UDeviceProfile::StaticClass()->GetName());
991     Вызывает CurrentParent.Reset()
992     Вызывает PlatformConfigFile.GetString(*SectionName, TEXT("BaseProfileName"), CurrentParent)
```

<a id="sym-1325305"></a>

## TestProfileForCircularReferences::__anond8ac1e170602

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 983 · function

```
TestProfileForCircularReferences::__anond8ac1e170602(const FString& InName)
```

Лямбда AST · строки 983–983

```
983 Захват лямбды — [CurrentParent]
983 Возвращает InName.Equals(CurrentParent)
```

<a id="sym-1325306"></a>

## UDeviceProfileManager::CreateProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 997 · function

```
UDeviceProfile * UDeviceProfileManager::CreateProfile(const FString & ProfileName,const FString & ProfileType,const FString & InSpecifyParentName,const TCHAR * ConfigPlatform)
```

AST · строки 997–1088

```
999 Объявляет — UDeviceProfile* DeviceProfile = FindObject<UDeviceProfile>( GetTransientPackage(), *ProfileName );
1000 Если (DeviceProfile == NULL)
1003   Объявляет — bool bNeedSaveToPlatformConfig = ConfigPlatform != nullptr && FDataDrivenPlatformInfoRegistry::GetPlatformInfo(FName(ConfigPlatform)).bIsConfidential;
1009   Объявляет — const FConfigFile* PlatformConfigFile = nullptr;
1010   Объявляет — FConfigFile LocalConfigFile;
1011   Если (FPlatformProperties::RequiresCookedData())
1013     Записывает в PlatformConfigFile значение GConfig->Find(GDeviceProfilesIni)
1015   Иначе
1017     Записывает в PlatformConfigFile значение FConfigCacheIni::FindOrLoadPlatformConfig(LocalConfigFile, TEXT("DeviceProfiles"), ConfigPlatform)
1019   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1020     Если (!PlatformConfigFile->Contains(ProfileName) && !PlatformConfigFile->Contains(ProfileName + " DeviceProfile"))
1023       Вызывает UE_LOGF(LogDeviceProfileManager, Display, "Deviceprofile %ls not found.", *ProfileName)
1028   Объявляет — FString ParentName = InSpecifyParentName;
1029   Если (ParentName.Len() == 0)
1031     Объявляет — const FString SectionName = FString::Printf(TEXT("%s %s"), *ProfileName, *UDeviceProfile::StaticClass()->GetName());
1032     Вызывает PlatformConfigFile->GetString(*SectionName, TEXT("BaseProfileName"), ParentName)
1035   Объявляет — UDeviceProfile* ParentObject = nullptr;
1037   Если (ParentName.Len() > 0 && ParentName != ProfileName)
1039     Записывает в ParentObject значение FindObject<UDeviceProfile>(GetTransientPackage(), *ParentName)
1040     Если (ParentObject == nullptr)
1042       Вызывает TestProfileForCircularReferences(ProfileName, ParentName, *PlatformConfigFile)
1043       Записывает в ParentObject значение CreateProfile(ParentName, ProfileType, TEXT(""), ConfigPlatform)
1048   Записывает в DeviceProfile значение NewObject<UDeviceProfile>(GetTransientPackage(), *ProfileName)
1049   Если (ConfigPlatform != nullptr)
1052     Записывает в DeviceProfile->ConfigPlatform значение ConfigPlatform
1053     Вызывает DeviceProfile->LoadConfig()
1059     Если (!bNeedSaveToPlatformConfig)
1061       Записывает в DeviceProfile->ConfigPlatform значение TEXT("")
1066   Вызывает DeviceProfile->ValidateProfile()
1069   Если (DeviceProfile->DeviceType.IsEmpty())
1071     Записывает в DeviceProfile->DeviceType значение ProfileType
1075   Записывает в DeviceProfile->BaseProfileName значение DeviceProfile->BaseProfileName.Len() > 0 ? DeviceProfile->BaseProfileName : ParentName
1076   Записывает в DeviceProfile->Parent значение ParentObject
1078   Вызывает DeviceProfile->AddToRoot()
1081   Вызывает Profiles.Add( DeviceProfile )
1084   Вызывает ManagerUpdatedDelegate.Broadcast()
1087 Возвращает DeviceProfile
```

<a id="sym-1325307"></a>

## UDeviceProfileManager::HasLoadableProfileName

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1090 · function

```
bool UDeviceProfileManager::HasLoadableProfileName(const FString & ProfileName,FName OptionalPlatformName)
```

AST · строки 1090–1118

```
1092 Объявляет — UDeviceProfile* DeviceProfile = FindObject<UDeviceProfile>(GetTransientPackage(), *ProfileName);
1093 Если (DeviceProfile != nullptr)
1095   Возвращает true
1098 Объявляет — FConfigCacheIni* ConfigSystem = GConfig;
1100 Если (OptionalPlatformName != NAME_None)
1102   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
1103     Записывает в ConfigSystem значение FConfigCacheIni::ForPlatform(OptionalPlatformName)
1104     Ветка препроцессора — #else
1106       Вызывает checkf(OptionalPlatformName == FName(FPlatformProperties::IniPlatformName()), TEXT("UDeviceProfileManager::HasLoadableProfileName - This platform cannot load configurations for other platforms."))
1115 Объявляет — FConfigFile* PlatformConfigFile = GConfig->Find(GDeviceProfilesIni);
1116 Объявляет — const FString SectionName = FString::Printf(TEXT("%s %s"), *ProfileName, *UDeviceProfile::StaticClass()->GetName());
1117 Возвращает PlatformConfigFile->Contains(SectionName)
```

<a id="sym-1325308"></a>

## UDeviceProfileManager::GetLoadableProfileNames

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1120 · function

```
TArray<FString> UDeviceProfileManager::GetLoadableProfileNames(FName OptionalPlatformName) const
```

AST · строки 1120–1149

```
1122 Объявляет — FConfigCacheIni* ConfigSystem = GConfig;
1124 Если (OptionalPlatformName != NAME_None)
1126   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
1127     Записывает в ConfigSystem значение FConfigCacheIni::ForPlatform(OptionalPlatformName)
1128     Ветка препроцессора — #else
1130       Вызывает checkf(OptionalPlatformName == FName(FPlatformProperties::IniPlatformName()), TEXT("UDeviceProfileManager::GetLoadableProfileNames - This platform cannot load configurations for other platforms."))
1135 Объявляет — TArray<FString> Results;
1136 Объявляет — FConfigFile* PlatformConfigFile = GConfig->Find(GDeviceProfilesIni);
1137 Перебор — for (const TTuple<FString, FConfigSection>& Entry : AsConst(*PlatformConfigFile))
1139   Объявляет — FString ProfileName;
1140   Объявляет — FString ProfileClass;
1142   Если (Entry.Key.Split(" ", &ProfileName, &ProfileClass) && ProfileClass == *UDeviceProfile::StaticClass()->GetName())
1144     Вызывает Results.Add(ProfileName)
1148 Возвращает Results
```

<a id="sym-1325309"></a>

## UDeviceProfileManager::DeleteProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1152 · function

```
void UDeviceProfileManager::DeleteProfile(UDeviceProfile * Profile)
```

Передаёт управление Profiles.Remove с аргументами  Profile . Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает Profiles.Remove( Profile )
```

<a id="sym-1325310"></a>

## UDeviceProfileManager::FindProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1158 · function

```
UDeviceProfile * UDeviceProfileManager::FindProfile(const FString & ProfileName,bool bCreateProfileOnFail,FName OptionalPlatformName)
```

AST · строки 1158–1178

```
1160 Объявляет — UDeviceProfile* FoundProfile = nullptr;
1162 Цикл — for( int32 Idx = 0; Idx < Profiles.Num(); Idx++ )
1164   Объявляет — UDeviceProfile* CurrentDevice = CastChecked<UDeviceProfile>( Profiles[Idx] );
1165   Если ( CurrentDevice->GetFName() == *ProfileName )
1167     Записывает в FoundProfile значение CurrentDevice
1168     Выходит из ближайшего цикла или switch — break;
1172 Если ( bCreateProfileOnFail && FoundProfile == nullptr )
1174   Объявляет — FString PlatformName = (OptionalPlatformName != NAME_None) ? OptionalPlatformName.ToString() : FString(FPlatformProperties::IniPlatformName());
1175   Записывает в FoundProfile значение CreateProfile(ProfileName, PlatformName)
1177 Возвращает FoundProfile
```

<a id="sym-1325311"></a>

## UDeviceProfileManager::OnManagerUpdated

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1181 · function

```
FOnDeviceProfileManagerUpdated & UDeviceProfileManager::OnManagerUpdated()
```

Границы Ctags · строки 1181–1184

```
1183 Возвращает ManagerUpdatedDelegate
```

<a id="sym-1325312"></a>

## UDeviceProfileManager::OnActiveDeviceProfileChanged

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1187 · function

```
FOnActiveDeviceProfileChanged & UDeviceProfileManager::OnActiveDeviceProfileChanged()
```

Границы Ctags · строки 1187–1190

```
1189 Возвращает ActiveDeviceProfileChangedDelegate
```

<a id="sym-1325313"></a>

## UDeviceProfileManager::WillReapplyDeviceProfiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1192 · function

```
FWillReapplyDeviceProfiles & UDeviceProfileManager::WillReapplyDeviceProfiles()
```

Границы Ctags · строки 1192–1195

```
1194 Возвращает PreReapplyDeviceProfilesDelegate
```

<a id="sym-1325314"></a>

## UDeviceProfileManager::OnReapplyDeviceProfiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1197 · function

```
FOnReapplyDeviceProfiles & UDeviceProfileManager::OnReapplyDeviceProfiles()
```

Границы Ctags · строки 1197–1200

```
1199 Возвращает PostReapplyDeviceProfilesDelegate
```

<a id="sym-1325315"></a>

## UDeviceProfileManager::GetProfileConfigFiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1202 · function

```
void UDeviceProfileManager::GetProfileConfigFiles(OUT TArray<FString> & OutConfigFiles)
```

AST · строки 1202–1217

```
1204 Объявляет — TSet<FString> SetOfPaths;
1207 Объявляет — const FString RelativeConfigFilePath = FString::Printf(TEXT("%sDefault%ss.ini"), *FPaths::SourceConfigDir(), *UDeviceProfile::StaticClass()->GetName());
1208 Вызывает SetOfPaths.Add(RelativeConfigFilePath)
1210 Цикл — for (int32 DeviceProfileIndex = 0; DeviceProfileIndex < Profiles.Num(); ++DeviceProfileIndex)
1212   Объявляет — UDeviceProfile* CurrentProfile = CastChecked<UDeviceProfile>(Profiles[DeviceProfileIndex]);
1213   Вызывает SetOfPaths.Add(CurrentProfile->GetDefaultConfigFilename())
1216 Записывает в OutConfigFiles значение SetOfPaths.Array()
```

<a id="sym-1325316"></a>

## UDeviceProfileManager::LoadProfiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1219 · function

```
void UDeviceProfileManager::LoadProfiles()
```

AST · строки 1219–1311

```
1221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDeviceProfileManager::LoadProfiles)
1223 Если ( !HasAnyFlags( RF_ClassDefaultObject ) )
1225   Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreConfigAccessTracking = UE::ConfigAccessTracking::FIgnoreScope();
1227   Объявляет — TMap<FString, FString> DeviceProfileToPlatformConfigMap;
1228   Вызывает DeviceProfileToPlatformConfigMap.Add(TEXT("GlobalDefaults,None"), FPlatformProperties::IniPlatformName())
1230   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
1231     Объявляет — TArray<FName> PlatformsToLoad = FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::TruePlatformsOnly);
1234     Цикл — for (int32 PlatformIndex = 0; PlatformIndex <= PlatformsToLoad.Num(); PlatformIndex++)
1236       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDeviceProfileManager::FindOrLoadPlatformConfig)
1239       Объявляет — FString ConfigLoadPlatform = PlatformIndex == 0 ? FString(FPlatformProperties::IniPlatformName()) : PlatformsToLoad[PlatformIndex - 1].ToString();
1242       Объявляет — FConfigFile LocalPlatformConfigFile;
1243       Объявляет — const FConfigFile* PlatformConfigFile = FConfigCacheIni::FindOrLoadPlatformConfig(LocalPlatformConfigFile, TEXT("DeviceProfiles"), *ConfigLoadPlatform);
1246       Объявляет — TArray<FString> ProfileDescriptions;
1247       Вызывает PlatformConfigFile->GetArray(TEXT("DeviceProfiles"), TEXT("DeviceProfileNameAndTypes"), ProfileDescriptions)
1250       Перебор — for (const FString& Desc : ProfileDescriptions)
1252         Если (!DeviceProfileToPlatformConfigMap.Contains(Desc))
1254           Вызывает DeviceProfileToPlatformConfigMap.Add(Desc, ConfigLoadPlatform)
1261   Цикл — for (auto It = DeviceProfileToPlatformConfigMap.CreateIterator(); It; ++It)
1264     Объявляет — FString Name, DeviceType;
1265     Вызывает It.Key().Split(TEXT(","), &Name, &DeviceType)
1267     Если (FindObject<UDeviceProfile>(GetTransientPackage(), *Name) == NULL)
1269       Вызывает CreateProfile(Name, DeviceType, TEXT(""), *It.Value())
1273   Ветка препроцессора — #if WITH_EDITOR
1274     Если (!FPlatformProperties::RequiresCookedData())
1277       Объявляет — ITargetPlatformManagerModule& TargetPlatformManager = GetTargetPlatformManagerRef();
1278       Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = TargetPlatformManager.GetTargetPlatforms();
1279       Цикл — for (int32 PlatformIndex = 0; PlatformIndex < TargetPlatforms.Num(); ++PlatformIndex)
1281         Объявляет — ITargetPlatform* Platform = TargetPlatforms[PlatformIndex];
1284         Объявляет — UDeviceProfile * DP = FindProfile(Platform->CookingDeviceProfileName(), false);
1285         Вызывает checkf(DP, TEXT("No Device Profile found for %s"), *Platform->CookingDeviceProfileName())
1287         Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
1289           Вызывает DP->SetPreviewTextureGroupRedirect(nullptr)
1292         Объявляет — const UTextureLODSettings* TextureLODSettingsObj = DP->GetTextureLODSettings();
1294         Вызывает Platform->RegisterTextureLODSettings(TextureLODSettingsObj)
1298       Вызывает BackupProfiles.Reset()
1300       Перебор — for (UDeviceProfile* DeviceProfile : Profiles)
1302         Объявляет — FString DuplicateName = DeviceProfile->GetName() + BackupSuffix;
1303         Объявляет — UDeviceProfile* BackupProfile = DuplicateObject<UDeviceProfile>(DeviceProfile, DeviceProfile->GetOuter(), FName(*DuplicateName));
1304         Вызывает BackupProfiles.Add(BackupProfile)
1309   Вызывает ManagerUpdatedDelegate.Broadcast()
```

<a id="sym-1325317"></a>

## UDeviceProfileManager::SaveProfiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1314 · function

```
void UDeviceProfileManager::SaveProfiles(bool bSaveToDefaults)
```

AST · строки 1314–1358

```
1316 Если ( !HasAnyFlags( RF_ClassDefaultObject ) )
1318   Если (bSaveToDefaults)
1320     Цикл — for (int32 DeviceProfileIndex = 0; DeviceProfileIndex < Profiles.Num(); ++DeviceProfileIndex)
1322       Объявляет — UDeviceProfile* CurrentProfile = CastChecked<UDeviceProfile>(Profiles[DeviceProfileIndex]);
1323       Объявляет — FString BackupName = CurrentProfile->GetName() + BackupSuffix;
1324       Объявляет — UDeviceProfile* BackupProfile = FindObject<UDeviceProfile>(GetTransientPackage(), *BackupName);
1327       Если (!AreProfilesTheSame(CurrentProfile, BackupProfile))
1330         Объявляет — UDeviceProfile* ParentProfile = CurrentProfile->GetParentProfile(true);
1331         Если (ParentProfile && CurrentProfile->TextureLODGroups.Num() == ParentProfile->TextureLODGroups.Num())
1334           Цикл — for (int32 i = CurrentProfile->TextureLODGroups.Num() - 1; i >= 0; i--)
1336             Если (CurrentProfile->TextureLODGroups[i] == ParentProfile->TextureLODGroups[i])
1338               Вызывает CurrentProfile->TextureLODGroups.RemoveAt(i)
1343         Вызывает CurrentProfile->TryUpdateDefaultConfigFile()
1346         Вызывает CurrentProfile->ValidateProfile()
1350   Иначе
1356   Вызывает ManagerUpdatedDelegate.Broadcast()
```

<a id="sym-1325318"></a>

## UDeviceProfileManager::SetPreviewDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1361 · function

```
void UDeviceProfileManager::SetPreviewDeviceProfile(UDeviceProfile * DeviceProfile,FName PreviewModeTag)
```

AST · строки 1361–1417

```
1363 Если (PreviewModeTag == NAME_None)
1365   Записывает в PreviewModeTag значение "UnknownPreviewMode"
1368 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "SetPreviewDeviceProfile Start : %ls %ls", *(DeviceProfile->GetName()), *(PreviewModeTag.ToString()) )
1370 Вызывает RestorePreviewDeviceProfile(PreviewModeTag)
1372 Записывает в PreviewDeviceProfile значение DeviceProfile
1374 Вызывает ActiveDeviceProfile->SetPreviewTextureGroupRedirect(PreviewDeviceProfile)
1376 Ветка препроцессора — #if WITH_EDITOR
1378   Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
1379   Объявляет — ITargetPlatform* TargetPlatform = TPM->GetRunningTargetPlatform();
1381   Объявляет — UDeviceProfile * CDP = UDeviceProfileManager::Get().FindProfile( TargetPlatform->CookingDeviceProfileName());
1386   Если ( CDP != ActiveDeviceProfile )
1388     Вызывает CDP->SetPreviewTextureGroupRedirect(PreviewDeviceProfile)
1394 Вызывает IConsoleManager::Get().PreviewPlatformCVars(*DeviceProfile->DeviceType, DeviceProfile->GetName(), PreviewModeTag)
1397 Объявляет — TMap<FName, FString> DeviceProfileCVars = GatherDeviceProfileCVars(DeviceProfile->GetName(), EDeviceProfileMode::DPM_CacheValues);
1398 Перебор — for (TPair<FName, FString>& Pair : DeviceProfileCVars)
1400   Объявляет — FString CVarKey = Pair.Key.ToString();
1401   Объявляет — const FString& CVarValue = Pair.Value;
1403   Объявляет — const bool bIsScalabilityBucket = CVarKey.StartsWith(TEXT("sg."));
1404   Если (bIsScalabilityBucket && CVarAllowScalabilityGroupsToChangeAtRuntime.GetValueOnGameThread() > 0)
1406     Вызывает PreviewDeviceProfileScalabilityCVars.Add(*CVarKey, *CVarValue)
1411 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
1413 Вызывает PreviewDeviceProfileChangedDelegate.Broadcast()
1415 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "SetPreviewDeviceProfile End : %ls %ls", *(DeviceProfile->GetName()), *(PreviewModeTag.ToString()) )
```

<a id="sym-1325319"></a>

## UDeviceProfileManager::RestorePreviewDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1420 · function

```
void UDeviceProfileManager::RestorePreviewDeviceProfile(FName PreviewModeTag)
```

AST · строки 1420–1456

```
1422 Если (PreviewModeTag == NAME_None)
1424   Записывает в PreviewModeTag значение "UnknownPreviewMode"
1427 Записывает в PreviewDeviceProfile значение nullptr
1429 Вызывает ActiveDeviceProfile->SetPreviewTextureGroupRedirect(nullptr)
1431 Ветка препроцессора — #if WITH_EDITOR
1433   Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
1434   Объявляет — ITargetPlatform* TargetPlatform = TPM->GetRunningTargetPlatform();
1436   Объявляет — UDeviceProfile * CDP = UDeviceProfileManager::Get().FindProfile( TargetPlatform->CookingDeviceProfileName());
1441   Если ( CDP != ActiveDeviceProfile )
1443     Вызывает CDP->SetPreviewTextureGroupRedirect(nullptr)
1448 Вызывает PreviewDeviceProfileScalabilityCVars.Empty()
1450 Вызывает IConsoleManager::Get().UnsetAllConsoleVariablesWithTag(PreviewModeTag, ECVF_SetByPreview)
1453 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
1455 Вызывает PreviewDeviceProfileChangedDelegate.Broadcast()
```

<a id="sym-1325320"></a>

## UDeviceProfileManager::SetOverrideDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1462 · function

```
void UDeviceProfileManager::SetOverrideDeviceProfile(UDeviceProfile * DeviceProfile)
```

AST · строки 1462–1482

```
1465 Если (!BaseDeviceProfile)
1467   Записывает в BaseDeviceProfile значение DeviceProfileManagerSingleton->GetActiveProfile()
1469 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Overriding DeviceProfile to %ls, base device profile %ls", *DeviceProfile->GetName(), *BaseDeviceProfile->GetName() )
1472 Вызывает PlatformFragmentsSelected.Empty()
1474 Вызывает RestorePushedState(PushedSettings)
1477 Вызывает DeviceProfileManagerSingleton->SetActiveDeviceProfile(DeviceProfile)
1478 Вызывает InitializeCVarsForActiveDeviceProfile()
1481 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1325321"></a>

## UDeviceProfileManager::RestoreDefaultDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1487 · function

```
void UDeviceProfileManager::RestoreDefaultDeviceProfile()
```

AST · строки 1487–1504

```
1490 Если (BaseDeviceProfile)
1492   Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Restoring overridden DP back to %ls", *BaseDeviceProfile->GetName())
1496   Вызывает RestorePushedState(PushedSettings)
1498   Вызывает PlatformFragmentsSelected.Empty()
1499   Вызывает SetActiveDeviceProfile(BaseDeviceProfile)
1500   Записывает в BaseDeviceProfile значение nullptr
1502   Вызывает InitializeCVarsForActiveDeviceProfile()
```

<a id="sym-1325322"></a>

## UDeviceProfileManager::HandleDeviceProfileOverrideChange

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1506 · function

```
void UDeviceProfileManager::HandleDeviceProfileOverrideChange()
```

AST · строки 1506–1538

```
1508 Объявляет — FString CVarValue = CVarDeviceProfileOverride.GetValueOnGameThread();
1510 Если (CVarValue.Len() > 0 && CVarValue != GetActiveProfile()->GetName())
1512   Объявляет — FString PlatformName = ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName());
1514   Объявляет — TArray<FString> DeviceProfileNameAndTypes;
1515   Объявляет — FConfigFile LocalConfigFile;
1516   Объявляет — const FConfigFile* PlatformConfigFile = FConfigCacheIni::FindOrLoadPlatformConfig(LocalConfigFile, TEXT("DeviceProfiles"), *PlatformName);
1517   Вызывает PlatformConfigFile->GetArray(TEXT("DeviceProfiles"), TEXT("DeviceProfileNameAndTypes"), DeviceProfileNameAndTypes)
1519   Объявляет — bool bCreateIfMissing = false;
1520   Перебор — for (const FString& Desc: DeviceProfileNameAndTypes)
1522     Объявляет — FString Name, DeviceType;
1523     Вызывает Desc.Split(TEXT(","), &Name, &DeviceType)
1524     Если ((DeviceType == PlatformName) && (Name == CVarValue))
1526       Записывает в bCreateIfMissing значение true
1527       Выходит из ближайшего цикла или switch — break;
1532   Объявляет — UDeviceProfile* NewActiveProfile = FindProfile(CVarValue, bCreateIfMissing);
1533   Если (NewActiveProfile)
1535     Вызывает SetOverrideDeviceProfile(NewActiveProfile)
```

<a id="sym-1325323"></a>

## UDeviceProfileManager::AreProfilesTheSame

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1540 · function

```
bool UDeviceProfileManager::AreProfilesTheSame(UDeviceProfile * Profile1,UDeviceProfile * Profile2) const
```

AST · строки 1540–1570

```
1542 Если (!AreTextureGroupsTheSame(Profile1, Profile2))
1545   Возвращает false
1548 Если (!Profile1->DeviceType.Equals(Profile2->DeviceType, ESearchCase::CaseSensitive))
1550   Возвращает false
1553 Если (!Profile1->BaseProfileName.Equals(Profile2->BaseProfileName, ESearchCase::CaseSensitive))
1555   Возвращает false
1559 Если (Profile1->CVars != Profile2->CVars)
1561   Возвращает false
1564 Если (Profile1->MatchingRules != Profile2->MatchingRules)
1566   Возвращает false
1569 Возвращает true
```

<a id="sym-1325324"></a>

## UDeviceProfileManager::AreTextureGroupsTheSame

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1572 · function

```
bool UDeviceProfileManager::AreTextureGroupsTheSame(UDeviceProfile * Profile1,UDeviceProfile * Profile2) const
```

AST · строки 1572–1597

```
1574 Если (!Profile1 || !Profile2)
1576   Возвращает false
1580 Если (Profile1->TextureLODGroups == Profile2->TextureLODGroups)
1582   Возвращает true
1585 Объявляет — UDeviceProfile* Parent1 = Profile1->GetParentProfile(true);
1586 Объявляет — UDeviceProfile* Parent2 = Profile2->GetParentProfile(true);
1589 Если (Parent1 && Parent2 && Profile1->TextureLODGroups == Parent1->TextureLODGroups && Profile2->TextureLODGroups == Parent2->TextureLODGroups)
1593   Возвращает true
1596 Возвращает false
```

<a id="sym-1325325"></a>

## UDeviceProfileManager::GetPreviewDeviceProfileSelectorModule

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1600 · function

```
IDeviceProfileSelectorModule * UDeviceProfileManager::GetPreviewDeviceProfileSelectorModule(FConfigCacheIni * PreviewConfigSystemIn)
```

AST · строки 1600–1613

```
1603 Объявляет — FString PreviewDeviceProfileSelectionModuleName;
1604 Если (PreviewConfigSystemIn->GetString(TEXT("DeviceProfileManager"), TEXT("PreviewDeviceProfileSelectionModule"), PreviewDeviceProfileSelectionModuleName, GEngineIni))
1607   Если (IDeviceProfileSelectorModule* DPSelectorModule = FModuleManager::LoadModulePtr<IDeviceProfileSelectorModule>(*PreviewDeviceProfileSelectionModuleName))
1609     Возвращает DPSelectorModule
1612 Возвращает nullptr
```

<a id="sym-1325326"></a>

## UDeviceProfileManager::GetDeviceProfileSelectorModule

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1616 · function

```
IDeviceProfileSelectorModule * UDeviceProfileManager::GetDeviceProfileSelectorModule()
```

AST · строки 1616–1629

```
1618 Объявляет — static FString DeviceProfileSelectionModule;
1619 Объявляет — static bool bReadModuleNameFromConfig = GConfig->GetString(TEXT("DeviceProfileManager"), TEXT("DeviceProfileSelectionModule"), DeviceProfileSelectionModule, GEngineIni);
1621 Если (bReadModuleNameFromConfig)
1623   Если (IDeviceProfileSelectorModule* DPSelectorModule = FModuleManager::LoadModulePtr<IDeviceProfileSelectorModule>(*DeviceProfileSelectionModule))
1625     Возвращает DPSelectorModule
1628 Возвращает nullptr
```

<a id="sym-1325327"></a>

## UDeviceProfileManager::GetPlatformDeviceProfileName

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1631 · function

```
const FString UDeviceProfileManager::GetPlatformDeviceProfileName()
```

AST · строки 1631–1655

```
1633 Объявляет — FString ActiveProfileName = FPlatformProperties::PlatformName();
1636 Объявляет — FString OverrideProfileName;
1637 Если (FParse::Value(FCommandLine::Get(), TEXT("DeviceProfile="), OverrideProfileName) || FParse::Value(FCommandLine::Get(), TEXT("DP="), OverrideProfileName))
1639   Возвращает OverrideProfileName
1643 Записывает в OverrideProfileName значение CVarDeviceProfileOverride.GetValueOnGameThread()
1644 Если (OverrideProfileName.Len() > 0)
1646   Возвращает OverrideProfileName
1649 Если (IDeviceProfileSelectorModule* DPSelectorModule = GetDeviceProfileSelectorModule())
1651   Записывает в ActiveProfileName значение DPSelectorModule->GetRuntimeDeviceProfileName()
1654 Возвращает ActiveProfileName
```

<a id="sym-1325328"></a>

## UDeviceProfileManager::GetActiveDeviceProfileName

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1658 · function

```
const FString UDeviceProfileManager::GetActiveDeviceProfileName()
```

AST · строки 1658–1668

```
1660 Если (ActiveDeviceProfile != nullptr)
1662   Возвращает ActiveDeviceProfile->GetName()
1664 Иначе
1666   Возвращает GetPlatformDeviceProfileName()
```

<a id="sym-1325329"></a>

## UDeviceProfileManager::GetActiveProfileName

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1670 · function

```
const FString UDeviceProfileManager::GetActiveProfileName()
```

Возвращает результат GetPlatformDeviceProfileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1670–1673

```
1672 Возвращает GetPlatformDeviceProfileName()
```

<a id="sym-1325330"></a>

## UDeviceProfileManager::GetScalabilityCVar

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1675 · function

```
bool UDeviceProfileManager::GetScalabilityCVar(const FString & CVarName,int32 & OutValue)
```

AST · строки 1675–1689

```
1677 Если (const FString* CVarValue = PreviewDeviceProfileScalabilityCVars.Find(CVarName))
1679   Вызывает TTypeFromString<int32>::FromString(OutValue, **CVarValue)
1680   Возвращает true
1682 Если (const FString* CVarValue = DeviceProfileScalabilityCVars.Find(CVarName))
1684   Вызывает TTypeFromString<int32>::FromString(OutValue, **CVarValue)
1685   Возвращает true
1688 Возвращает false
```

<a id="sym-1325331"></a>

## UDeviceProfileManager::GetScalabilityCVar

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1691 · function

```
bool UDeviceProfileManager::GetScalabilityCVar(const FString & CVarName,float & OutValue)
```

AST · строки 1691–1705

```
1693 Если (const FString* CVarValue = PreviewDeviceProfileScalabilityCVars.Find(CVarName))
1695   Вызывает TTypeFromString<float>::FromString(OutValue, **CVarValue)
1696   Возвращает true
1698 Если (const FString* CVarValue = DeviceProfileScalabilityCVars.Find(CVarName))
1700   Вызывает TTypeFromString<float>::FromString(OutValue, **CVarValue)
1701   Возвращает true
1704 Возвращает false
```

<a id="sym-1325332"></a>

## UDeviceProfileManager::SetActiveDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1707 · function

```
void UDeviceProfileManager::SetActiveDeviceProfile(UDeviceProfile * DeviceProfile)
```

AST · строки 1707–1730

```
1709 Записывает в ActiveDeviceProfile значение DeviceProfile
1711 Вызывает UE_LOGF(LogDeviceProfileManager, Verbose, "Available device profiles:")
1712 Цикл — for (int32 Idx = 0; Idx < Profiles.Num(); ++Idx)
1714   Объявляет — UDeviceProfile* Profile = Cast<UDeviceProfile>(Profiles[Idx]);
1715   Объявляет — const void* TextureLODGroupsAddr = Profile ? Profile->TextureLODGroups.GetData() : nullptr;
1716   Объявляет — const int32 NumTextureLODGroups = Profile ? Profile->TextureLODGroups.Num() : 0;
1717   Вызывает UE_LOGF(LogDeviceProfileManager, Verbose, "\t[%p][%p %d] %ls, ", Profile, TextureLODGroupsAddr, NumTextureLODGroups, Profile ? *Profile->GetName() : TEXT("None"))
1720 Объявляет — const void* TextureLODGroupsAddr = ActiveDeviceProfile ? ActiveDeviceProfile->TextureLODGroups.GetData() : nullptr;
1721 Объявляет — const int32 NumTextureLODGroups = ActiveDeviceProfile ? ActiveDeviceProfile->TextureLODGroups.Num() : 0;
1722 Вызывает UE_LOGF(LogDeviceProfileManager, Log, "Active device profile: [%p][%p %d] %ls", ActiveDeviceProfile, TextureLODGroupsAddr, NumTextureLODGroups, ActiveDeviceProfile ? *ActiveDeviceProfile->GetName() : TEXT("None"))
1724 Вызывает CSV_METADATA(TEXT("DeviceProfile"), *GetActiveDeviceProfileName())
1726 Вызывает ActiveDeviceProfileChangedDelegate.Broadcast()
1729 Вызывает FGenericCrashContext::SetEngineData(TEXT("DeviceProfile.Name"), GetActiveDeviceProfileName())
```

<a id="sym-1325333"></a>

## UDeviceProfileManager::GetActiveProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1733 · function

```
UDeviceProfile * UDeviceProfileManager::GetActiveProfile() const
```

AST · строки 1733–1736

```
1735 Возвращает ActiveDeviceProfile
```

<a id="sym-1325334"></a>

## UDeviceProfileManager::GetPreviewDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1738 · function

```
UDeviceProfile * UDeviceProfileManager::GetPreviewDeviceProfile() const
```

AST · строки 1738–1741

```
1740 Возвращает PreviewDeviceProfile
```

<a id="sym-1325335"></a>

## UDeviceProfileManager::GetAllPossibleParentProfiles

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1743 · function

```
void UDeviceProfileManager::GetAllPossibleParentProfiles(const UDeviceProfile * ChildProfile,OUT TArray<UDeviceProfile * > & PossibleParentProfiles) const
```

AST · строки 1743–1772

```
1745 Перебор — for(auto& NextProfile : Profiles)
1747   Объявляет — UDeviceProfile* ParentProfile = CastChecked<UDeviceProfile>(NextProfile);
1748   Если (ParentProfile->DeviceType == ChildProfile->DeviceType && ParentProfile != ChildProfile)
1750     Объявляет — bool bIsValidPossibleParent = true;
1752     Объявляет — UDeviceProfile* CurrentAncestor = ParentProfile;
1753     Тело цикла — do
1755       Если (CurrentAncestor->BaseProfileName == ChildProfile->GetName())
1757         Записывает в bIsValidPossibleParent значение false
1758         Выходит из ближайшего цикла или switch — break;
1760       Иначе
1762         Записывает в CurrentAncestor значение CurrentAncestor->Parent != nullptr ? CastChecked<UDeviceProfile>(CurrentAncestor->Parent) : NULL
1753     Условие продолжения — (CurrentAncestor && bIsValidPossibleParent)
1766     Если (bIsValidPossibleParent)
1768       Вызывает PossibleParentProfiles.Add(ParentProfile)
```

<a id="sym-1325336"></a>

## UDeviceProfileManager::GetActiveDeviceProfileMatchedFragmentsString

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1774 · function

```
const FString UDeviceProfileManager::GetActiveDeviceProfileMatchedFragmentsString(bool bEnabledOnly,bool bIncludeTags,bool bAlphaSort)
```

Возвращает результат FragmentPropertyArrayToFragmentString с аргументами PlatformFragmentsSelected, bEnabledOnly, bIncludeTags, bAlphaSort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1774–1777

```
1776 Возвращает FragmentPropertyArrayToFragmentString(PlatformFragmentsSelected, bEnabledOnly, bIncludeTags, bAlphaSort)
```

<a id="sym-1325337"></a>

## GetCVarForDeviceProfile

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1780 · function

```
bool GetCVarForDeviceProfile(FOutputDevice & Ar,FString DPName,FString CVarName)
```

AST · строки 1780–1810

```
1782 Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(DPName, false);
1783 Если (DeviceProfile == nullptr)
1785   Вызывает Ar.Logf(TEXT("Unable to find device profile %s"), *DPName)
1786   Возвращает false
1789 Объявляет — FString Value;
1790 Объявляет — const FString* DPValue = DeviceProfile->GetAllExpandedCVars().Find(CVarName);
1791 Если (DPValue != nullptr)
1793   Записывает в Value значение *DPValue
1795 Иначе
1797   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
1798   Если (!CVar)
1800     Вызывает Ar.Logf(TEXT("Unable to find cvar %s"), *CVarName)
1801     Возвращает false
1804   Записывает в Value значение CVar->GetDefaultValue()
1807 Вызывает Ar.Logf(TEXT("%s@%s = \"%s\""), *DPName, *CVarName, *Value)
1809 Возвращает true
```

<a id="sym-1325338"></a>

## FPlatformCVarExec::Exec_Runtime

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1819 · function

```
bool FPlatformCVarExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1819–1927

```
1821 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
1822   Если (FParse::Command(&Cmd, TEXT("dpcvar")))
1824     Объявляет — FString DPName, CVarName;
1825     Если (FString(Cmd).Split(TEXT("@"), &DPName, &CVarName) == false)
1827       Возвращает false
1830     Возвращает GetCVarForDeviceProfile(Ar, DPName, CVarName)
1832   Иначе
1832     Если (FParse::Command(&Cmd, TEXT("dpdump")))
1834       Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(Cmd, false);
1835       Если (DeviceProfile)
1837         Вызывает Ar.Logf(TEXT("All cvars found for deviceprofile %s"), Cmd)
1838         Перебор — for (const auto& Pair : DeviceProfile->GetAllExpandedCVars())
1840           Вызывает Ar.Logf(TEXT("%s = %s"), *Pair.Key, *Pair.Value)
1844         Объявляет — FArrayProperty* LODGroupsProperty = FindFProperty<FArrayProperty>(UDeviceProfile::StaticClass(), GET_MEMBER_NAME_CHECKED(UTextureLODSettings, TextureLODGroups));
1845         Объявляет — FScriptArrayHelper_InContainer ArrayHelper(LODGroupsProperty, DeviceProfile);
1846         Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); Index++)
1848           Объявляет — FString Buffer;
1849           Вызывает LODGroupsProperty->Inner->ExportTextItem_Direct(Buffer, ArrayHelper.GetRawPtr(Index), ArrayHelper.GetRawPtr(Index), DeviceProfile, 0)
1850           Вызывает Ar.Logf(TEXT("LODGroup[%d]=%s"), Index, *Buffer)
1854     Иначе
1854       Если (FParse::Command(&Cmd, TEXT("dpdumppreview")))
1856         Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(Cmd, false);
1857         Если (DeviceProfile)
1859           Вызывает Ar.Logf(TEXT("All preview cvars found for deviceprofile %s"), Cmd)
1860           Перебор — for (const auto& Pair : DeviceProfile->GetAllPreviewCVars())
1862             Вызывает Ar.Logf(TEXT("%s = %s"), *Pair.Key, *Pair.Value)
1866       Иначе
1866         Если (FParse::Command(&Cmd, TEXT("dppreview")))
1868           Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(Cmd, false);
1869           Если (DeviceProfile)
1871             Вызывает UDeviceProfileManager::Get().SetPreviewDeviceProfile(DeviceProfile)
1874         Иначе
1874           Если (FParse::Command(&Cmd, TEXT("dprestore")))
1876             Вызывает UDeviceProfileManager::Get().RestorePreviewDeviceProfile()
1878           Иначе
1878             Если (FParse::Command(&Cmd, TEXT("dpreload")))
1881               Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda( [](const TCHAR* Key, IConsoleObject* ConsoleObject) { if (IConsoleVariable* AsVariable = ConsoleObject->AsVariable()) { AsVariable->ClearPlatformVariables(); } }))
1892               Перебор — for (const TObjectPtr<UDeviceProfile>& DeviceProfile : UDeviceProfileManager::Get().Profiles)
1894                 Вызывает DeviceProfile->ClearAllExpandedCVars()
1897               Вызывает FConfigCacheIni::ClearOtherPlatformConfigs()
1899   Ветка препроцессора — #else
1900     Если (FParse::Command(&Cmd, TEXT("dpdump")))
1902       Объявляет — UDeviceProfile* DeviceProfile = UDeviceProfileManager::Get().FindProfile(Cmd, false);
1903       Если (DeviceProfile)
1905         Вызывает Ar.Logf(TEXT("All cvars found for deviceprofile %s"), Cmd)
1906         Вызывает Ar.Logf(TEXT("  CVARS CURRENTLY DISABLED DUE TO ALLOW_OTHER_PLATFORM_CONFIG"), Cmd)
1909         Объявляет — FArrayProperty* LODGroupsProperty = FindFProperty<FArrayProperty>(UDeviceProfile::StaticClass(), GET_MEMBER_NAME_CHECKED(UTextureLODSettings, TextureLODGroups));
1910         Объявляет — FScriptArrayHelper_InContainer ArrayHelper(LODGroupsProperty, DeviceProfile);
1911         Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); Index++)
1913           Объявляет — FString Buffer;
1914           Вызывает LODGroupsProperty->Inner->ExportTextItem_Direct(Buffer, ArrayHelper.GetRawPtr(Index), ArrayHelper.GetRawPtr(Index), DeviceProfile, 0)
1915           Вызывает Ar.Logf(TEXT("LODGroup[%d]=%s"), Index, *Buffer)
1920 Объявляет — else if (FParse::Command(&Cmd, TEXT("dpreapply")))
1922 Вызывает UDeviceProfileManager::Get().ReapplyDeviceProfile()
1926 Возвращает false
```

<a id="sym-1325339"></a>

## FPlatformCVarExec::Exec_Runtime::__anond8ac1e170702

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileManager.cpp, строка 1883 · function

```
FPlatformCVarExec::Exec_Runtime::__anond8ac1e170702(const TCHAR* Key, IConsoleObject* ConsoleObject)
```

Лямбда AST · строки 1883–1889

```
1882 Захват лямбды — []
1884 Если (IConsoleVariable* AsVariable = ConsoleObject->AsVariable())
1886   Вызывает AsVariable->ClearPlatformVariables()
```

<a id="sym-1325340"></a>

## FRulePropertiesContainer::RetrievePropertyValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 46 · function

```
bool FRulePropertiesContainer::RetrievePropertyValue(IDeviceProfileSelectorModule * DPSelectorModule,const FName & PropertyType,FString & PropertyValueOUT)
```

AST · строки 46–66

```
48 Объявляет — static const FString CommandLine = FCommandLine::Get();
50 Если (PropertyType == SRC_Chipset)
50   Записывает в PropertyValueOUT значение FPlatformMisc::GetCPUChipset()
51 Иначе
51   Если (PropertyType == SRC_MakeAndModel)
51     Записывает в PropertyValueOUT значение FPlatformMisc::GetDeviceMakeAndModel()
52   Иначе
52     Если (PropertyType == SRC_OSVersion)
52       Записывает в PropertyValueOUT значение FPlatformMisc::GetOSVersion()
53     Иначе
53       Если (PropertyType == SRC_PrimaryGPUDesc)
53         Записывает в PropertyValueOUT значение FPlatformMisc::GetGPUDriverInfo(FPlatformMisc::GetPrimaryGPUBrand()).DeviceDescription
54       Иначе
54         Если (PropertyType == SRC_PreviousRegexMatch)
54           Записывает в PropertyValueOUT значение PreviousRegexMatches[0]
55         Иначе
55           Если (PropertyType == SRC_PreviousRegexMatch1)
55             Записывает в PropertyValueOUT значение PreviousRegexMatches[1]
56           Иначе
56             Если (PropertyType == SRC_CommandLine)
56               Записывает в PropertyValueOUT значение CommandLine
58             Иначе
58               Если (DPSelectorModule && DPSelectorModule->GetSelectorPropertyValue(PropertyType, PropertyValueOUT))
58                 Операция — ;
60               Иначе
60                 Если (const FString* Value = UserDefinedValues.Find(PropertyType))
60                   Записывает в PropertyValueOUT значение *Value
61                 Иначе
63                   Возвращает false
65 Возвращает true
```

<a id="sym-1325341"></a>

## FRulePropertiesContainer::ExpandVariables

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 75 · function

```
bool FRulePropertiesContainer::ExpandVariables(IDeviceProfileSelectorModule * DPSelectorModule,const FString & ParamsString,FString & ExpandedResultOUT,FString & ErrorsOUT)
```

AST · строки 75–116

```
77 Если (ParamsString.IsValidIndex(0) && ParamsString.GetCharArray()[0] == TEXT('@'))
79   Записывает в ExpandedResultOUT значение ParamsString.RightChop(1)
80   Возвращает true
83 Вызывает ErrorsOUT.Reset()
84 Объявляет — FString Result = ParamsString;
86 Объявляет — int32 VarTokenIndex = INDEX_NONE;
87 Цикл с условием — while ((VarTokenIndex = ParamsString.Find(TEXT("$("), ESearchCase::CaseSensitive, ESearchDir::FromEnd, VarTokenIndex)) != INDEX_NONE)
89   Объявляет — int32 VarTokenEndIndex = ParamsString.Find(TEXT(")"), ESearchCase::CaseSensitive, ESearchDir::FromStart, VarTokenIndex + 2);
91   Если (VarTokenEndIndex != INDEX_NONE)
93     Объявляет — FString SourceVarWithTokens = ParamsString.Mid(VarTokenIndex, (VarTokenEndIndex - VarTokenIndex) + 1);
94     Объявляет — FString SourceVar = SourceVarWithTokens.Mid(2, (VarTokenEndIndex - VarTokenIndex) - 2);
95     Объявляет — int32 FindIdxDummy;
96     Объявляет — FString RetrievedValue;
97     Если (SourceVar.FindChar(TEXT('$'), FindIdxDummy) || SourceVar.FindChar(TEXT('('), FindIdxDummy) || !RetrievePropertyValue(DPSelectorModule, FName(SourceVar), RetrievedValue))
99       Записывает в ErrorsOUT значение FString::Printf(TEXT("could not find %s (from %s)"), *SourceVarWithTokens, *ParamsString)
100       Возвращает false
102     Иначе
104       Вызывает Result.RemoveAt(VarTokenIndex, (VarTokenEndIndex - VarTokenIndex)+1)
105       Вызывает Result.InsertAt(VarTokenIndex, *RetrievedValue)
108   Иначе
110     Записывает в ErrorsOUT значение FString::Printf(TEXT("no closing parenthesis for %s"), *ParamsString)
111     Возвращает false
114 Записывает в ExpandedResultOUT значение Result
115 Возвращает true
```

<a id="sym-1325342"></a>

## FRulePropertiesContainer::SetUserDefinedValue

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 118 · function

```
void FRulePropertiesContainer::SetUserDefinedValue(FName PropertyName,const FString & PropertyValue)
```

Передаёт управление UserDefinedValues.Add с аргументами PropertyName, PropertyValue. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает UserDefinedValues.Add(PropertyName, PropertyValue)
```

<a id="sym-1325343"></a>

## FRuleMatchRunner::FRuleMatchRunner

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 137 · function

```
FRuleMatchRunner::FRuleMatchRunner(FRulePropertiesContainer & RulePropertiesIN,FOutputDevice * ErrorDeviceIn)
```

AST · строки 137–137

```
137 Инициализирует — : RuleProperties(RulePropertiesIN), ErrorDevice(ErrorDeviceIn)
137 Пустое тело функции.
```

<a id="sym-1325344"></a>

## FRuleMatchRunner::ProcessRule

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 138 · function

```
bool FRuleMatchRunner::ProcessRule(IDeviceProfileSelectorModule * DPSelectorModule,const FDeviceProfileMatchCriterion & DeviceProfileMatchCriterion,const FString & RuleName)
```

AST с фрагментами · строки 138–308

```
140 Объявляет — bool bCurrentMatch = true;
142 Объявляет — const FString& SourceString = DeviceProfileMatchCriterion.Arg1;
143 Объявляет — FName CompareType = DeviceProfileMatchCriterion.Operator;
144 Объявляет — const FString& MatchString = DeviceProfileMatchCriterion.Arg2;
146 Объявляет — const bool bNumericOperands = SourceString.IsNumeric() && MatchString.IsNumeric();
148 Если (CompareType == CMP_Equal)
150   Если (SourceString != MatchString)
152     Записывает в bCurrentMatch значение false
155 Иначе
155   Если (CompareType == CMP_Less)
157     Если ((bNumericOperands && FCString::Atof(*SourceString) >= FCString::Atof(*MatchString)) || (!bNumericOperands && SourceString >= MatchString))
159       Записывает в bCurrentMatch значение false
162   Иначе
162     Если (CompareType == CMP_LessEqual)
164       Если ((bNumericOperands && FCString::Atof(*SourceString) > FCString::Atof(*MatchString)) || (!bNumericOperands && SourceString > MatchString))
166         Записывает в bCurrentMatch значение false
169     Иначе
169       Если (CompareType == CMP_Greater)
171         Если ((bNumericOperands && FCString::Atof(*SourceString) <= FCString::Atof(*MatchString)) || (!bNumericOperands && SourceString <= MatchString))
173           Записывает в bCurrentMatch значение false
176       Иначе
176         Если (CompareType == CMP_GreaterEqual)
178           Если ((bNumericOperands && FCString::Atof(*SourceString) < FCString::Atof(*MatchString)) || (!bNumericOperands && SourceString < MatchString))
180             Записывает в bCurrentMatch значение false
183         Иначе
183           Если (CompareType == CMP_NotEqual)
185             Если (*SourceString == MatchString)
187               Записывает в bCurrentMatch значение false
190           Иначе
190             Если (CompareType == CMP_Or || CompareType == CMP_And)
192               Объявляет — bool bArg1, bArg2;
194               Если (bNumericOperands)
196                 Записывает в bArg1 значение FCString::Atoi(*SourceString) != 0
197                 Записывает в bArg2 значение FCString::Atoi(*MatchString) != 0
199               Иначе
201                 Объявляет — static const FString TrueString("true");
202                 Записывает в bArg1 значение SourceString == TrueString
203                 Записывает в bArg2 значение MatchString == TrueString
206               Если (CompareType == CMP_Or)
208                 Записывает в bCurrentMatch значение (bArg1 || bArg2)
210               Иначе
212                 Записывает в bCurrentMatch значение (bArg1 && bArg2)
215             Иначе
215               Если (CompareType == CMP_EqualIgnore)
217                 Если (SourceString.ToLower() != MatchString.ToLower())
219                   Записывает в bCurrentMatch значение false
222               Иначе
222                 Если (CompareType == CMP_LessIgnore)
224                   Если (SourceString.ToLower() >= MatchString.ToLower())
226                     Записывает в bCurrentMatch значение false
229                 Иначе
229                   Если (CompareType == CMP_LessEqualIgnore)
231                     Если (SourceString.ToLower() > MatchString.ToLower())
233                       Записывает в bCurrentMatch значение false
236                   Иначе
236                     Если (CompareType == CMP_GreaterIgnore)
238                       Если (SourceString.ToLower() <= MatchString.ToLower())
240                         Записывает в bCurrentMatch значение false
242                       Иначе
242                         Если (CompareType == CMP_GreaterEqualIgnore)
244                           Если (SourceString.ToLower() < MatchString.ToLower())
246                             Записывает в bCurrentMatch значение false
250                     Иначе
250                       Если (CompareType == CMP_NotEqualIgnore)
252                         Если (SourceString.ToLower() == MatchString.ToLower())
254                           Записывает в bCurrentMatch значение false
257                       Иначе
257                         Если (CompareType == CMP_Regex)
259                           Объявляет — const FRegexPattern RegexPattern(MatchString);
260                           Объявляет — FRegexMatcher RegexMatcher(RegexPattern, SourceString);
261                           Если (RegexMatcher.FindNext())
263                             Записывает в RuleProperties.PreviousRegexMatches[0] значение RegexMatcher.GetCaptureGroup(1)
264                             Записывает в RuleProperties.PreviousRegexMatches[1] значение RegexMatcher.GetCaptureGroup(2)
266                           Иначе
268                             Вызывает RuleProperties.PreviousRegexMatches[0].Empty()
269                             Вызывает RuleProperties.PreviousRegexMatches[1].Empty()
271                             Записывает в bCurrentMatch значение false
274                         Иначе
274                           Если (CompareType == CMP_Hash)
281                             Объявляет — FString MatchHashString;
282                             Объявляет — FString SaltString;
283                             Если (!MatchString.Split(TEXT("|"), &SaltString, &MatchHashString))
285                               Записывает в MatchHashString значение MatchString
287                             Объявляет — FString HashInputString = SourceString + SaltString
288                             Ветка препроцессора — #ifdef HASH_PEPPER_SECRET_GUID
289                               Операция — + HASH_PEPPER_SECRET_GUID.ToString()
291                             Операция — ;
293                             Объявляет — FSHAHash SourceHash;
294                             Вызывает FSHA1::HashBuffer(TCHAR_TO_ANSI(*HashInputString), HashInputString.Len(), SourceHash.Hash)
295                             Если (SourceHash.ToString() != MatchHashString.ToUpper())
297                               Записывает в bCurrentMatch значение false
300                           Иначе
302                             Вызывает ErrorDevice->Logf(TEXT("rule %s unknown operator type, %s"), *RuleName, *CompareType.ToString())
304                             Записывает в bCurrentMatch значение false
307 Возвращает bCurrentMatch
```

<a id="sym-1325345"></a>

## EvaluateMatch

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 311 · function

```
bool EvaluateMatch(IDeviceProfileSelectorModule * DPSelectorModule,const FString & RuleName,const FDPMatchingRulestructBase & rule,FRulePropertiesContainer & RuleProperties,FString & SelectedFragmentsOUT,FOutputDevice * Errors)
```

AST · строки 311–498

```
313 Если (!rule.AppendFragments.IsEmpty())
315   Если (!SelectedFragmentsOUT.IsEmpty())
317     Обновляет SelectedFragmentsOUT операцией += с TEXT(",")
320   Обновляет SelectedFragmentsOUT операцией += с rule.AppendFragments
323 Если (!rule.SetUserVar.IsEmpty())
325   Объявляет — TArray<FString> NewSRCs;
326   Вызывает rule.SetUserVar.ParseIntoArray(NewSRCs, TEXT(","), true)
327   Перебор — for (FString& SRCentry : NewSRCs)
329     Объявляет — FString CSRCType, CSRCValue;
330     Если (SRCentry.Split(TEXT("="), &CSRCType, &CSRCValue))
332       Объявляет — FString ExpandedValue;
333       Объявляет — FString ErrorStr;
334       Если (!RuleProperties.ExpandVariables(DPSelectorModule, CSRCValue, ExpandedValue, ErrorStr))
336         Вызывает Errors->Logf(TEXT("MatchesRules: rule %s failed. SetSRC %s= could not find %s"), *RuleName, *CSRCType, *ErrorStr)
338       Иначе
340         Вызывает RuleProperties.SetUserDefinedValue(FName(CSRCType), ExpandedValue)
341         Вызывает UE_LOGF(LogInit, Verbose, "MatchesRules: Adding source %ls : %ls", *CSRCType, *ExpandedValue)
347 Объявляет — TArray<FDPMatchingIfCondition> Expression = rule.IfConditions;
348 Если (Expression.Num() == 0)
350   Вызывает UE_LOGF(LogInit, Verbose, "MatchesRules: %ls = true (no rules specified)", *RuleName)
351   Возвращает true
355 Цикл — for (int i = 0; i < Expression.Num(); i++)
358   Если (i + 1 < Expression.Num() && (!Expression[i].Arg1.IsEmpty() || Expression[i].Operator == TEXT(")")))
360     Если (!Expression[i + 1].Arg1.IsEmpty() || Expression[i + 1].Operator == TEXT("("))
362       Объявляет — FDPMatchingIfCondition ImplicitAnd;
363       Записывает в ImplicitAnd.Operator значение TEXT("AND")
364       Вызывает Expression.Insert(ImplicitAnd, i + 1)
365       Операция — i++
370 Объявляет — FString Line;
371 Цикл — for (int i = 0; i < Expression.Num(); i++)
373   Если (!(Expression[i].Arg1.IsEmpty()))
375     Обновляет Line операцией += с FString::Printf(TEXT("(%s %s %s)"), *Expression[i].Arg1, *Expression[i].Operator.ToString(), *Expression[i].Arg2)
377   Иначе
379     Обновляет Line операцией += с FString::Printf(TEXT(" %s "), *Expression[i].Operator.ToString())
382 Вызывает UE_LOGF(LogInit, Verbose, "MatchesRules: rule %ls : %ls", *RuleName, *Line)
384 Операция — struct FExpressionItem { FExpressionItem(FString InValue, bool bInOperator) : Value(InValue), bOperator(bInOperator) {} FString Value; bool bOperator; }
391 Объявляет — TArray<FExpressionItem> RPNOutput;
392 Объявляет — TArray<FString> Operators;
394 Объявляет — auto PushOperand = [&RPNOutput](FString InValue) { RPNOutput.Push(FExpressionItem(InValue, false)); };
395 Объявляет — auto PushOperator = [&RPNOutput](FString InValue) { RPNOutput.Push(FExpressionItem(InValue, true)); };
400 Перебор — for (const FDPMatchingIfCondition& element : Expression)
402   Если (!element.Arg1.IsEmpty())
404     Вызывает PushOperand(element.Arg1)
405     Вызывает PushOperand(element.Arg2)
407     Если (!element.Operator.IsNone())
409       Вызывает PushOperator(element.Operator.ToString())
412   Иначе
412     Если (!element.Operator.IsNone())
414       Если (element.Operator == FName(")"))
416         Цикл с условием — while (Operators.Num())
418           Объявляет — FString PoppedOperator = Operators.Pop();
419           Если (PoppedOperator != FString("("))
421             Вызывает PushOperator(PoppedOperator)
423           Иначе
425             Выходит из ближайшего цикла или switch — break;
429       Иначе
431         Вызывает Operators.Push(element.Operator.ToString())
435 Цикл с условием — while (Operators.Num())
437   Объявляет — FString PoppedOperator = Operators.Pop();
438   Если (PoppedOperator == FString("(") || PoppedOperator == FString(")"))
440     Вызывает Errors->Logf(TEXT("MatchesRules: rule %s failed due to mismatching parenthesis! %s"), *RuleName, *PoppedOperator)
441     Возвращает false
443   Вызывает PushOperator(PoppedOperator)
446 Объявляет — FRuleMatchRunner MatchMe(RuleProperties, Errors);
447 Объявляет — TArray<FExpressionItem> ExpressionStack;
448 Цикл — for (int i = 0; i < RPNOutput.Num(); i++)
450   Если (!RPNOutput[i].bOperator)
452     Вызывает ExpressionStack.Push(RPNOutput[i])
454   Иначе
456     Объявляет — FExpressionItem B = ExpressionStack.Pop();
457     Объявляет — FExpressionItem A = ExpressionStack.Pop();
458     Объявляет — FRuleMatchRunner::FDeviceProfileMatchCriterion crit;
459     Записывает в crit.Operator значение FName(RPNOutput[i].Value)
462     Объявляет — FString ErrorStr;
463     Если (!RuleProperties.ExpandVariables(DPSelectorModule, A.Value, crit.Arg1, ErrorStr))
465       Вызывает Errors->Logf(TEXT("rule %s failed to expand Arg1, %s"), *RuleName, *ErrorStr)
466       Записывает в crit.Arg1 значение TEXT("[UnknownArg1Variable]")
468     Если (!RuleProperties.ExpandVariables(DPSelectorModule, B.Value, crit.Arg2, ErrorStr))
470       Вызывает Errors->Logf(TEXT("rule %s failed to expand Arg2, %s"), *RuleName, *ErrorStr)
471       Записывает в crit.Arg2 значение TEXT("[UnknownArg2Variable]")
474     Объявляет — bool bResult = MatchMe.ProcessRule(DPSelectorModule, crit, RuleName);
475     Объявляет — FExpressionItem C(bResult ? TEXT("true") : TEXT("false"), false);
476     Вызывает ExpressionStack.Push(C)
478     Вызывает UE_LOGF(LogInit, Verbose, "MatchesRules: rule %ls evaluating {%ls %ls %ls} = {%ls %ls %ls} = %ls", *RuleName, *A.Value, *RPNOutput[i].Value, *B.Value, *crit.Arg1, *RPNOutput[i].Value, *crit.Arg2, *C.Value)
481 Объявляет — FExpressionItem Result = ExpressionStack.Pop();
482 Вызывает UE_LOGF(LogInit, Log, "MatchesRules: rule %ls = %ls", *RuleName, *Result.Value)
484 Объявляет — const bool bMatched = Result.Value == TEXT("true");
485 Объявляет — const FDPMatchingRulestructBase* Next = bMatched ? rule.GetOnTrue() : rule.GetOnFalse();
487 Объявляет — bool bSuccess = true;
488 Если (Next)
491   Объявляет — static const FString NoName("<unnamed>");
492   Объявляет — const FString NewRuleName = RuleName + TEXT("::")+(Next->RuleName.IsEmpty() ? NoName : Next->RuleName);
494   Записывает в bSuccess значение EvaluateMatch(DPSelectorModule, NewRuleName, *Next, RuleProperties, SelectedFragmentsOUT, Errors)
497 Возвращает bSuccess
```

<a id="sym-1325346"></a>

## EvaluateMatch::FExpressionItem::FExpressionItem

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 386 · function

```
EvaluateMatch::FExpressionItem::FExpressionItem(FString InValue,bool bInOperator)
```

AST · строки 386–386

```
386 Инициализирует — : Value(InValue), bOperator(bInOperator)
386 Пустое тело функции.
```

<a id="sym-1325347"></a>

## EvaluateMatch::__anon0a287ce70102

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 394 · function

```
EvaluateMatch::__anon0a287ce70102(FString InValue)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [&RPNOutput]
394 Вызывает RPNOutput.Push(FExpressionItem(InValue, false))
```

<a id="sym-1325348"></a>

## EvaluateMatch::__anon0a287ce70202

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 396 · function

```
EvaluateMatch::__anon0a287ce70202(FString InValue)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [&RPNOutput]
397 Вызывает RPNOutput.Push(FExpressionItem(InValue, true))
```

<a id="sym-1325349"></a>

## FragmentStringToFragmentProperties

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 502 · function

```
TArray<FSelectedFragmentProperties> FragmentStringToFragmentProperties(const FString & FragmentString)
```

AST · строки 502–531

```
504 Объявляет — TArray<FSelectedFragmentProperties> FragmentPropertiesList;
505 Объявляет — TArray<FString> AppendedFragments;
506 Вызывает FragmentString.ParseIntoArray(AppendedFragments, TEXT(","), true)
507 Перебор — for (const FString& Fragment : AppendedFragments)
509   Объявляет — FSelectedFragmentProperties FragmentProperties;
510   Объявляет — int32 TagDeclStart = Fragment.Find(TEXT("["));
511   Если (TagDeclStart >= 0)
513     Объявляет — int32 TagDeclEnd = Fragment.Find(TEXT("]"));
514     Если (TagDeclEnd > TagDeclStart)
516       Объявляет — FName Tag(Fragment.Mid(TagDeclStart + 1, (TagDeclEnd - TagDeclStart)-1));
517       Записывает в FragmentProperties.Tag значение Tag
518       Записывает в FragmentProperties.bEnabled значение false
519       Записывает в FragmentProperties.Fragment значение Fragment.RightChop(TagDeclEnd + 1)
520       Вызывает FragmentPropertiesList.Emplace(MoveTemp(FragmentProperties))
523   Иначе
525     Записывает в FragmentProperties.Fragment значение Fragment
526     Записывает в FragmentProperties.bEnabled значение true
527     Вызывает FragmentPropertiesList.Emplace(MoveTemp(FragmentProperties))
530 Возвращает FragmentPropertiesList
```

<a id="sym-1325350"></a>

## UDeviceProfileManager::FragmentPropertyArrayToFragmentString

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 533 · function

```
const FString UDeviceProfileManager::FragmentPropertyArrayToFragmentString(const TArray<FSelectedFragmentProperties> & FragmentProperties,bool bEnabledOnly,bool bIncludeTags,bool bAlphaSort)
```

AST · строки 533–562

```
535 Объявляет — FString MatchedFragmentString;
536 Если (!FragmentProperties.IsEmpty())
538   Объявляет — TArray<FString> FragmentNames;
539   Перебор — for (const FSelectedFragmentProperties& FragmentProperty : FragmentProperties)
541     Если (bEnabledOnly == false || FragmentProperty.bEnabled)
543       Объявляет — FString FragmentName;
544       Если (bIncludeTags && FragmentProperty.Tag != NAME_None)
546         Записывает в FragmentName значение TEXT("[") + FragmentProperty.Tag.ToString() + TEXT("]")
548       Вызывает FragmentNames.Add(FragmentProperty.Fragment)
551   Если (bAlphaSort)
553     Вызывает FragmentNames.Sort()
556   Перебор — for (FString& Name : FragmentNames)
558     Обновляет MatchedFragmentString операцией += с MatchedFragmentString.IsEmpty() ? Name : TEXT(",") + Name
561 Возвращает MatchedFragmentString
```

<a id="sym-1325351"></a>

## FDeviceProfileMatchingErrorContext::FDeviceProfileMatchingErrorContext

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 570 · function

```
FDeviceProfileMatchingErrorContext::FDeviceProfileMatchingErrorContext()
```

AST · строки 570–573

```
571 Инициализирует — : FOutputDevice() , NumErrors(0)
573 Пустое тело функции.
```

<a id="sym-1325352"></a>

## FDeviceProfileMatchingErrorContext::Serialize

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 575 · function

```
void FDeviceProfileMatchingErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 575–579

```
577 Вызывает UE_LOGF(LogInit, Error, "DeviceProfileMatching: Error while parsing Matching Rules (%ls) : %ls", *Stage, V)
578 Операция — NumErrors++
```

<a id="sym-1325353"></a>

## GetMatchedRulesArray

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 583 · function

```
TArray<FString> GetMatchedRulesArray(const FString & ParentDP,FConfigCacheIni * ConfigSystem)
```

AST · строки 583–592

```
585 Объявляет — FString SectionSuffix = *FString::Printf(TEXT(" %s"), *UDeviceProfile::StaticClass()->GetName());
586 Объявляет — FString CurrentSectionName = ParentDP + SectionSuffix;
587 Объявляет — FString ArrayName("MatchingRules");
588 Объявляет — TArray<FString> MatchingRulesArray;
589 Вызывает ConfigSystem->GetArray(*CurrentSectionName, *ArrayName, MatchingRulesArray, GDeviceProfilesIni)
591 Возвращает MatchingRulesArray
```

<a id="sym-1325354"></a>

## DPHasMatchingRules

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 594 · function

```
bool DPHasMatchingRules(const FString & ParentDP,FConfigCacheIni * ConfigSystem)
```

AST · строки 594–597

```
596 Возвращает GetMatchedRulesArray(ParentDP, ConfigSystem).Num() > 0
```

<a id="sym-1325355"></a>

## ParseToRuleStruct

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 599 · function

```
FDPMatchingRulestruct ParseToRuleStruct(const FString & RuleText,FDeviceProfileMatchingErrorContext & DPMatchingErrorOutput)
```

AST · строки 599–604

```
601 Объявляет — FDPMatchingRulestruct RuleStruct;
602 Вызывает FDPMatchingRulestruct::StaticStruct()->ImportText(*RuleText, &RuleStruct, nullptr, EPropertyPortFlags::PPF_None, &DPMatchingErrorOutput, FDPMatchingRulestruct::StaticStruct()->GetName(), true)
603 Возвращает RuleStruct
```

<a id="sym-1325356"></a>

## LoadAndProcessMatchingRulesFromConfig

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 606 · function

```
FString LoadAndProcessMatchingRulesFromConfig(const FString & ParentDP,IDeviceProfileSelectorModule * DPSelector,FConfigCacheIni * ConfigSystem)
```

AST · строки 606–635

```
608 Объявляет — const TArray<FString> MatchingRulesArray = GetMatchedRulesArray(ParentDP, ConfigSystem);
610 Объявляет — FRulePropertiesContainer RuleProperties;
611 Объявляет — FString SelectedFragments;
612 Объявляет — FDeviceProfileMatchingErrorContext DPMatchingErrorOutput;
613 Объявляет — int Count = 0;
614 Перебор — for(const FString& RuleText : MatchingRulesArray)
616   Записывает в DPMatchingErrorOutput.Stage значение FString::Printf(TEXT("%s rule #%d"), *ParentDP, Count)
617   Операция — Count++
618   Объявляет — FDPMatchingRulestruct RuleStruct = ParseToRuleStruct(RuleText, DPMatchingErrorOutput);
619   Объявляет — static const FString NoName("<unnamed>");
620   Объявляет — const FString& RuleName = RuleStruct.RuleName.IsEmpty() ? NoName : RuleStruct.RuleName;
621   Вызывает EvaluateMatch(DPSelector, RuleName, RuleStruct, RuleProperties, SelectedFragments, &DPMatchingErrorOutput)
623 Если (IsRunningCookCommandlet())
625   Вызывает UE_CLOGF(DPMatchingErrorOutput.NumErrors > 0, LogInit, Warning, "DeviceProfileMatching: %d Warnings(s) encountered while processing MatchedRules for %ls", DPMatchingErrorOutput.NumErrors, *ParentDP)
627 Иначе
629   Вызывает UE_CLOGF(DPMatchingErrorOutput.NumErrors > 0, LogInit, Error, "DeviceProfileMatching: %d Error(s) encountered while processing MatchedRules for %ls", DPMatchingErrorOutput.NumErrors, *ParentDP)
632 Вызывает FGenericCrashContext::SetEngineData(TEXT("MatchingDPStatus"), ParentDP + (DPMatchingErrorOutput.NumErrors > 0 ? TEXT("Error") : TEXT("No errors")))
634 Возвращает SelectedFragments
```

<a id="sym-1325357"></a>

## RemoveAllWhiteSpace

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 637 · function

```
FString RemoveAllWhiteSpace(const FString & StringIN)
```

AST · строки 637–649

```
639 Объявляет — FString Ret;
640 Вызывает Ret.Reserve(StringIN.Len())
641 Перебор — for (TCHAR Character : StringIN)
643   Если (!FChar::IsWhitespace(Character))
645     Обновляет Ret операцией += с Character
648 Возвращает Ret
```

<a id="sym-1325358"></a>

## FindAllReferencedMatchedFragments

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 651 · function

```
void FindAllReferencedMatchedFragments(FString & AllAppendableFragments,const FDPMatchingRulestructBase * RuleStruct,FDeviceProfileMatchingErrorContext & DPMatchingErrorOutput)
```

AST · строки 651–664

```
653 Если (!RuleStruct)
654   Завершает вызов без значения
656 Вызывает FindAllReferencedMatchedFragments(AllAppendableFragments, RuleStruct->GetOnTrue(), DPMatchingErrorOutput)
657 Вызывает FindAllReferencedMatchedFragments(AllAppendableFragments, RuleStruct->GetOnFalse(), DPMatchingErrorOutput)
659 Если (!AllAppendableFragments.IsEmpty() && !RuleStruct->AppendFragments.IsEmpty())
661   Обновляет AllAppendableFragments операцией += с TEXT(",")
663 Обновляет AllAppendableFragments операцией += с RuleStruct->AppendFragments
```

<a id="sym-1325359"></a>

## UDeviceProfileManager::FindAllReferencedFragmentsFromMatchedRules

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 666 · function

```
TArray<FString> UDeviceProfileManager::FindAllReferencedFragmentsFromMatchedRules(const FString & ParentDP,FConfigCacheIni * ConfigSystem)
```

AST · строки 666–693

```
668 Объявляет — TArray<FString> MatchingRulesArray = GetMatchedRulesArray(ParentDP, ConfigSystem);
670 Объявляет — FDeviceProfileMatchingErrorContext DPMatchingErrorOutput;
671 Объявляет — int Count = 0;
672 Объявляет — FString AllAppendableFragments;
673 Перебор — for (const FString& RuleText : MatchingRulesArray)
675   Записывает в DPMatchingErrorOutput.Stage значение FString::Printf(TEXT("%s rule #%d"), *ParentDP, Count++)
676   Объявляет — FDPMatchingRulestruct RuleStruct = ParseToRuleStruct(RuleText, DPMatchingErrorOutput);
677   Объявляет — static const FString NoName("<unnamed>");
678   Вызывает FindAllReferencedMatchedFragments(AllAppendableFragments, &RuleStruct, DPMatchingErrorOutput)
680 Вызывает UE_CLOGF(DPMatchingErrorOutput.NumErrors > 0, LogInit, Error, "DeviceProfileMatching: %d Error(s) encountered while processing FindAllReferencedFragments for %ls", DPMatchingErrorOutput.NumErrors, *ParentDP)
682 Записывает в AllAppendableFragments значение RemoveAllWhiteSpace(AllAppendableFragments)
683 Объявляет — TArray<FSelectedFragmentProperties> AllFragmentsSeen = FragmentStringToFragmentProperties(AllAppendableFragments);
684 Объявляет — TArray<FString> UniqueMatchedFragments;
687 Перебор — for (const FSelectedFragmentProperties& FragmentProperties : AllFragmentsSeen)
689   Вызывает UniqueMatchedFragments.AddUnique(FragmentProperties.Fragment)
692 Возвращает UniqueMatchedFragments
```

<a id="sym-1325360"></a>

## UDeviceProfileManager::FindMatchingFragments

Source/Runtime/Engine/Private/DeviceProfiles/DeviceProfileMatching.cpp, строка 695 · function

```
TArray<FSelectedFragmentProperties> UDeviceProfileManager::FindMatchingFragments(const FString & ParentDP,FConfigCacheIni * ConfigSystem)
```

AST с фрагментами · строки 695–734

```
697 Объявляет — FString SelectedFragments;
698 Ветка препроцессора — #if !UE_BUILD_SHIPPING
700   Объявляет — FString DPFragmentString;
701   Если (FParse::Value(FCommandLine::Get(), TEXT("DPFragments="), DPFragmentString, false))
703     Записывает в SelectedFragments значение DPFragmentString
705   Фрагмент с неоднозначным синтаксисом — else
708 Объявляет — IDeviceProfileSelectorModule* PreviewDPSelector = nullptr;
709 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG && WITH_EDITOR
710   Если (ConfigSystem != GConfig)
712     Записывает в PreviewDPSelector значение GetPreviewDeviceProfileSelectorModule(ConfigSystem)
714     Вызывает UE_CLOGF(!PreviewDPSelector && DPHasMatchingRules(ParentDP, ConfigSystem), LogInit, Warning, "Preview DP %ls contains fragment matching rules, but no preview profile selector was found. The selected fragments for %ls will likely not match the behavior of the intended preview device.", *ParentDP, *ParentDP)
717 Объявляет — IDeviceProfileSelectorModule* DPSelector = PreviewDPSelector ? PreviewDPSelector : GetDeviceProfileSelectorModule();
718 Записывает в SelectedFragments значение LoadAndProcessMatchingRulesFromConfig(ParentDP, DPSelector, ConfigSystem)
721 Записывает в SelectedFragments значение RemoveAllWhiteSpace(SelectedFragments)
723 Вызывает UE_CLOGF(!SelectedFragments.IsEmpty(), LogInit, Log, "MatchesRules:Fragment string %ls", *SelectedFragments)
724 Объявляет — TArray<FSelectedFragmentProperties> MatchedFragments = FragmentStringToFragmentProperties(SelectedFragments);
726 Вызывает UE_CLOGF(MatchedFragments.Num()>0, LogInit, Log, "MatchesRules: MatchedFragments:")
727 Перебор — for (FSelectedFragmentProperties& MatchedFrag : MatchedFragments)
729   Вызывает UE_CLOGF(MatchedFrag.Tag == NAME_None, LogInit, Log, "MatchesRules: %ls, enabled %d", *MatchedFrag.Fragment, MatchedFrag.bEnabled)
730   Вызывает UE_CLOGF(MatchedFrag.Tag != NAME_None, LogInit, Log, "MatchesRules: %ls=%ls, enabled %d", *MatchedFrag.Tag.ToString(), *MatchedFrag.Fragment, MatchedFrag.bEnabled)
733 Возвращает MatchedFragments
```

<a id="sym-1325361"></a>

## operator ==

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 8 · function

```
bool operator ==(const FDialogueContext & LHS,const FDialogueContext & RHS)
```

AST · строки 8–12

```
10 Возвращает LHS.Speaker == RHS.Speaker && LHS.Targets == RHS.Targets
```

<a id="sym-1325362"></a>

## operator !=

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 14 · function

```
bool operator !=(const FDialogueContext & LHS,const FDialogueContext & RHS)
```

AST · строки 14–18

```
16 Возвращает LHS.Speaker != RHS.Speaker || LHS.Targets != RHS.Targets
```

<a id="sym-1325363"></a>

## FDialogueContext::FDialogueContext

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 20 · function

```
FDialogueContext::FDialogueContext()
```

AST · строки 20–24

```
21 Инициализирует — : Speaker(nullptr)
23 Вызывает Targets.AddZeroed()
```

<a id="sym-1325364"></a>

## FDialogueContext::GetContextHash

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 26 · function

```
FString FDialogueContext::GetContextHash() const
```

AST · строки 26–54

```
28 Объявляет — uint32 SpeakerHash = 0;
29 Если (Speaker)
31   Записывает в SpeakerHash значение FCrc::MemCrc32(&Speaker->LocalizationGUID, sizeof(FGuid), SpeakerHash)
34 Объявляет — TArray<FGuid> UniqueSortedTargetGUIDs;
35 Перебор — for (const UDialogueVoice* Target : Targets)
37   Если (Target)
39     Вызывает UniqueSortedTargetGUIDs.AddUnique(Target->LocalizationGUID)
42 Вызывает UniqueSortedTargetGUIDs.Sort([](const FGuid& One, const FGuid& Two) -> bool { return One.ToString() < Two.ToString(); })
47 Объявляет — uint32 TargetHash = 0;
48 Перебор — for (const FGuid& TargetGUID : UniqueSortedTargetGUIDs)
50   Записывает в TargetHash значение FCrc::MemCrc32(&TargetGUID, sizeof(FGuid), TargetHash)
53 Возвращает FString::Printf(TEXT("%08X%08X"), SpeakerHash, TargetHash)
```

<a id="sym-1325365"></a>

## FDialogueContext::GetContextHash::__anondea9f3370102

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 43 · function

```
bool FDialogueContext::GetContextHash::__anondea9f3370102(const FGuid& One, const FGuid& Two)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает One.ToString() < Two.ToString()
```

<a id="sym-1325366"></a>

## FDialogueWaveParameter::FDialogueWaveParameter

Source/Runtime/Engine/Private/DialogueTypes.cpp, строка 56 · function

```
FDialogueWaveParameter::FDialogueWaveParameter()
```

AST · строки 56–60

```
57 Инициализирует — : DialogueWave(nullptr)
58 Пустое тело функции.
```

<a id="sym-1325367"></a>

## UDialogueVoice::UDialogueVoice

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 10 · function

```
UDialogueVoice::UDialogueVoice(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer) , LocalizationGUID( IsTemplate() ? FGuid() : FGuid::NewGuid() )
13 Пустое тело функции.
```

<a id="sym-1325368"></a>

## UDialogueVoice::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 17 · function

```
bool UDialogueVoice::IsReadyForFinishDestroy()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-1325369"></a>

## UDialogueVoice::GetExporterName

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 22 · function

```
FName UDialogueVoice::GetExporterName()
```

AST · строки 22–25

```
24 Возвращает NAME_None
```

<a id="sym-1325370"></a>

## UDialogueVoice::GetDesc

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 27 · function

```
FString UDialogueVoice::GetDesc()
```

AST · строки 27–44

```
29 Объявляет — FString SummaryString;
31 Объявляет — FByteProperty* GenderProperty = CastFieldChecked<FByteProperty>(FindFieldChecked<FProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(UDialogueVoice, Gender)));
32 Обновляет SummaryString операцией += с GenderProperty->Enum->GetDisplayNameTextByValue(Gender).ToString()
34 Если ( Plurality != EGrammaticalNumber::Singular )
36   Объявляет — FByteProperty* PluralityProperty = CastFieldChecked<FByteProperty>( FindFieldChecked<FProperty>( GetClass(), GET_MEMBER_NAME_CHECKED(UDialogueVoice, Plurality)) );
38   Обновляет SummaryString операцией += с ", "
39   Обновляет SummaryString операцией += с PluralityProperty->Enum->GetDisplayNameTextByValue(Plurality).ToString()
43 Возвращает FString::Printf( TEXT( "%s (%s)" ), *( GetName() ), *(SummaryString) )
```

<a id="sym-1325371"></a>

## UDialogueVoice::GetAssetRegistryTags

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 46 · function

```
void UDialogueVoice::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 46–51

```
48 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
49 Вызывает Super::GetAssetRegistryTags(OutTags)
50 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1325372"></a>

## UDialogueVoice::GetAssetRegistryTags

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 53 · function

```
void UDialogueVoice::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Передаёт управление Super::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1325373"></a>

## UDialogueVoice::PostDuplicate

Source/Runtime/Engine/Private/DialogueVoice.cpp, строка 58 · function

```
void UDialogueVoice::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 58–65

```
60 Вызывает Super::PostDuplicate(bDuplicateForPIE)
61 Если ( !bDuplicateForPIE )
63   Записывает в LocalizationGUID значение FGuid::NewGuid()
```

<a id="sym-1325374"></a>

## __anonb16d03350111::FDialogueHelper::ProcessDialogueWave

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 52 · prototype

```
bool __anonb16d03350111::FDialogueHelper::ProcessDialogueWave(const UDialogueWave * DialogueWave)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325381)

<a id="sym-1325375"></a>

## __anonb16d03350111::FDialogueHelper::GetContextSpecificVariations

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 53 · function

```
const TArray<FTextSourceSiteContext> & __anonb16d03350111::FDialogueHelper::GetContextSpecificVariations() const
```

Границы Ctags · строки 53–53

```
53 Возвращает ContextSpecificVariations
```

<a id="sym-1325376"></a>

## __anonb16d03350111::FDialogueHelper::SetMetaDataFromContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 55 · prototype

```
void __anonb16d03350111::FDialogueHelper::SetMetaDataFromContext(const UDialogueWave * DialogueWave,const FDialogueContextMapping & ContextMapping,FLocMetadataObject & OutInfoMetaData,FLocMetadataObject & OutKeyMetaData)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325382)

<a id="sym-1325377"></a>

## __anonb16d03350111::FDialogueHelper::GetVoicesMetadata

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 58 · prototype

```
TSharedPtr<FLocMetadataValue> __anonb16d03350111::FDialogueHelper::GetVoicesMetadata(const FString & SpeakerName,const TArray<FString> & TargetNames,bool bCompact=true)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325383)

<a id="sym-1325378"></a>

## __anonb16d03350111::FDialogueHelper::GetDialogueVoiceName

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 59 · prototype

```
FString __anonb16d03350111::FDialogueHelper::GetDialogueVoiceName(const UDialogueVoice * DialogueVoice)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325384)

<a id="sym-1325379"></a>

## __anonb16d03350111::FDialogueHelper::GetGrammaticalGenderString

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 60 · prototype

```
FString __anonb16d03350111::FDialogueHelper::GetGrammaticalGenderString(const EGrammaticalGender::Type Gender)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325385)

<a id="sym-1325380"></a>

## __anonb16d03350111::FDialogueHelper::GetGrammaticalNumberString

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 61 · prototype

```
FString __anonb16d03350111::FDialogueHelper::GetGrammaticalNumberString(const EGrammaticalNumber::Type Plurality)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325386)

<a id="sym-1325381"></a>

## __anonb16d03350111::FDialogueHelper::ProcessDialogueWave

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 68 · function

```
bool __anonb16d03350111::FDialogueHelper::ProcessDialogueWave(const UDialogueWave * DialogueWave)
```

AST · строки 68–97

```
70 Если (!DialogueWave)
72   Возвращает false
75 Объявляет — const FString SourceLocation = DialogueWave->GetPathName();
77 Перебор — for (const FDialogueContextMapping& ContextMapping : DialogueWave->ContextMappings)
79   Объявляет — const FDialogueContext& DialogueContext = ContextMapping.Context;
82   Если (!DialogueContext.Speaker)
84     Переходит к следующей итерации — continue;
87   Объявляет — FTextSourceSiteContext& Context = ContextSpecificVariations.AddDefaulted_GetRef();
90   Записывает в Context.KeyName значение DialogueWave->GetContextLocalizationKey(ContextMapping)
91   Записывает в Context.SiteDescription значение SourceLocation
92   Записывает в Context.IsOptional значение false
93   Вызывает SetMetaDataFromContext(DialogueWave, ContextMapping, Context.InfoMetaData, Context.KeyMetaData)
96 Возвращает true
```

<a id="sym-1325382"></a>

## __anonb16d03350111::FDialogueHelper::SetMetaDataFromContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 99 · function

```
void __anonb16d03350111::FDialogueHelper::SetMetaDataFromContext(const UDialogueWave * DialogueWave,const FDialogueContextMapping & ContextMapping,FLocMetadataObject & OutInfoMetaData,FLocMetadataObject & OutKeyMetaData)
```

AST · строки 99–221

```
101 Объявляет — const FDialogueContext& DialogueContext = ContextMapping.Context;
102 Объявляет — const UDialogueVoice* SpeakerDialogueVoice = DialogueContext.Speaker;
104 Вызывает check(SpeakerDialogueVoice)
107 Объявляет — const FString SpeakerDisplayName = GetDialogueVoiceName(SpeakerDialogueVoice);
108 Объявляет — const FString SpeakerGender = GetGrammaticalGenderString(SpeakerDialogueVoice->Gender);
109 Объявляет — const FString SpeakerPlurality = GetGrammaticalNumberString(SpeakerDialogueVoice->Plurality);
110 Объявляет — const FString SpeakerGuid = SpeakerDialogueVoice->LocalizationGUID.ToString();
112 Объявляет — TOptional<EGrammaticalGender::Type> AccumulatedTargetGender;
113 Объявляет — TOptional<EGrammaticalNumber::Type> AccumulatedTargetPlurality;
115 Объявляет — TArray<FString> TargetGuidsList;
116 Объявляет — TArray<FString> TargetDisplayNameList;
119 Перебор — for (const UDialogueVoice* TargetDialogueVoice : DialogueContext.Targets)
121   Если (TargetDialogueVoice)
123     Объявляет — const FString TargetDisplayName = GetDialogueVoiceName(TargetDialogueVoice);
124     Объявляет — const FString TargetGender = GetGrammaticalGenderString(TargetDialogueVoice->Gender);
125     Объявляет — const FString TargetPlurality = GetGrammaticalNumberString(TargetDialogueVoice->Plurality);
126     Объявляет — const FString TargetGuid = TargetDialogueVoice->LocalizationGUID.ToString();
128     Вызывает TargetDisplayNameList.AddUnique(TargetDisplayName)
129     Вызывает TargetGuidsList.AddUnique(TargetGuid)
131     Если (!AccumulatedTargetGender.IsSet())
133       Записывает в AccumulatedTargetGender значение TargetDialogueVoice->Gender
135     Иначе
135       Если (AccumulatedTargetGender.GetValue() != TargetDialogueVoice->Gender)
137         Записывает в AccumulatedTargetGender значение EGrammaticalGender::Mixed
140     Если (!AccumulatedTargetPlurality.IsSet())
142       Записывает в AccumulatedTargetPlurality значение TargetDialogueVoice->Plurality
144     Иначе
144       Если (AccumulatedTargetPlurality.GetValue() == EGrammaticalNumber::Singular)
146         Записывает в AccumulatedTargetPlurality значение EGrammaticalNumber::Plural
151 Объявляет — const FString FinalTargetGender = AccumulatedTargetGender.IsSet() ? GetGrammaticalGenderString(AccumulatedTargetGender.GetValue()) : TEXT("");
152 Объявляет — const FString FinalTargetPlurality = AccumulatedTargetPlurality.IsSet() ? GetGrammaticalNumberString(AccumulatedTargetPlurality.GetValue()) : TEXT("");
156 Если (!SpeakerGender.IsEmpty())
158   Вызывает OutKeyMetaData.SetStringField(FDialogueConstants::PropertyName_GrammaticalGender, SpeakerGender)
161 Если (!SpeakerPlurality.IsEmpty())
163   Вызывает OutKeyMetaData.SetStringField(FDialogueConstants::PropertyName_GrammaticalPlurality, SpeakerPlurality)
166 Если (!SpeakerGuid.IsEmpty())
168   Вызывает OutKeyMetaData.SetStringField(FDialogueConstants::PropertyName_Speaker, SpeakerGuid)
171 Если (!FinalTargetGender.IsEmpty())
173   Вызывает OutKeyMetaData.SetStringField(FDialogueConstants::PropertyName_TargetGrammaticalGender, FinalTargetGender)
176 Если (!FinalTargetPlurality.IsEmpty())
178   Вызывает OutKeyMetaData.SetStringField(FDialogueConstants::PropertyName_TargetGrammaticalNumber, FinalTargetPlurality)
182 Объявляет — TArray<TSharedPtr<FLocMetadataValue>> TargetGuidsMetadata;
183 Перебор — for (const FString& TargetGuid : TargetGuidsList)
185   Вызывает TargetGuidsMetadata.Add(MakeShareable(new FLocMetadataValueString(TargetGuid)))
188 Если (TargetGuidsMetadata.Num() > 0)
190   Вызывает OutKeyMetaData.SetArrayField(FDialogueConstants::PropertyName_Targets, TargetGuidsMetadata)
199 Объявляет — TSharedPtr<FLocMetadataValue> VoicesMetadata = GetVoicesMetadata(SpeakerDisplayName, TargetDisplayNameList);
200 Если (VoicesMetadata.IsValid())
202   Вызывает OutInfoMetaData.SetField(FDialogueConstants::PropertyName_DialogueContext, VoicesMetadata)
206 Если (!DialogueWave->VoiceActorDirection.IsEmpty())
208   Вызывает OutInfoMetaData.SetStringField(FDialogueConstants::PropertyName_VoiceActorDirection, DialogueWave->VoiceActorDirection)
212 Объявляет — const FString AudioFile = DialogueWave->GetContextRecordedAudioFilename(ContextMapping);
213 Если (!AudioFile.IsEmpty())
215   Вызывает OutInfoMetaData.SetStringField(FDialogueConstants::PropertyName_AudioFile, AudioFile)
```

<a id="sym-1325383"></a>

## __anonb16d03350111::FDialogueHelper::GetVoicesMetadata

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 223 · function

```
TSharedPtr<FLocMetadataValue> __anonb16d03350111::FDialogueHelper::GetVoicesMetadata(const FString & SpeakerName,const TArray<FString> & TargetNames,bool bCompact)
```

AST · строки 223–282

```
251 Объявляет — TSharedPtr<FLocMetadataValue> Result;
252 Если (bCompact)
254   Объявляет — TArray<FString> SortedTargetNames = TargetNames;
255   Вызывает SortedTargetNames.Sort()
256   Объявляет — FString TargetNamesString;
257   Перебор — for (const FString& StrEntry : SortedTargetNames)
259     Если (TargetNamesString.Len())
261       Обновляет TargetNamesString операцией += с TEXT(",")
263     Обновляет TargetNamesString операцией += с StrEntry
265   Записывает в Result значение MakeShareable(new FLocMetadataValueString(FString::Printf(TEXT("%s -> %s"), *SpeakerName, *TargetNamesString)))
267 Иначе
269   Объявляет — TArray<TSharedPtr<FLocMetadataValue>> TargetNamesMetadataList;
270   Перебор — for (const FString& StrEntry : TargetNames)
272     Вызывает TargetNamesMetadataList.Add(MakeShareable(new FLocMetadataValueString(StrEntry)))
275   Объявляет — TSharedPtr<FLocMetadataObject> MetadataObj = MakeShareable(new FLocMetadataObject());
276   Вызывает MetadataObj->SetStringField(FDialogueConstants::PropertyName_Speaker, SpeakerName)
277   Вызывает MetadataObj->SetArrayField(FDialogueConstants::PropertyName_Targets, TargetNamesMetadataList)
279   Записывает в Result значение MakeShareable(new FLocMetadataValueObject(MetadataObj.ToSharedRef()))
281 Возвращает Result
```

<a id="sym-1325384"></a>

## __anonb16d03350111::FDialogueHelper::GetDialogueVoiceName

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 284 · function

```
FString __anonb16d03350111::FDialogueHelper::GetDialogueVoiceName(const UDialogueVoice * DialogueVoice)
```

Возвращает результат DialogueVoice->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает DialogueVoice->GetName()
```

<a id="sym-1325385"></a>

## __anonb16d03350111::FDialogueHelper::GetGrammaticalGenderString

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 289 · function

```
FString __anonb16d03350111::FDialogueHelper::GetGrammaticalGenderString(const EGrammaticalGender::Type Gender)
```

AST · строки 289–304

```
291 Выбор ветви — switch (Gender)
293   Ветка EGrammaticalGender::Neuter
294     Возвращает TEXT("Neuter")
295   Ветка EGrammaticalGender::Masculine
296     Возвращает TEXT("Masculine")
297   Ветка EGrammaticalGender::Feminine
298     Возвращает TEXT("Feminine")
299   Ветка EGrammaticalGender::Mixed
300     Возвращает TEXT("Mixed")
301   Ветка default
302     Возвращает FString()
```

<a id="sym-1325386"></a>

## __anonb16d03350111::FDialogueHelper::GetGrammaticalNumberString

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 306 · function

```
FString __anonb16d03350111::FDialogueHelper::GetGrammaticalNumberString(const EGrammaticalNumber::Type Plurality)
```

AST · строки 306–317

```
308 Выбор ветви — switch (Plurality)
310   Ветка EGrammaticalNumber::Singular
311     Возвращает TEXT("Singular")
312   Ветка EGrammaticalNumber::Plural
313     Возвращает TEXT("Plural")
314   Ветка default
315     Возвращает FString()
```

<a id="sym-1325387"></a>

## __anonb16d03350111::GatherDialogueWaveForLocalization

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 319 · function

```
void __anonb16d03350111::GatherDialogueWaveForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 319–391

```
321 Объявляет — const UDialogueWave* const DialogueWave = CastChecked<UDialogueWave>(Object);
323 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(DialogueWave, GatherTextFlags)
325 Объявляет — FDialogueHelper DialogueHelper;
326 Если (DialogueHelper.ProcessDialogueWave(DialogueWave))
328   Объявляет — auto FindOrAddDialogueTextData = [&PropertyLocalizationDataGatherer](const FString& InText, const FString& InNamespace) -> FGatherableTextData& { check(!InText.IsEmpty()); FTextSourceData SourceData; SourceData.SourceString = InText; auto& GatherableTextDataArray = PropertyLocalizationDataGatherer.GetGatherableTextDataArray(); FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData; }); if (!GatherableTextData) { GatherableTextData = &GatherableTextDataArray.AddDefaulted_GetRef(); GatherableTextData->NamespaceName = InNamespace; GatherableTextData->SourceData = SourceData; } return *GatherableTextData; };
353   Если (!DialogueWave->SpokenText.IsEmpty())
355     Объявляет — FGatherableTextData& GatherableTextData = FindOrAddDialogueTextData(DialogueWave->SpokenText, FDialogueConstants::DialogueNamespace);
357     Объявляет — const TArray<FTextSourceSiteContext>& Variations = DialogueHelper.GetContextSpecificVariations();
358     Перебор — for (const FTextSourceSiteContext& Variation : Variations)
360       Вызывает GatherableTextData.SourceSiteContexts.Add(Variation)
365   Если (DialogueWave->bOverride_SubtitleOverride && !DialogueWave->SubtitleOverride.IsEmpty())
367     Объявляет — FGatherableTextData& GatherableTextData = FindOrAddDialogueTextData(DialogueWave->SubtitleOverride, FDialogueConstants::DialogueNamespace);
369     Объявляет — const TArray<FTextSourceSiteContext>& Variations = DialogueHelper.GetContextSpecificVariations();
370     Перебор — for (const FTextSourceSiteContext& Variation : Variations)
372       Объявляет — FTextSourceSiteContext SubtitleVariation = Variation;
373       Обновляет SubtitleVariation.KeyName операцией += с FDialogueConstants::SubtitleKeySuffix
374       Вызывает SubtitleVariation.InfoMetaData.RemoveField(FDialogueConstants::PropertyName_AudioFile)
375       Вызывает GatherableTextData.SourceSiteContexts.Add(SubtitleVariation)
380   Если (!DialogueWave->VoiceActorDirection.IsEmpty())
382     Объявляет — FGatherableTextData& GatherableTextData = FindOrAddDialogueTextData(DialogueWave->VoiceActorDirection, FDialogueConstants::DialogueNotesNamespace);
384     Объявляет — FTextSourceSiteContext& SourceSiteContext = GatherableTextData.SourceSiteContexts.AddDefaulted_GetRef();
385     Записывает в SourceSiteContext.KeyName значение DialogueWave->LocalizationGUID.ToString() + FDialogueConstants::ActingDirectionKeySuffix
386     Записывает в SourceSiteContext.SiteDescription значение DialogueWave->GetPathName()
387     Записывает в SourceSiteContext.IsEditorOnly значение true
388     Записывает в SourceSiteContext.IsOptional значение false
```

<a id="sym-1325388"></a>

## __anonb16d03350111::GatherDialogueWaveForLocalization::__anonb16d03350202

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 329 · function

```
FGatherableTextData & __anonb16d03350111::GatherDialogueWaveForLocalization::__anonb16d03350202(const FString& InText, const FString& InNamespace)
```

Лямбда AST · строки 329–350

```
328 Захват лямбды — [&PropertyLocalizationDataGatherer]
330 Вызывает check(!InText.IsEmpty())
332 Объявляет — FTextSourceData SourceData;
333 Записывает в SourceData.SourceString значение InText
335 Объявляет — auto& GatherableTextDataArray = PropertyLocalizationDataGatherer.GetGatherableTextDataArray();
336 Объявляет — FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData; });
342 Если (!GatherableTextData)
344   Записывает в GatherableTextData значение &GatherableTextDataArray.AddDefaulted_GetRef()
345   Записывает в GatherableTextData->NamespaceName значение InNamespace
346   Записывает в GatherableTextData->SourceData значение SourceData
349 Возвращает *GatherableTextData
```

<a id="sym-1325389"></a>

## __anonb16d03350111::GatherDialogueWaveForLocalization::__anonb16d03350202::__anonb16d03350302

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 337 · function

```
__anonb16d03350111::GatherDialogueWaveForLocalization::__anonb16d03350202::__anonb16d03350302(const FGatherableTextData& Candidate)
```

Лямбда AST · строки 337–341

```
336 Захват лямбды — [&]
338 Возвращает Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(SourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == SourceData.SourceStringMetaData
```

<a id="sym-1325390"></a>

## operator ==

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 395 · function

```
bool operator ==(const FDialogueContextMapping & LHS,const FDialogueContextMapping & RHS)
```

AST · строки 395–399

```
397 Возвращает LHS.Context == RHS.Context && LHS.SoundWave == RHS.SoundWave
```

<a id="sym-1325391"></a>

## operator !=

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 401 · function

```
bool operator !=(const FDialogueContextMapping & LHS,const FDialogueContextMapping & RHS)
```

AST · строки 401–405

```
403 Возвращает LHS.Context != RHS.Context || LHS.SoundWave != RHS.SoundWave
```

<a id="sym-1325392"></a>

## FDialogueContextMapping::FDialogueContextMapping

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 407 · function

```
FDialogueContextMapping::FDialogueContextMapping()
```

AST · строки 407–413

```
408 Инициализирует — : SoundWave(nullptr) , LocalizationKeyFormat(TEXT("{ContextHash}")) , Proxy(nullptr)
411 Пустое тело функции.
```

<a id="sym-1325393"></a>

## FDialogueContextMapping::GetLocalizationKey

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 415 · function

```
FString FDialogueContextMapping::GetLocalizationKey() const
```

AST · строки 415–420

```
417 Объявляет — TMap<FString, FStringFormatArg> Args;
418 Вызывает Args.Add(TEXT("ContextHash"), Context.GetContextHash())
419 Возвращает FString::Format(*LocalizationKeyFormat, Args)
```

<a id="sym-1325394"></a>

## FDialogueContextMapping::GetLocalizationKey

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 422 · function

```
FString FDialogueContextMapping::GetLocalizationKey(const FString & InOwnerDialogueWaveKey) const
```

AST · строки 422–426

```
424 Объявляет — const FString ContextKey = GetLocalizationKey();
425 Возвращает FString::Printf(TEXT("%s_%s"), *InOwnerDialogueWaveKey, *ContextKey)
```

<a id="sym-1325395"></a>

## UDialogueSoundWaveProxy::UDialogueSoundWaveProxy

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 428 · function

```
UDialogueSoundWaveProxy::UDialogueSoundWaveProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 428–431

```
429 Инициализирует — : Super(ObjectInitializer)
430 Пустое тело функции.
```

<a id="sym-1325396"></a>

## UDialogueSoundWaveProxy::IsPlayable

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 433 · function

```
bool UDialogueSoundWaveProxy::IsPlayable() const
```

Возвращает результат SoundWave->IsPlayable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает SoundWave->IsPlayable()
```

<a id="sym-1325397"></a>

## UDialogueSoundWaveProxy::GetAttenuationSettingsToApply

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 438 · function

```
const FSoundAttenuationSettings * UDialogueSoundWaveProxy::GetAttenuationSettingsToApply() const
```

Возвращает результат SoundWave->GetAttenuationSettingsToApply без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает SoundWave->GetAttenuationSettingsToApply()
```

<a id="sym-1325398"></a>

## UDialogueSoundWaveProxy::GetMaxDistance

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 443 · function

```
float UDialogueSoundWaveProxy::GetMaxDistance() const
```

Возвращает результат SoundWave->GetMaxDistance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает SoundWave->GetMaxDistance()
```

<a id="sym-1325399"></a>

## UDialogueSoundWaveProxy::GetDuration

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 448 · function

```
float UDialogueSoundWaveProxy::GetDuration() const
```

Возвращает результат SoundWave->GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает SoundWave->GetDuration()
```

<a id="sym-1325400"></a>

## UDialogueSoundWaveProxy::GetVolumeMultiplier

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 453 · function

```
float UDialogueSoundWaveProxy::GetVolumeMultiplier()
```

Возвращает результат SoundWave->GetVolumeMultiplier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает SoundWave->GetVolumeMultiplier()
```

<a id="sym-1325401"></a>

## UDialogueSoundWaveProxy::GetPitchMultiplier

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 458 · function

```
float UDialogueSoundWaveProxy::GetPitchMultiplier()
```

Возвращает результат SoundWave->GetPitchMultiplier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает SoundWave->GetPitchMultiplier()
```

<a id="sym-1325402"></a>

## UDialogueSoundWaveProxy::Parse

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 463 · function

```
void UDialogueSoundWaveProxy::Parse(class FAudioDevice * AudioDevice,const UPTRINT NodeWaveInstanceHash,FActiveSound & ActiveSound,const FSoundParseParameters & ParseParams,TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 463–505

```
465 Объявляет — int OldWaveInstanceCount = WaveInstances.Num();
466 Объявляет — const bool bHasSubtitles = bUseNewSubtitles ? !SubtitleText.IsEmpty() : Subtitles.Num() > 0;
469 Объявляет — const bool bWaveInstanceAlreadyExisted = ActiveSound.FindWaveInstance(NodeWaveInstanceHash) != nullptr;
471 Записывает в ActiveSound.bHasExternalSubtitles значение bHasSubtitles
472 Вызывает SoundWave->Parse(AudioDevice, NodeWaveInstanceHash, ActiveSound, ParseParams, WaveInstances)
473 Объявляет — int NewWaveInstanceCount = WaveInstances.Num();
475 Объявляет — FWaveInstance* NewWaveInstance = nullptr;
476 Если (NewWaveInstanceCount == OldWaveInstanceCount + 1)
478   Записывает в NewWaveInstance значение WaveInstances[WaveInstances.Num() - 1]
482 Если (NewWaveInstance != nullptr && !bWaveInstanceAlreadyExisted)
485   Если (ActiveSound.bHandleSubtitles && bHasSubtitles)
487     Если (!bUseNewSubtitles)
489       Объявляет — FQueueSubtitleParams QueueSubtitleParams(Subtitles);
491       Записывает в QueueSubtitleParams.AudioComponentID значение ActiveSound.GetAudioComponentID()
492       Записывает в QueueSubtitleParams.WorldPtr значение ActiveSound.GetWeakWorld()
493       Записывает в QueueSubtitleParams.WaveInstance значение (PTRINT)NewWaveInstance
494       Записывает в QueueSubtitleParams.SubtitlePriority значение ActiveSound.SubtitlePriority
495       Записывает в QueueSubtitleParams.Duration значение GetDuration()
496       Записывает в QueueSubtitleParams.bManualWordWrap значение false
497       Записывает в QueueSubtitleParams.bSingleLine значение false
498       Записывает в QueueSubtitleParams.RequestedStartTime значение ActiveSound.RequestedStartTime
501       Вызывает FSubtitleManager::QueueSubtitles(QueueSubtitleParams)
```

<a id="sym-1325403"></a>

## UDialogueSoundWaveProxy::GetSoundClass

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 507 · function

```
USoundClass * UDialogueSoundWaveProxy::GetSoundClass() const
```

Возвращает результат SoundWave->GetSoundClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает SoundWave->GetSoundClass()
```

<a id="sym-1325404"></a>

## UDialogueSoundWaveProxy::GetCurveData

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 513 · function

```
UCurveTable * UDialogueSoundWaveProxy::GetCurveData() const
```

AST · строки 513–516

```
515 Возвращает SoundWave ? SoundWave->GetCurveData() : nullptr
```

<a id="sym-1325405"></a>

## UDialogueWave::UDialogueWave

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 518 · function

```
UDialogueWave::UDialogueWave(const FObjectInitializer & ObjectInitializer)
```

AST · строки 518–528

```
519 Инициализирует — : Super(ObjectInitializer) , LocalizationGUID(IsTemplate() ? FGuid() : FGuid::NewGuid())
522 Ветка препроцессора — #if WITH_EDITORONLY_DATA
523   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UDialogueWave::StaticClass(), &GatherDialogueWaveForLocalization);
526 Записывает в bOverride_SubtitleOverride значение false
527 Вызывает ContextMappings.Add(FDialogueContextMapping())
```

<a id="sym-1325406"></a>

## UDialogueWave::Serialize

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 531 · function

```
void UDialogueWave::Serialize(FArchive & Ar)
```

AST · строки 531–544

```
533 Вызывает Super::Serialize(Ar)
535 Вызывает Ar.ThisRequiresLocalizationGather()
537 Объявляет — bool bCooked = Ar.IsCooking();
538 Операция — Ar << bCooked
540 Если (FPlatformProperties::RequiresCookedData() && !bCooked && Ar.IsLoading())
542   Вызывает UE_LOGF(LogAudio, Fatal, "This platform requires cooked packages, and audio data was not cooked into %ls.", *GetFullName())
```

<a id="sym-1325407"></a>

## UDialogueWave::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 546 · function

```
bool UDialogueWave::IsReadyForFinishDestroy()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 546–549

```
548 Возвращает true
```

<a id="sym-1325408"></a>

## UDialogueWave::GetDesc

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 551 · function

```
FString UDialogueWave::GetDesc()
```

AST · строки 551–554

```
553 Возвращает FString::Printf(TEXT("Dialogue Wave Description"))
```

<a id="sym-1325409"></a>

## UDialogueWave::GetAssetRegistryTags

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 556 · function

```
void UDialogueWave::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 556–561

```
558 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
559 Вызывает Super::GetAssetRegistryTags(OutTags)
560 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1325410"></a>

## UDialogueWave::GetAssetRegistryTags

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 563 · function

```
void UDialogueWave::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Передаёт управление Super::GetAssetRegistryTags с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1325411"></a>

## UDialogueWave::PostDuplicate

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 568 · function

```
void UDialogueWave::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 568–575

```
570 Вызывает Super::PostDuplicate(bDuplicateForPIE)
571 Если (!bDuplicateForPIE)
573   Записывает в LocalizationGUID значение FGuid::NewGuid()
```

<a id="sym-1325412"></a>

## UDialogueWave::PostLoad

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 577 · function

```
void UDialogueWave::PostLoad()
```

AST · строки 577–585

```
579 Вызывает Super::PostLoad()
581 Перебор — for (FDialogueContextMapping& ContextMapping : ContextMappings)
583   Вызывает UpdateMappingProxy(ContextMapping)
```

<a id="sym-1325413"></a>

## UDialogueWave::PostEditChangeChainProperty

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 588 · function

```
void UDialogueWave::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 588–605

```
590 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
592 Объявляет — int32 NewArrayIndex = PropertyChangedEvent.GetArrayIndex(TEXT("ContextMappings"));
594 Если (ContextMappings.IsValidIndex(NewArrayIndex))
596   Вызывает UpdateMappingProxy(ContextMappings[NewArrayIndex])
598 Иначе
598   Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UDialogueWave, SpokenText))
600     Перебор — for (FDialogueContextMapping& ContextMapping : ContextMappings)
602       Вызывает UpdateMappingProxy(ContextMapping)
```

<a id="sym-1325414"></a>

## UDialogueWave::SupportsContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 611 · function

```
bool UDialogueWave::SupportsContext(const FDialogueContext & Context) const
```

AST · строки 611–622

```
613 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
615   Если (ContextMapping.Context == Context)
617     Возвращает true
621 Возвращает false
```

<a id="sym-1325415"></a>

## UDialogueWave::GetWaveFromContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 624 · function

```
USoundBase * UDialogueWave::GetWaveFromContext(const FDialogueContext & Context) const
```

AST · строки 624–643

```
626 Если (Context.Speaker == nullptr)
628   Вызывает UE_LOGF(LogAudio, Warning, "UDialogueWave::GetWaveFromContext requires a Context.Speaker (%ls).", *GetPathName())
629   Возвращает nullptr
632 Объявляет — UDialogueSoundWaveProxy* Proxy = nullptr;
633 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
635   Если (ContextMapping.Context == Context)
637     Записывает в Proxy значение ContextMapping.Proxy
638     Выходит из ближайшего цикла или switch — break;
642 Возвращает Proxy
```

<a id="sym-1325416"></a>

## UDialogueWave::GetWaveFromContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 645 · function

```
USoundBase * UDialogueWave::GetWaveFromContext(const FDialogueContextMapping & ContextMapping) const
```

AST · строки 645–654

```
647 Если (ContextMapping.Context.Speaker == nullptr)
649   Вызывает UE_LOGF(LogAudio, Warning, "UDialogueWave::GetWaveFromContext requires a Context.Speaker (%ls).", *GetPathName())
650   Возвращает nullptr
653 Возвращает ContextMapping.Proxy
```

<a id="sym-1325417"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 656 · function

```
FText UDialogueWave::GetLocalizedSpokenText() const
```

AST · строки 656–660

```
659 Возвращает FText::AsLocalizable_Advanced(FDialogueConstants::DialogueNamespace, LocalizationGUID.ToString(), SpokenText)
```

<a id="sym-1325418"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 662 · function

```
FText UDialogueWave::GetLocalizedSpokenText(const FDialogueContext & Context) const
```

AST · строки 662–672

```
664 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
666   Если (ContextMapping.Context == Context)
668     Возвращает GetLocalizedSpokenText(ContextMapping)
671 Возвращает FText::GetEmpty()
```

<a id="sym-1325419"></a>

## UDialogueWave::GetLocalizedSpokenText

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 674 · function

```
FText UDialogueWave::GetLocalizedSpokenText(const FDialogueContextMapping & ContextMapping) const
```

AST · строки 674–688

```
677 Если (ContextMapping.Context.Speaker)
679   Объявляет — FText ContextSpecificText;
680   Если (FText::FindTextInLiveTable_Advanced(FDialogueConstants::DialogueNamespace, GetContextLocalizationKey(ContextMapping), ContextSpecificText, &SpokenText))
682     Возвращает ContextSpecificText
687 Возвращает GetLocalizedSpokenText()
```

<a id="sym-1325420"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 690 · function

```
FText UDialogueWave::GetLocalizedSubtitle() const
```

AST · строки 690–703

```
692 Объявляет — FStringView SubtitleSourceString = SpokenText;
695 Объявляет — FString Key = LocalizationGUID.ToString();
696 Если (bOverride_SubtitleOverride)
698   Записывает в SubtitleSourceString значение SubtitleOverride
699   Обновляет Key операцией += с FDialogueConstants::SubtitleKeySuffix
702 Возвращает FText::AsLocalizable_Advanced(FDialogueConstants::DialogueNamespace, Key, SubtitleSourceString)
```

<a id="sym-1325421"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 705 · function

```
FText UDialogueWave::GetLocalizedSubtitle(const FDialogueContext & Context) const
```

AST · строки 705–715

```
707 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
709   Если (ContextMapping.Context == Context)
711     Возвращает GetLocalizedSubtitle(ContextMapping)
714 Возвращает FText::GetEmpty()
```

<a id="sym-1325422"></a>

## UDialogueWave::GetLocalizedSubtitle

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 717 · function

```
FText UDialogueWave::GetLocalizedSubtitle(const FDialogueContextMapping & ContextMapping) const
```

AST · строки 717–741

```
720 Если (ContextMapping.Context.Speaker)
722   Объявляет — const FString* SubtitleSourceString = &SpokenText;
725   Объявляет — FString Key = GetContextLocalizationKey(ContextMapping);
726   Если (bOverride_SubtitleOverride)
728     Записывает в SubtitleSourceString значение &SubtitleOverride
729     Обновляет Key операцией += с FDialogueConstants::SubtitleKeySuffix
732   Объявляет — FText ContextSpecificText;
733   Если (FText::FindTextInLiveTable_Advanced(FDialogueConstants::DialogueNamespace, Key, ContextSpecificText, SubtitleSourceString))
735     Возвращает ContextSpecificText
740 Возвращает GetLocalizedSubtitle()
```

<a id="sym-1325423"></a>

## UDialogueWave::GetContextLocalizationKey

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 743 · function

```
FString UDialogueWave::GetContextLocalizationKey(const FDialogueContext & Context) const
```

AST · строки 743–753

```
745 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
747   Если (ContextMapping.Context == Context)
749     Возвращает GetContextLocalizationKey(ContextMapping)
752 Возвращает FString()
```

<a id="sym-1325424"></a>

## UDialogueWave::GetContextLocalizationKey

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 755 · function

```
FString UDialogueWave::GetContextLocalizationKey(const FDialogueContextMapping & ContextMapping) const
```

AST · строки 755–758

```
757 Возвращает ContextMapping.GetLocalizationKey(LocalizationGUID.ToString())
```

<a id="sym-1325425"></a>

## UDialogueWave::GetContextRecordedAudioFilename

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 760 · function

```
FString UDialogueWave::GetContextRecordedAudioFilename(const FDialogueContext & Context) const
```

AST · строки 760–770

```
762 Перебор — for (const FDialogueContextMapping& ContextMapping : ContextMappings)
764   Если (ContextMapping.Context == Context)
766     Возвращает GetContextRecordedAudioFilename(ContextMapping)
769 Возвращает FString()
```

<a id="sym-1325426"></a>

## UDialogueWave::GetContextRecordedAudioFilename

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 772 · function

```
FString UDialogueWave::GetContextRecordedAudioFilename(const FDialogueContextMapping & ContextMapping) const
```

AST · строки 772–777

```
774 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
775 Объявляет — const FString DialogueContextFilename = BuildRecordedAudioFilename(AudioSettings->DialogueFilenameFormat, LocalizationGUID, GetName(), ContextMapping.GetLocalizationKey(), ContextMappings.IndexOfByKey(ContextMapping));
776 Возвращает FString::Printf(TEXT("%s.wav"), *DialogueContextFilename)
```

<a id="sym-1325427"></a>

## UDialogueWave::BuildRecordedAudioFilename

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 779 · function

```
FString UDialogueWave::BuildRecordedAudioFilename(const FString & FormatString,const FGuid & DialogueGuid,const FString & DialogueName,const FString & ContextId,const int32 ContextIndex)
```

AST · строки 779–801

```
781 Объявляет — static const FString DialogueWaveSuffix = "_DialogueWave";
782 Объявляет — static const FString DialogueSuffix = "_Dialogue";
784 Объявляет — const FString DialogueHash = FString::Printf(TEXT("%08X"), FCrc::MemCrc32(&DialogueGuid, sizeof(FGuid)));
787 Объявляет — FString TrimmedDialogueName = DialogueName;
788 Если (!TrimmedDialogueName.RemoveFromEnd(DialogueWaveSuffix))
790   Вызывает TrimmedDialogueName.RemoveFromEnd(DialogueSuffix)
793 Объявляет — TMap<FString, FStringFormatArg> Args;
794 Вызывает Args.Add(TEXT("DialogueGuid"), DialogueGuid.ToString())
795 Вызывает Args.Add(TEXT("DialogueHash"), DialogueHash)
796 Вызывает Args.Add(TEXT("DialogueName"), TrimmedDialogueName)
797 Вызывает Args.Add(TEXT("ContextId"), ContextId)
798 Вызывает Args.Add(TEXT("ContextIndex"), ContextIndex)
800 Возвращает FString::Format(*FormatString, Args)
```

<a id="sym-1325428"></a>

## UDialogueWave::UpdateContext

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 805 · function

```
void UDialogueWave::UpdateContext(FDialogueContextMapping & ContextMapping,USoundWave * SoundWave,UDialogueVoice * Speaker,const TArray<UDialogueVoice * > & Targets)
```

AST · строки 805–812

```
807 Записывает в ContextMapping.SoundWave значение SoundWave
808 Записывает в ContextMapping.Context.Speaker значение Speaker
809 Записывает в ContextMapping.Context.Targets значение Targets
811 Вызывает UpdateMappingProxy(ContextMapping)
```

<a id="sym-1325429"></a>

## UDialogueWave::UpdateMappingProxy

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 814 · function

```
void UDialogueWave::UpdateMappingProxy(FDialogueContextMapping & ContextMapping)
```

AST · строки 814–845

```
816 Если (ContextMapping.SoundWave)
818   Если (!ContextMapping.Proxy)
820     Записывает в ContextMapping.Proxy значение NewObject<UDialogueSoundWaveProxy>()
823 Иначе
825   Записывает в ContextMapping.Proxy значение nullptr
828 Если (ContextMapping.Proxy)
831   Записывает в ContextMapping.Proxy->SoundWave значение ContextMapping.SoundWave
832   Вызывает CopySoundBasePropertiesToProxy(ContextMapping.SoundWave, ContextMapping.Proxy)
835   Записывает в ContextMapping.Proxy->SubtitleText значение GetLocalizedSubtitle(ContextMapping)
838   Объявляет — FSubtitleCue NewSubtitleCue;
839   Записывает в NewSubtitleCue.Text значение GetLocalizedSubtitle(ContextMapping)
840   Записывает в NewSubtitleCue.Time значение 0.0f
842   Вызывает ContextMapping.Proxy->Subtitles.Empty()
843   Вызывает ContextMapping.Proxy->Subtitles.Add(NewSubtitleCue)
```

<a id="sym-1325430"></a>

## UDialogueWave::CopySoundBasePropertiesToProxy

Source/Runtime/Engine/Private/DialogueWave.cpp, строка 847 · function

```
void UDialogueWave::CopySoundBasePropertiesToProxy(const USoundBase * InSoundBase,USoundBase * Proxy)
```

AST · строки 847–871

```
849 Записывает в Proxy->SoundClassObject значение InSoundBase->SoundClassObject
850 Записывает в Proxy->bDebug значение InSoundBase->bDebug
851 Записывает в Proxy->bOverrideConcurrency значение InSoundBase->bOverrideConcurrency
852 Записывает в Proxy->bEnableBusSends значение InSoundBase->bEnableBusSends
853 Записывает в Proxy->bEnableBaseSubmix значение InSoundBase->bEnableBaseSubmix
854 Записывает в Proxy->bEnableSubmixSends значение InSoundBase->bEnableSubmixSends
855 Записывает в Proxy->bHasDelayNode значение InSoundBase->bHasDelayNode
856 Записывает в Proxy->bHasConcatenatorNode значение InSoundBase->bHasConcatenatorNode
857 Записывает в Proxy->VirtualizationMode значение InSoundBase->VirtualizationMode
858 Записывает в Proxy->bBypassVolumeScaleForPriority значение InSoundBase->bBypassVolumeScaleForPriority
859 Записывает в Proxy->ConcurrencySet значение InSoundBase->ConcurrencySet
860 Записывает в Proxy->ConcurrencyOverrides значение InSoundBase->ConcurrencyOverrides
861 Записывает в Proxy->Duration значение InSoundBase->Duration
862 Записывает в Proxy->MaxDistance значение InSoundBase->MaxDistance
863 Записывает в Proxy->TotalSamples значение InSoundBase->TotalSamples
864 Записывает в Proxy->Priority значение InSoundBase->Priority
865 Записывает в Proxy->AttenuationSettings значение InSoundBase->AttenuationSettings
866 Записывает в Proxy->SoundSubmixObject значение InSoundBase->SoundSubmixObject
867 Записывает в Proxy->SoundSubmixSends значение InSoundBase->SoundSubmixSends
868 Записывает в Proxy->SourceEffectChain значение InSoundBase->SourceEffectChain
869 Записывает в Proxy->BusSends значение InSoundBase->BusSends
870 Записывает в Proxy->PreEffectBusSends значение InSoundBase->PreEffectBusSends
```

<a id="sym-1325431"></a>

## DistanceFieldCookStats::__anonecaf7b9c0102

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 48 · function

```
DistanceFieldCookStats::__anonecaf7b9c0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Вызывает UsageStats.LogStats(AddStat, TEXT("DistanceField.Usage"), TEXT(""))
```

<a id="sym-1325432"></a>

## GHeightFieldTextureAtlas

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 130 · prototype

```
TGlobalResource<FLandscapeTextureAtlas> GHeightFieldTextureAtlas(FLandscapeTextureAtlas::SAT_Height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1325433"></a>

## GHFVisibilityTextureAtlas

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 131 · prototype

```
TGlobalResource<FLandscapeTextureAtlas> GHFVisibilityTextureAtlas(FLandscapeTextureAtlas::SAT_Visibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1325434"></a>

## BeginCacheMeshCardRepresentationInternal

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 137 · prototype

```
FAsyncCardRepresentationTask * BeginCacheMeshCardRepresentationInternal(UStaticMesh * StaticMeshAsset,FStaticMeshRenderData & RenderData,const FString & DistanceFieldKey,FSourceMeshDataForDerivedDataTask && OptionalSourceMeshData,TArray<FSignedDistanceFieldBuildPartData> && OptionalPartData,FDistanceFieldVolumeData * DistanceFieldData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1325435"></a>

## AppendDistanceFieldConstantsToClassSchema

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 148 · function

```
void AppendDistanceFieldConstantsToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 148–160

```
150 Объявляет — IConsoleManager& CM = IConsoleManager::Get();
151 Объявляет — const int32 PerMeshMax = CM.FindTConsoleVariableDataInt(TEXT("r.DistanceFields.MaxPerMeshResolution"))->GetValueOnAnyThread();
153 Объявляет — const float VoxelDensity = CM.FindTConsoleVariableDataFloat(TEXT("r.DistanceFields.DefaultVoxelDensity"))->GetValueOnAnyThread();
155 Объявляет — FStringView VersionString(DISTANCEFIELD_DERIVEDDATA_VER);
157 Вызывает Context.Update(&PerMeshMax, sizeof(PerMeshMax))
158 Вызывает Context.Update(&VoxelDensity, sizeof(VoxelDensity))
159 Вызывает Context.Update(VersionString.GetData(), VersionString.Len() * sizeof(VersionString[0]))
```

<a id="sym-1325436"></a>

## BuildDistanceFieldDerivedDataKey

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 162 · function

```
FString BuildDistanceFieldDerivedDataKey(const FString & InMeshKey)
```

AST · строки 162–177

```
164 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DistanceFields.MaxPerMeshResolution"));
165 Объявляет — const int32 PerMeshMax = CVar->GetValueOnAnyThread();
166 Объявляет — const FString PerMeshMaxString = PerMeshMax == 128 ? TEXT("") : FString::Printf(TEXT("_%u"), PerMeshMax);
168 Объявляет — static const auto CVarDensity = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.DistanceFields.DefaultVoxelDensity"));
169 Объявляет — const float VoxelDensity = CVarDensity->GetValueOnAnyThread();
170 Объявляет — const FString VoxelDensityString = VoxelDensity == .1f ? TEXT("") : FString::Printf(TEXT("_%.3f"), VoxelDensity);
172 Объявляет — static UE::DerivedData::FCacheBucket LegacyBucket(TEXTVIEW("LegacyDIST"), TEXTVIEW("DistanceField"));
173 Возвращает FDerivedDataCacheInterface::BuildCacheKey( TEXT("DIST"), *FString::Printf(TEXT("%s_%s%s%s"), *InMeshKey, DISTANCEFIELD_DERIVEDDATA_VER, *PerMeshMaxString, *VoxelDensityString), TEXT(""))
```

<a id="sym-1325437"></a>

## BuildSignedDistanceFieldBuildSectionData

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 183 · function

```
void BuildSignedDistanceFieldBuildSectionData(const FMeshSectionInfoMap & SectionInfoMap,uint32 LODIndex,const TArray<FStaticMaterial> & StaticMaterials,const TArray<int32> & MaterialRemap,const FStaticMeshRenderData & RenderData,TArray<FSignedDistanceFieldBuildSectionData> & OutData)
```

AST · строки 183–225

```
191 Вызывает OutData.SetNum(SectionInfoMap.GetSectionNumber(LODIndex))
193 Цикл — for (int32 SectionIndex = 0; SectionIndex < OutData.Num(); SectionIndex++)
195   Объявляет — const FMeshSectionInfo& Section = SectionInfoMap.Get(LODIndex, SectionIndex);
197   Объявляет — FSignedDistanceFieldBuildSectionData& SectionData = OutData[SectionIndex];
198   Записывает в SectionData.bAffectDistanceFieldLighting значение Section.bAffectDistanceFieldLighting
200   Объявляет — int32 MaterialIndex = Section.MaterialIndex;
202   Если (!MaterialRemap.IsEmpty())
204     Записывает в MaterialIndex значение MaterialRemap.IsValidIndex(MaterialIndex) ? MaterialRemap[MaterialIndex] : 0
207   Если (!StaticMaterials.IsValidIndex(MaterialIndex))
210     Переходит к следующей итерации — continue;
213   Объявляет — UMaterialInterface* MaterialInterface = StaticMaterials[MaterialIndex].MaterialInterface;
214   Если (MaterialInterface)
216     Записывает в SectionData.BlendMode значение MaterialInterface->GetBlendMode()
217     Записывает в SectionData.bTwoSided значение MaterialInterface->IsTwoSided()
220   Если (RenderData.NaniteResourcesPtr.IsValid())
222     Обновляет SectionData.bTwoSided операцией |= с (RenderData.NaniteResourcesPtr->VoxelMaterialsMask & (1ull << MaterialIndex)) != 0
```

<a id="sym-1325438"></a>

## FDistanceFieldVolumeData::CacheDerivedData

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 227 · function

```
void FDistanceFieldVolumeData::CacheDerivedData(const FString & InStaticMeshDerivedDataKey,const ITargetPlatform * TargetPlatform,UStaticMesh * Mesh,FStaticMeshRenderData & RenderData,UStaticMesh * GenerateSource,float DistanceFieldResolutionScale,bool bGenerateDistanceFieldAsIfTwoSided)
```

Передаёт управление CacheDerivedData с аргументами Mesh, GenerateSource, DistanceFieldResolutionScale, bGenerateDistanceFieldAsIfTwoSided. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает CacheDerivedData(Mesh, GenerateSource, DistanceFieldResolutionScale, bGenerateDistanceFieldAsIfTwoSided)
```

<a id="sym-1325439"></a>

## FDistanceFieldVolumeData::CacheDerivedData

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 232 · function

```
void FDistanceFieldVolumeData::CacheDerivedData(UStaticMesh * Mesh,UStaticMesh * GenerateSource,float DistanceFieldResolutionScale,bool bGenerateDistanceFieldAsIfTwoSided)
```

AST с фрагментами · строки 232–374

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldVolumeData::CacheDerivedData)
235 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = DistanceFieldCookStats::UsageStats.TimeSyncWork())
235 Операция — ;
237 Объявляет — TArray<FSignedDistanceFieldBuildSectionData> BuildSectionData;
239 Объявляет — const uint32 LODIndex = 0;
241 Вызывает BuildSignedDistanceFieldBuildSectionData(Mesh->GetSectionInfoMap(), LODIndex, Mesh->GetStaticMaterials(), {}, *Mesh->GetRenderData(), BuildSectionData)
243 Объявляет — FString DistanceFieldKey = BuildDistanceFieldDerivedDataKey(Mesh->GetRenderData()->DerivedDataKey);
245 Цикл — for (int32 SectionIndex = 0; SectionIndex < BuildSectionData.Num(); SectionIndex++)
247   Обновляет DistanceFieldKey операцией += с FString::Printf(TEXT("_M%u_%u_%u"), (uint32)BuildSectionData[SectionIndex].BlendMode, BuildSectionData[SectionIndex].bTwoSided ? 1 : 0, BuildSectionData[SectionIndex].bAffectDistanceFieldLighting ? 1 : 0)
253 Объявляет — TArray<FSignedDistanceFieldBuildPartData> PartDatas;
255 Если (Mesh->IsNaniteAssembly())
257   Объявляет — const TArray<TObjectPtr<UStaticMesh>>& PartReferences = Mesh->GetCachedNaniteAssemblyReferences();
258   Объявляет — const int32 NumParts = PartReferences.Num();
260   Вызывает PartDatas.SetNum(NumParts)
262   Цикл — for (int32 PartIndex = 0; PartIndex < NumParts; ++PartIndex)
264     Объявляет — const TObjectPtr<UStaticMesh>& Ref = PartReferences[PartIndex];
266     Если (Ref)
268       Объявляет — FSignedDistanceFieldBuildPartData& PartData = PartDatas[PartIndex];
270       Объявляет — const FMeshSectionInfoMap& SectionInfoMap = Ref->GetSectionInfoMap();
271       Объявляет — const TArray<FStaticMaterial>& StaticMaterials = Mesh->GetStaticMaterials();
272       Объявляет — const TArray<int32>& MaterialRemap = Mesh->GetNaniteSettings().NaniteAssemblyData.Parts[PartIndex].MaterialRemap;
274       Вызывает BuildSignedDistanceFieldBuildSectionData(SectionInfoMap, LODIndex, StaticMaterials, MaterialRemap, *Mesh->GetRenderData(), PartData.SectionData)
277       Цикл — for (int32 SectionIndex = 0; SectionIndex < PartData.SectionData.Num(); SectionIndex++)
279         Обновляет DistanceFieldKey операцией += с FString::Printf(TEXT("_PM%u_%u_%u"), (uint32)PartData.SectionData[SectionIndex].BlendMode, PartData.SectionData[SectionIndex].bTwoSided ? 1 : 0, PartData.SectionData[SectionIndex].bAffectDistanceFieldLighting ? 1 : 0)
288 Объявляет — TArray<uint8> DerivedData;
290 Если (GetDerivedDataCacheRef().GetSynchronous(*DistanceFieldKey, DerivedData, Mesh->GetPathName()))
292   Вызывает COOK_STAT(Timer.AddHit(DerivedData.Num()))
293   Объявляет — FMemoryReader Ar(DerivedData, /*bIsPersistent=*/ true);
294   Вызывает Serialize(Ar, Mesh)
296   Вызывает BeginCacheMeshCardRepresentation(Mesh, *Mesh->GetRenderData(), DistanceFieldKey)
298 Иначе
298   Если (GDistanceFieldAsyncQueue)
300     Вызывает check(Mesh && GenerateSource)
303     Записывает в bAsyncBuilding значение true
306     Вызывает COOK_STAT(Timer.TrackCyclesOnly())
307     Объявляет — FAsyncDistanceFieldTask* NewTask = new FAsyncDistanceFieldTask;
308     Записывает в NewTask->DDCKey значение DistanceFieldKey
313     Записывает в NewTask->TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
314     Записывает в NewTask->StaticMesh значение Mesh
315     Записывает в NewTask->GenerateSource значение GenerateSource
316     Записывает в NewTask->DistanceFieldResolutionScale значение DistanceFieldResolutionScale
317     Записывает в NewTask->bGenerateDistanceFieldAsIfTwoSided значение bGenerateDistanceFieldAsIfTwoSided
318     Записывает в NewTask->GeneratedVolumeData значение new FDistanceFieldVolumeData()
319     Записывает в NewTask->GeneratedVolumeData->AssetName значение Mesh->GetFName()
320     Записывает в NewTask->GeneratedVolumeData->bAsyncBuilding значение true
321     Записывает в NewTask->SectionData значение MoveTemp(BuildSectionData)
324     Если (Mesh->IsNaniteEnabled())
326       Объявляет — IMeshBuilderModule& MeshBuilderModule = IMeshBuilderModule::GetForPlatform(NewTask->TargetPlatform);
328       Если (!MeshBuilderModule.BuildMeshVertexPositions(Mesh, NewTask->SourceMeshData.TriangleIndices, NewTask->SourceMeshData.VertexPositions, NewTask->SourceMeshData.Sections))
330         Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
332           Операция — delete NewTask
333           Завершает вызов без значения
336         Вызывает UE_LOGF(LogStaticMesh, Error, "Failed to build static mesh. See previous line(s) for details.")
339       Если (Mesh->IsNaniteAssembly())
341         Вызывает check(Mesh->HasCachedNaniteAssemblyReferences())
343         Объявляет — const TArray<TObjectPtr<UStaticMesh>>& PartReferences = Mesh->GetCachedNaniteAssemblyReferences();
344         Объявляет — const int32 NumParts = PartReferences.Num();
346         Вызывает check(NumParts == PartDatas.Num())
348         Цикл — for (int32 Index = 0; Index < NumParts; ++Index)
350           Объявляет — const TObjectPtr<UStaticMesh>& Ref = PartReferences[Index];
352           Если (Ref)
354             Объявляет — FSignedDistanceFieldBuildPartData& PartData = PartDatas[Index];
355             Объявляет — FSourceMeshDataForDerivedDataTask& SourceMeshData = PartData.SourceMeshData;
357             Если (!MeshBuilderModule.BuildMeshVertexPositions(Ref, SourceMeshData.TriangleIndices, SourceMeshData.VertexPositions, SourceMeshData.Sections))
359               Вызывает UE_LOGF(LogStaticMesh, Error, "Failed to build static mesh. See previous line(s) for details.")
362           Иначе
364             Вызывает UE_LOGF(LogStaticMesh, Warning, "Nanite Assembly doesn't have a valid part reference. See previous line(s) for details.")
368         Записывает в NewTask->PartData значение PartDatas
372     Вызывает GDistanceFieldAsyncQueue->AddTask(NewTask)
```

<a id="sym-1325440"></a>

## FDistanceFieldVolumeData::FDistanceFieldVolumeData

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 380 · function

```
FDistanceFieldVolumeData::FDistanceFieldVolumeData()
```

AST · строки 380–386

```
380 Инициализирует — : LocalSpaceMeshBounds(ForceInit), bMostlyTwoSided(false), bAsyncBuilding(false)
385 Записывает в Id значение NextDistanceFieldVolumeDataId++
```

<a id="sym-1325441"></a>

## FDistanceFieldVolumeData::Serialize

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 388 · function

```
void FDistanceFieldVolumeData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 388–393

```
391 Операция — Ar << LocalSpaceMeshBounds << bMostlyTwoSided << Mips << AlwaysLoadedMip
392 Вызывает StreamableMips.Serialize(Ar, Owner, 0)
```

<a id="sym-1325442"></a>

## FAsyncDistanceFieldTask::FAsyncDistanceFieldTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 403 · function

```
FAsyncDistanceFieldTask::FAsyncDistanceFieldTask()
```

AST · строки 403–410

```
404 Инициализирует — : StaticMesh(nullptr) , GenerateSource(nullptr) , DistanceFieldResolutionScale(0.0f) , bGenerateDistanceFieldAsIfTwoSided(false) , GeneratedVolumeData(nullptr)
409 Пустое тело функции.
```

<a id="sym-1325443"></a>

## FDistanceFieldAsyncQueue::OnAssetPostCompile

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 412 · function

```
void FDistanceFieldAsyncQueue::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

AST · строки 412–422

```
414 Перебор — for (const FAssetCompileData& CompileData : CompiledAssets)
416   Если (CompileData.Asset.IsValid() && CompileData.Asset.Get()->IsA<UStaticMesh>())
418     Объявляет — const UStaticMesh* StaticMesh = Cast<UStaticMesh>(CompileData.Asset.Get());
419     Вызывает ProcessPendingTasksForMesh(StaticMesh)
```

<a id="sym-1325444"></a>

## FDistanceFieldAsyncQueue::FinalizeAsyncTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 425 · function

```
void FDistanceFieldAsyncQueue::FinalizeAsyncTask(FAsyncDistanceFieldTask * InTask,FObjectCacheContextScope & InObjectCacheScope) const
```

AST с фрагментами · строки 425–506

```
427 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::FinalizeAsyncTask)
429 Вызывает check(InTask)
430 Вызывает check(IsInGameThread())
433 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = DistanceFieldCookStats::UsageStats.TimeSyncWork())
433 Операция — ;
435 Если (InTask->AsyncTask)
437   Вызывает InTask->AsyncTask->EnsureCompletion()
438   Вызывает InTask->AsyncTask.Reset()
442 Если (InTask->StaticMesh)
444   Вызывает check(!InTask->StaticMesh->IsCompiling())
446   Записывает в InTask->GeneratedVolumeData->bAsyncBuilding значение false
448   Объявляет — FStaticMeshRenderData* RenderData = InTask->StaticMesh->GetRenderData();
449   Объявляет — FDistanceFieldVolumeData* OldVolumeData = RenderData->LODResources[0].DistanceFieldData;
452   Записывает в RenderData->LODResources[0].DistanceFieldData значение InTask->GeneratedVolumeData
455   Если (RenderData->IsInitialized())
457     Перебор — for (IStaticMeshComponent* Component : InObjectCacheScope.GetContext().GetStaticMeshComponents(InTask->StaticMesh))
459       Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
461       Если (PrimitiveComponent->IsRegistered() && PrimitiveComponent->IsRenderStateCreated())
463         Вызывает PrimitiveComponent->MarkRenderStateDirty()
468   Если (OldVolumeData)
471     Вызывает BeginCleanup(OldVolumeData)
475   Объявляет — FStaticMeshRenderData* PlatformRenderData = RenderData->NextCachedRenderData.Get();
476   Цикл с условием — while (PlatformRenderData)
478     Если (PlatformRenderData->LODResources[0].DistanceFieldData)
480       Записывает в *PlatformRenderData->LODResources[0].DistanceFieldData значение *InTask->GeneratedVolumeData
482       Вызывает PlatformRenderData->LODResources[0].DistanceFieldData->StreamableMips.ResetBulkDataFlags(InTask->GeneratedVolumeData->StreamableMips.GetBulkDataFlags())
484     Записывает в PlatformRenderData значение PlatformRenderData->NextCachedRenderData.Get()
488   Объявляет — TArray<uint8> DerivedData;
490   Объявляет — FMemoryWriter Ar(DerivedData, /*bIsPersistent=*/ true);
491   Вызывает InTask->StaticMesh->GetRenderData()->LODResources[0].DistanceFieldData->Serialize(Ar, InTask->StaticMesh)
492   Вызывает GetDerivedDataCacheRef().Put(*InTask->DDCKey, DerivedData, InTask->StaticMesh->GetPathName())
493   Вызывает COOK_STAT(Timer.AddMiss(DerivedData.Num()))
496   Если (!InTask->bGeneratedCardRepresentation)
498     Вызывает BeginCacheMeshCardRepresentation( InTask->StaticMesh, InTask->StaticMesh->GetPlatformStaticMeshRenderData(InTask->StaticMesh, InTask->TargetPlatform), InTask->DDCKey, MoveTemp(InTask->SourceMeshData), MoveTemp(InTask->PartData))
```

<a id="sym-1325445"></a>

## FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 509 · function

```
FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue()
```

AST · строки 509–531

```
510 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
512 Вызывает FAssetCompilingManager::Get().RegisterManager(this)
513 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddRaw(this, &FDistanceFieldAsyncQueue::OnAssetPostCompile)
515 Ветка препроцессора — #if WITH_EDITOR
516   Записывает в MeshUtilities значение NULL
518   Объявляет — const int32 MaxConcurrency = -1;
520   Объявляет — FQueuedThreadPool* InnerThreadPool = FAssetCompilingManager::Get().GetThreadPool();
521   Ветка препроцессора — #else
522     Объявляет — const int32 MaxConcurrency = 1;
523     Объявляет — FQueuedThreadPool* InnerThreadPool = GThreadPool;
526 Если (InnerThreadPool != nullptr)
528   Записывает в ThreadPool значение MakeUnique<FQueuedThreadPoolWrapper>(InnerThreadPool, MaxConcurrency, [](EQueuedWorkPriority) { return EQueuedWorkPriority::Lowest; })
530 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis)
```

<a id="sym-1325446"></a>

## FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue::__anonecaf7b9c0202

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 528 · function

```
FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue::__anonecaf7b9c0202(EQueuedWorkPriority)
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Возвращает EQueuedWorkPriority::Lowest
```

<a id="sym-1325447"></a>

## FDistanceFieldAsyncQueue::~FDistanceFieldAsyncQueue

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 533 · function

```
FDistanceFieldAsyncQueue::~FDistanceFieldAsyncQueue()
```

AST · строки 533–538

```
535 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this)
536 Вызывает FAssetCompilingManager::Get().UnregisterManager(this)
537 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
```

<a id="sym-1325448"></a>

## FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 540 · function

```
void FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis()
```

AST · строки 540–545

```
542 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::CancelUnreachableMeshes)
544 Вызывает CancelAndDeleteTaskByPredicate([this](FAsyncDistanceFieldTask* Task) { return IsTaskInvalid(Task); })
```

<a id="sym-1325449"></a>

## FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis::__anonecaf7b9c0302

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 544 · function

```
FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis::__anonecaf7b9c0302(FAsyncDistanceFieldTask* Task)
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [this]
544 Возвращает IsTaskInvalid(Task)
```

<a id="sym-1325450"></a>

## FAsyncDistanceFieldTaskWorker::DoWork

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 547 · function

```
void FAsyncDistanceFieldTaskWorker::DoWork()
```

Передаёт управление GDistanceFieldAsyncQueue->Build с аргументами &Task. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает GDistanceFieldAsyncQueue->Build(&Task)
```

<a id="sym-1325451"></a>

## FDistanceFieldAsyncQueue::GetStaticAssetTypeName

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 552 · function

```
FName FDistanceFieldAsyncQueue::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-MeshDistanceField". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает TEXT("UE-MeshDistanceField")
```

<a id="sym-1325452"></a>

## FDistanceFieldAsyncQueue::GetAssetTypeName

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 557 · function

```
FName FDistanceFieldAsyncQueue::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1325453"></a>

## FDistanceFieldAsyncQueue::GetAssetNameFormat

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 562 · function

```
FTextFormat FDistanceFieldAsyncQueue::GetAssetNameFormat() const
```

AST · строки 562–565

```
564 Возвращает LOCTEXT("MeshDistanceFieldNameFormat", "{0}|plural(one=Mesh Distance Field,other=Mesh Distance Fields)")
```

<a id="sym-1325454"></a>

## FDistanceFieldAsyncQueue::GetDependentTypeNames

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 567 · function

```
TArrayView<FName> FDistanceFieldAsyncQueue::GetDependentTypeNames() const
```

AST · строки 567–580

```
569 Ветка препроцессора — #if WITH_EDITOR
570   Объявляет — static FName DependentTypeNames[] = { // DistanceField are a byproduct of StaticMesh so they have a natural dependencies toward them. FStaticMeshCompilingManager::GetStaticAssetTypeName() };
576   Возвращает TArrayView<FName>(DependentTypeNames)
577   Ветка препроцессора — #else
578     Возвращает TArrayView<FName>()
```

<a id="sym-1325455"></a>

## FDistanceFieldAsyncQueue::GetNumRemainingAssets

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 582 · function

```
int32 FDistanceFieldAsyncQueue::GetNumRemainingAssets() const
```

Возвращает результат GetNumOutstandingTasks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает GetNumOutstandingTasks()
```

<a id="sym-1325456"></a>

## FDistanceFieldAsyncQueue::FinishAllCompilation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 587 · function

```
void FDistanceFieldAsyncQueue::FinishAllCompilation()
```

Передаёт управление BlockUntilAllBuildsComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает BlockUntilAllBuildsComplete()
```

<a id="sym-1325457"></a>

## FDistanceFieldAsyncQueue::FinishCompilationForObjects

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 592 · function

```
void FDistanceFieldAsyncQueue::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 592–616

```
594 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::FinishCompilationForObjects)
596 Объявляет — TSet<UStaticMesh*> StaticMeshes;
597 Перебор — for (UObject* Object : InObjects)
599   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
601     Вызывает StaticMeshes.Add(StaticMesh)
603   Иначе
603     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Object))
605       Если (StaticMeshComponent->GetStaticMesh())
607         Вызывает StaticMeshes.Add(StaticMeshComponent->GetStaticMesh())
612 Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
614   Вызывает BlockUntilBuildComplete(StaticMesh, false)
```

<a id="sym-1325458"></a>

## FDistanceFieldAsyncQueue::MarkCompilationAsCanceled

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 618 · function

```
void FDistanceFieldAsyncQueue::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

AST · строки 618–646

```
620 Объявляет — TSet<UStaticMesh*> StaticMeshes;
621 Перебор — for (UObject* Object : InObjects)
623   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
625     Вызывает StaticMeshes.Add(StaticMesh)
629 Если (StaticMeshes.Num())
631   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::MarkCompilationAsCanceled)
633   Вызывает CancelAndDeleteTaskByPredicate( [&StaticMeshes](FAsyncDistanceFieldTask* Task) { // Mark canceled is only a hint and should be non-blocking so only remove or cancel tasks that are either not started or already finished. if (Task->AsyncTask == nullptr || Task->AsyncTask->IsDone()) { return StaticMeshes.Contains(Task->GenerateSource) || StaticMeshes.Contains(Task->StaticMesh); } return false; } )
```

<a id="sym-1325459"></a>

## FDistanceFieldAsyncQueue::MarkCompilationAsCanceled::__anonecaf7b9c0402

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 635 · function

```
FDistanceFieldAsyncQueue::MarkCompilationAsCanceled::__anonecaf7b9c0402(FAsyncDistanceFieldTask* Task)
```

Лямбда AST · строки 635–643

```
634 Захват лямбды — [&StaticMeshes]
637 Если (Task->AsyncTask == nullptr || Task->AsyncTask->IsDone())
639   Возвращает StaticMeshes.Contains(Task->GenerateSource) || StaticMeshes.Contains(Task->StaticMesh)
642 Возвращает false
```

<a id="sym-1325460"></a>

## FDistanceFieldAsyncQueue::IsTaskInvalid

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 648 · function

```
bool FDistanceFieldAsyncQueue::IsTaskInvalid(FAsyncDistanceFieldTask * Task) const
```

AST · строки 648–651

```
650 Возвращает (Task->StaticMesh && Task->StaticMesh->IsUnreachable()) || (Task->GenerateSource && Task->GenerateSource->IsUnreachable())
```

<a id="sym-1325461"></a>

## FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 653 · function

```
void FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate(TFunctionRef<bool (FAsyncDistanceFieldTask *)> InShouldCancelPredicate)
```

AST · строки 653–685

```
655 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate)
657 Объявляет — FScopeLock Lock(&CriticalSection);
659 Если (ReferencedTasks.Num() || PendingTasks.Num() || CompletedTasks.Num())
661   Объявляет — TSet<FAsyncDistanceFieldTask*> Removed;
663   Объявляет — auto RemoveByPredicate = [&InShouldCancelPredicate, &Removed](TSet<FAsyncDistanceFieldTask*>& Tasks) { for (auto It = Tasks.CreateIterator(); It; ++It) { FAsyncDistanceFieldTask* Task = *It; if (InShouldCancelPredicate(Task)) { Removed.Add(Task); It.RemoveCurrent(); } } };
677   Вызывает RemoveByPredicate(PendingTasks)
678   Вызывает RemoveByPredicate(ReferencedTasks)
679   Вызывает RemoveByPredicate(CompletedTasks)
681   Вызывает Lock.Unlock()
683   Вызывает CancelAndDeleteTask(Removed)
```

<a id="sym-1325462"></a>

## FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate::__anonecaf7b9c0502

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 665 · function

```
FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate::__anonecaf7b9c0502(TSet<FAsyncDistanceFieldTask*>& Tasks)
```

Лямбда AST · строки 665–675

```
664 Захват лямбды — [&InShouldCancelPredicate, &Removed]
666 Цикл — for (auto It = Tasks.CreateIterator(); It; ++It)
668   Объявляет — FAsyncDistanceFieldTask* Task = *It;
669   Если (InShouldCancelPredicate(Task))
671     Вызывает Removed.Add(Task)
672     Вызывает It.RemoveCurrent()
```

<a id="sym-1325463"></a>

## FDistanceFieldAsyncQueue::CancelAndDeleteTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 687 · function

```
void FDistanceFieldAsyncQueue::CancelAndDeleteTask(const TSet<FAsyncDistanceFieldTask * > & Tasks)
```

AST · строки 687–729

```
689 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::CancelAndDeleteTask)
693 Перебор — for (FAsyncDistanceFieldTask* Task : Tasks)
695   Если (Task->AsyncTask)
697     Вызывает Task->AsyncTask->Cancel()
701 Перебор — for (FAsyncDistanceFieldTask* Task : Tasks)
703   Если (Task->AsyncTask)
705     Вызывает Task->AsyncTask->EnsureCompletion()
706     Вызывает Task->AsyncTask.Reset()
710 Перебор — for (FAsyncDistanceFieldTask* Task : Tasks)
712   Если (Task->GeneratedVolumeData != nullptr)
715     Вызывает BeginCleanup(Task->GeneratedVolumeData)
718   Ветка препроцессора — #if DO_GUARD_SLOW
720     Объявляет — FScopeLock Lock(&CriticalSection);
721     Вызывает check(!PendingTasks.Contains(Task))
722     Вызывает check(!ReferencedTasks.Contains(Task))
723     Вызывает check(!CompletedTasks.Contains(Task))
727   Операция — delete Task
```

<a id="sym-1325464"></a>

## FDistanceFieldAsyncQueue::StartBackgroundTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 731 · function

```
void FDistanceFieldAsyncQueue::StartBackgroundTask(FAsyncDistanceFieldTask * Task)
```

AST · строки 731–757

```
733 Вызывает check(Task->AsyncTask == nullptr)
734 Записывает в Task->AsyncTask значение MakeUnique<FAsyncTask<FAsyncDistanceFieldTaskWorker>>(*Task)
736 Объявляет — int64 RequiredMemory = -1;
738 Ветка препроцессора — #if WITH_EDITOR
739   Если (CVarDistanceFieldsEstimate.GetValueOnAnyThread())
741     Объявляет — const FStaticMeshLODResources& LODModel = Task->GenerateSource->GetRenderData()->LODResources[0];
743     Объявляет — FMeshDataForDerivedDataTask MeshData;
744     Записывает в MeshData.SourceMeshData значение &Task->SourceMeshData
745     Записывает в MeshData.LODModel значение &LODModel
746     Записывает в MeshData.SectionData значение Task->SectionData
747     Записывает в MeshData.Bounds значение (FBoxSphereBounds3f)Task->GenerateSource->GetRenderData()->Bounds
750     Записывает в RequiredMemory значение MeshUtilities.load(std::memory_order_relaxed)->MemoryForGenerateSignedDistanceFieldVolumeData( MeshData, Task->DistanceFieldResolutionScale)
756 Вызывает Task->AsyncTask->StartBackgroundTask(ThreadPool.Get(), EQueuedWorkPriority::Lowest, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("DistanceField") )
```

<a id="sym-1325465"></a>

## FDistanceFieldAsyncQueue::ProcessPendingTasks

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 759 · function

```
void FDistanceFieldAsyncQueue::ProcessPendingTasks()
```

AST · строки 759–774

```
761 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::ProcessPendingTasks)
763 Объявляет — FScopeLock Lock(&CriticalSection);
765 Цикл — for (auto It = PendingTasks.CreateIterator(); It; ++It)
767   Объявляет — FAsyncDistanceFieldTask* Task = *It;
768   Если ((Task->GenerateSource == nullptr || !Task->GenerateSource->IsCompiling()) && (Task->StaticMesh == nullptr || !Task->StaticMesh->IsCompiling()))
770     Вызывает StartBackgroundTask(Task)
771     Вызывает It.RemoveCurrent()
```

<a id="sym-1325466"></a>

## FDistanceFieldAsyncQueue::ProcessPendingTasksForMesh

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 776 · function

```
void FDistanceFieldAsyncQueue::ProcessPendingTasksForMesh(const UStaticMesh * InStaticMesh)
```

AST · строки 776–793

```
778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::ProcessPendingTasksForMesh)
780 Объявляет — FScopeLock Lock(&CriticalSection);
782 Цикл — for (auto It = PendingTasks.CreateIterator(); It; ++It)
784   Объявляет — FAsyncDistanceFieldTask* Task = *It;
785   Если ((Task->StaticMesh == InStaticMesh || Task->GenerateSource == InStaticMesh) && (Task->GenerateSource == nullptr || !Task->GenerateSource->IsCompiling()) && (Task->StaticMesh == nullptr || !Task->StaticMesh->IsCompiling()))
789     Вызывает StartBackgroundTask(Task)
790     Вызывает It.RemoveCurrent()
```

<a id="sym-1325467"></a>

## FDistanceFieldAsyncQueue::AddTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 795 · function

```
void FDistanceFieldAsyncQueue::AddTask(FAsyncDistanceFieldTask * Task)
```

AST · строки 795–841

```
797 Ветка препроцессора — #if WITH_EDITOR
800   Если (IsTaskInvalid(Task))
802     Вызывает CancelAndDeleteTask({Task})
803     Завершает вызов без значения
807   Если (!MeshUtilities.load(std::memory_order_relaxed))
809     Вызывает MeshUtilities.store(&FModuleManager::Get().LoadModuleChecked<IMeshUtilities>(TEXT("MeshUtilities")), std::memory_order_relaxed)
812   Объявляет — const bool bUseAsyncBuild = GUseAsyncDistanceFieldBuildQueue || !IsInGameThread();
813   Объявляет — const bool bIsCompiling = (Task->GenerateSource && Task->GenerateSource->IsCompiling()) || (Task->StaticMesh && Task->StaticMesh->IsCompiling());
817   Объявляет — FScopeLock Lock(&CriticalSection);
818   Вызывает check(!CompletedTasks.Contains(Task))
819   Вызывает ReferencedTasks.Add(Task)
822   Если (bIsCompiling)
824     Вызывает PendingTasks.Add(Task)
826   Иначе
826     Если (bUseAsyncBuild)
830       Вызывает StartBackgroundTask(Task)
834   Если (!bIsCompiling && !bUseAsyncBuild)
836     Вызывает Build(Task)
838   Ветка препроцессора — #else
839     Вызывает UE_LOGF(LogStaticMesh,Fatal,"Tried to build a distance field without editor support (this should have been done during cooking)")
```

<a id="sym-1325468"></a>

## FDistanceFieldAsyncQueue::CancelBuild

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 843 · function

```
void FDistanceFieldAsyncQueue::CancelBuild(UStaticMesh * InStaticMesh)
```

Передаёт управление CancelBuilds с аргументами { InStaticMesh }. Сам вызов записан как отдельная инструкция.

AST · строки 843–846

```
845 Вызывает CancelBuilds({ InStaticMesh })
```

<a id="sym-1325469"></a>

## FDistanceFieldAsyncQueue::CancelBuilds

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 848 · function

```
void FDistanceFieldAsyncQueue::CancelBuilds(const TSet<UStaticMesh * > & InStaticMeshes)
```

AST с фрагментами · строки 848–858

```
850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::CancelBuilds)
852 Вызывает CancelAndDeleteTaskByPredicate( [&InStaticMeshes](FAsyncDistanceFieldTask* Task) { return InStaticMeshes.Contains(Task->GenerateSource) || InStaticMeshes.Contains(Task->StaticMesh); } )
```

<a id="sym-1325470"></a>

## FDistanceFieldAsyncQueue::CancelBuilds::__anonecaf7b9c0602

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 854 · function

```
FDistanceFieldAsyncQueue::CancelBuilds::__anonecaf7b9c0602(FAsyncDistanceFieldTask* Task)
```

Лямбда AST · строки 854–856

```
853 Захват лямбды — [&InStaticMeshes]
855 Возвращает InStaticMeshes.Contains(Task->GenerateSource) || InStaticMeshes.Contains(Task->StaticMesh)
```

<a id="sym-1325471"></a>

## FDistanceFieldAsyncQueue::CancelAllOutstandingBuilds

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 860 · function

```
void FDistanceFieldAsyncQueue::CancelAllOutstandingBuilds()
```

AST с фрагментами · строки 860–872

```
862 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::CancelAllOutstandingBuilds)
864 Объявляет — TSet<FAsyncDistanceFieldTask*> OutstandingTasks;
866 Объявляет — FScopeLock Lock(&CriticalSection);
867 Вызывает PendingTasks.Reset()
868 Записывает в OutstandingTasks значение MoveTemp(ReferencedTasks)
871 Вызывает CancelAndDeleteTask(OutstandingTasks)
```

<a id="sym-1325472"></a>

## FDistanceFieldAsyncQueue::RescheduleBackgroundTask

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 874 · function

```
void FDistanceFieldAsyncQueue::RescheduleBackgroundTask(FAsyncDistanceFieldTask * InTask,EQueuedWorkPriority InPriority)
```

AST · строки 874–880

```
876 Если (InTask->AsyncTask && InTask->AsyncTask->GetPriority() != InPriority)
878   Вызывает InTask->AsyncTask->Reschedule(GThreadPool, InPriority)
```

<a id="sym-1325473"></a>

## FDistanceFieldAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 882 · function

```
int32 FDistanceFieldAsyncQueue::GetNumOutstandingTasks(const UStaticMesh * InStaticMesh) const
```

AST · строки 882–903

```
884 Объявляет — FScopeLock Lock(&CriticalSection);
887 Если (!ReferencedTasks.Num())
889   Возвращает 0
892 Объявляет — int32 Count = 0;
893 Цикл — for (auto It = ReferencedTasks.CreateConstIterator(); It; ++It)
895   Объявляет — const FAsyncDistanceFieldTask* Task = *It;
896   Если (InStaticMesh == Task->GenerateSource || InStaticMesh == Task->StaticMesh)
898     Операция — ++Count
902 Возвращает Count
```

<a id="sym-1325474"></a>

## FDistanceFieldAsyncQueue::BlockUntilBuildComplete

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 905 · function

```
void FDistanceFieldAsyncQueue::BlockUntilBuildComplete(UStaticMesh * StaticMesh,bool bWarnIfBlocked)
```

AST с фрагментами · строки 905–991

```
907 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::BlockUntilBuildComplete)
912 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = DistanceFieldCookStats::UsageStats.TimeAsyncWait())
912 Операция — ;
913 Вызывает COOK_STAT(Timer.TrackCyclesOnly())
914 Объявляет — bool bReferenced = false;
915 Объявляет — bool bHadToBlock = false;
916 Объявляет — double StartTime = 0;
918 Объявляет — TSet<UStaticMesh*> RequiredFinishCompilation;
919 Тело цикла — do
921   Вызывает ProcessAsyncTasksForMesh(StaticMesh)
923   Записывает в bReferenced значение false
924   Вызывает RequiredFinishCompilation.Reset()
928   Объявляет — FScopeLock Lock(&CriticalSection);
929   Перебор — for (FAsyncDistanceFieldTask* Task : ReferencedTasks)
931     Если (Task->StaticMesh == StaticMesh || Task->GenerateSource == StaticMesh)
934       Записывает в bReferenced значение true
938       Ветка препроцессора — #if WITH_EDITOR
940         Если (Task->GenerateSource != nullptr && Task->GenerateSource->IsCompiling())
943           Вызывает RequiredFinishCompilation.Add(Task->GenerateSource)
946         Если (Task->StaticMesh != nullptr && Task->StaticMesh->IsCompiling())
949           Вызывает RequiredFinishCompilation.Add(Task->StaticMesh)
953       Вызывает RescheduleBackgroundTask(Task, EQueuedWorkPriority::Blocking)
958   Ветка препроцессора — #if WITH_EDITOR
961     Если (RequiredFinishCompilation.Num())
963       Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(RequiredFinishCompilation.Array())
967   Если (bReferenced)
969     Если (!bHadToBlock)
971       Записывает в StartTime значение FPlatformTime::Seconds()
974     Записывает в bHadToBlock значение true
975     Вызывает FPlatformProcess::Sleep(.01f)
919 Условие продолжения — (bReferenced)
980 Если (bHadToBlock && bWarnIfBlocked #if WITH_EDITOR && !FAutomationTestFramework::Get().GetCurrentTest() // HACK - Don't output this warning during automation test #endif )
987   Вызывает UE_LOGF(LogStaticMesh, Display, "Main thread blocked for %.3fs for async distance field build of %ls to complete!  This can happen if the mesh is rebuilt excessively.", (float)(FPlatformTime::Seconds() - StartTime), *StaticMesh->GetName())
```

<a id="sym-1325475"></a>

## FDistanceFieldAsyncQueue::BlockUntilAllBuildsComplete

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 993 · function

```
void FDistanceFieldAsyncQueue::BlockUntilAllBuildsComplete()
```

AST с фрагментами · строки 993–1019

```
995 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::BlockUntilAllBuildsComplete)
996 Цикл с условием — while (true)
998   Ветка препроцессора — #if WITH_EDITOR
999     Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
1003   Объявляет — FScopeLock Lock(&CriticalSection);
1004   Перебор — for (FAsyncDistanceFieldTask* Task : ReferencedTasks)
1006     Вызывает RescheduleBackgroundTask(Task, EQueuedWorkPriority::Blocking)
1010   Вызывает ProcessAsyncTasks()
1012   Если (GetNumOutstandingTasks() <= 0)
1014     Выходит из ближайшего цикла или switch — break;
1017   Вызывает FPlatformProcess::Sleep(.01f)
```

<a id="sym-1325476"></a>

## FDistanceFieldAsyncQueue::Build

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1021 · function

```
void FDistanceFieldAsyncQueue::Build(FAsyncDistanceFieldTask * Task)
```

AST · строки 1021–1083

```
1023 Ветка препроцессора — #if WITH_EDITOR
1025   Если (Task->StaticMesh && Task->GenerateSource)
1027     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::Build)
1029     Объявляет — const FStaticMeshLODResources& LODModel = Task->GenerateSource->GetRenderData()->LODResources[0];
1031     Объявляет — FMeshDataForDerivedDataTask MeshData;
1032     Записывает в MeshData.SourceMeshData значение &Task->SourceMeshData
1033     Записывает в MeshData.LODModel значение &LODModel
1034     Записывает в MeshData.SectionData значение Task->SectionData
1035     Записывает в MeshData.Bounds значение (FBoxSphereBounds3f)Task->GenerateSource->GetRenderData()->Bounds
1036     Записывает в MeshData.Parts значение Task->PartData
1037     Если (!MeshData.Parts.IsEmpty())
1039       Записывает в MeshData.Nodes значение Task->GenerateSource->GetNaniteSettings().NaniteAssemblyData.Nodes
1042     Вызывает MeshUtilities.load(std::memory_order_relaxed)->GenerateSignedDistanceFieldVolumeData( Task->StaticMesh->GetName(), MeshData, Task->DistanceFieldResolutionScale, Task->bGenerateDistanceFieldAsIfTwoSided, *Task->GeneratedVolumeData)
1050     Объявляет — FAsyncCardRepresentationTask* CardTask = BeginCacheMeshCardRepresentationInternal( Task->StaticMesh, *Task->StaticMesh->GetRenderData(), Task->DDCKey, MoveTemp(Task->SourceMeshData), MoveTemp(Task->PartData), Task->GeneratedVolumeData);
1058     Если (CardTask)
1061       Если (IsRunningCookCommandlet())
1063         Вызывает GCardRepresentationAsyncQueue->RunImmediateTask(CardTask)
1065       Иначе
1067         Вызывает GCardRepresentationAsyncQueue->AddTask(CardTask)
1071     Записывает в Task->bGeneratedCardRepresentation значение true
1075   Объявляет — FScopeLock Lock(&CriticalSection);
1077   Если (ReferencedTasks.Contains(Task))
1079     Вызывает CompletedTasks.Add(Task)
```

<a id="sym-1325477"></a>

## FDistanceFieldAsyncQueue::ProcessAsyncTasks

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1085 · function

```
void FDistanceFieldAsyncQueue::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 1085–1128

```
1087 Ветка препроцессора — #if WITH_EDITOR
1088   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::ProcessAsyncTasks)
1090   Вызывает ProcessPendingTasks()
1092   Объявляет — FObjectCacheContextScope ObjectCacheScope;
1093   Объявляет — const double MaxProcessingTime = 0.016f;
1094   Объявляет — double StartTime = FPlatformTime::Seconds();
1095   Объявляет — bool bMadeProgress = false;
1096   Цикл с условием — while (!bLimitExecutionTime || (FPlatformTime::Seconds() - StartTime) < MaxProcessingTime)
1098     Объявляет — FAsyncDistanceFieldTask* Task = nullptr;
1100     Объявляет — FScopeLock Lock(&CriticalSection);
1101     Если (CompletedTasks.Num() > 0)
1104       Объявляет — auto Iterator = CompletedTasks.CreateIterator();
1105       Записывает в Task значение *Iterator
1106       Вызывает Iterator.RemoveCurrent()
1108       Вызывает verify(ReferencedTasks.Remove(Task))
1112     Если (Task == nullptr)
1114       Выходит из ближайшего цикла или switch — break;
1116     Записывает в bMadeProgress значение true
1118     Вызывает FinalizeAsyncTask(Task, ObjectCacheScope)
1120     Операция — delete Task
1123   Если (bMadeProgress)
1125     Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1325478"></a>

## FDistanceFieldAsyncQueue::ProcessAsyncTasksForMesh

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1130 · function

```
void FDistanceFieldAsyncQueue::ProcessAsyncTasksForMesh(const UStaticMesh * InStaticMesh,bool bLimitExecutionTime)
```

AST · строки 1130–1177

```
1132 Ветка препроцессора — #if WITH_EDITOR
1133   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDistanceFieldAsyncQueue::ProcessAsyncTasksForMesh)
1135   Вызывает ProcessPendingTasksForMesh(InStaticMesh)
1137   Объявляет — FObjectCacheContextScope ObjectCacheScope;
1138   Объявляет — const double MaxProcessingTime = 0.016f;
1139   Объявляет — double StartTime = FPlatformTime::Seconds();
1140   Объявляет — bool bMadeProgress = false;
1141   Цикл с условием — while (!bLimitExecutionTime || (FPlatformTime::Seconds() - StartTime) < MaxProcessingTime)
1143     Объявляет — FAsyncDistanceFieldTask* Task = nullptr;
1146     Объявляет — FScopeLock Lock(&CriticalSection);
1147     Цикл — for (auto CompletedTaskIt = CompletedTasks.CreateIterator(); CompletedTaskIt; ++CompletedTaskIt)
1149       Объявляет — FAsyncDistanceFieldTask* TaskToCheck = *CompletedTaskIt;
1151       Если (TaskToCheck != nullptr && (TaskToCheck->StaticMesh == InStaticMesh || TaskToCheck->GenerateSource == InStaticMesh))
1153         Записывает в Task значение TaskToCheck
1154         Вызывает CompletedTaskIt.RemoveCurrent()
1155         Вызывает verify(ReferencedTasks.Remove(Task))
1156         Выходит из ближайшего цикла или switch — break;
1161     Если (Task == nullptr)
1163       Выходит из ближайшего цикла или switch — break;
1165     Записывает в bMadeProgress значение true
1167     Вызывает FinalizeAsyncTask(Task, ObjectCacheScope)
1169     Операция — delete Task
1172   Если (bMadeProgress)
1174     Вызывает Notification->Update(GetNumRemainingAssets())
```

<a id="sym-1325479"></a>

## FDistanceFieldAsyncQueue::Shutdown

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1179 · function

```
void FDistanceFieldAsyncQueue::Shutdown()
```

AST · строки 1179–1185

```
1181 Вызывает CancelAllOutstandingBuilds()
1183 Вызывает UE_LOGF(LogStaticMesh, Log, "Abandoning remaining async distance field tasks for shutdown")
1184 Вызывает ThreadPool.Reset()
```

<a id="sym-1325480"></a>

## FLandscapeTextureAtlas::FLandscapeTextureAtlas

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1187 · function

```
FLandscapeTextureAtlas::FLandscapeTextureAtlas(ESubAllocType InSubAllocType)
```

AST · строки 1187–1191

```
1188 Инициализирует — : MaxDownSampleLevel(0) , Generation(0) , SubAllocType(InSubAllocType)
1191 Пустое тело функции.
```

<a id="sym-1325481"></a>

## FLandscapeTextureAtlas::InitializeIfNeeded

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1193 · function

```
void FLandscapeTextureAtlas::InitializeIfNeeded()
```

AST · строки 1193–1233

```
1195 Объявляет — const bool bHeight = SubAllocType == SAT_Height;
1196 Объявляет — const uint32 LocalTileSize = bHeight ? GHeightFieldAtlasTileSize : GHFVisibilityAtlasTileSize;
1197 Объявляет — const uint32 LocalDimInTiles = bHeight ? GHeightFieldAtlasDimInTiles : GHFVisibilityAtlasDimInTiles;
1198 Объявляет — const uint32 LocalDownSampleLevel = bHeight ? GHeightFieldAtlasDownSampleLevel : GHFVisibilityAtlasDownSampleLevel;
1200 Если (!AtlasTextureRHI || AddrSpaceAllocator.TileSize != LocalTileSize || AddrSpaceAllocator.DimInTiles != LocalDimInTiles || MaxDownSampleLevel != LocalDownSampleLevel)
1205   Вызывает AddrSpaceAllocator.Init(LocalTileSize, 1, LocalDimInTiles)
1207   Цикл — for (int32 Idx = 0; Idx < PendingStreamingTextures.Num(); ++Idx)
1209     Объявляет — UTexture2D* Texture = PendingStreamingTextures[Idx];
1210     Записывает в Texture->bForceMiplevelsToBeResident значение false
1212   Вызывает PendingStreamingTextures.Empty()
1214   Цикл — for (TSet<FAllocation>::TConstIterator It(CurrentAllocations); It; ++It)
1216     Вызывает check(!PendingAllocations.Contains(*It))
1217     Вызывает PendingAllocations.Add(*It)
1220   Вызывает CurrentAllocations.Reset()
1222   Объявляет — const uint32 SizeX = AddrSpaceAllocator.DimInTexels;
1223   Объявляет — const uint32 SizeY = AddrSpaceAllocator.DimInTexels;
1224   Объявляет — const ETextureCreateFlags Flags = TexCreate_ShaderResource | TexCreate_UAV;
1225   Объявляет — const EPixelFormat Format = bHeight ? PF_R8G8 : PF_G8;
1226   Объявляет — const TCHAR* Name = bHeight ? TEXT("HeightFieldAtlas") : TEXT("VisibilityAtlas");
1228   Записывает в AtlasTextureRHI значение AllocatePooledTexture(FRDGTextureDesc::Create2D(FIntPoint(SizeX, SizeY), Format, FClearValueBinding::None, Flags), Name)
1230   Записывает в MaxDownSampleLevel значение LocalDownSampleLevel
1231   Операция — ++Generation
```

<a id="sym-1325482"></a>

## FLandscapeTextureAtlas::AddAllocation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1235 · function

```
void FLandscapeTextureAtlas::AddAllocation(UTexture2D * Texture,uint32 VisibilityChannel)
```

AST · строки 1235–1262

```
1237 Вызывает check(Texture)
1239 Объявляет — FAllocation* Found = CurrentAllocations.Find(Texture);
1240 Если (Found)
1242   Операция — ++Found->RefCount
1243   Завершает вызов без значения
1246 Записывает в Found значение FailedAllocations.Find(Texture)
1247 Если (Found)
1249   Операция — ++Found->RefCount
1250   Завершает вызов без значения
1253 Записывает в Found значение PendingAllocations.Find(Texture)
1254 Если (Found)
1256   Операция — ++Found->RefCount
1258 Иначе
1260   Вызывает PendingAllocations.Add(FAllocation(Texture, VisibilityChannel))
```

<a id="sym-1325483"></a>

## FLandscapeTextureAtlas::RemoveAllocation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1264 · function

```
void FLandscapeTextureAtlas::RemoveAllocation(UTexture2D * Texture)
```

AST · строки 1264–1302

```
1266 Объявляет — FSetElementId Id = PendingAllocations.FindId(Texture);
1267 Если (Id.IsValidId())
1269   Вызывает check(PendingAllocations[Id].RefCount)
1270   Если (!--PendingAllocations[Id].RefCount)
1272     Вызывает check(!PendingStreamingTextures.Contains(Texture))
1273     Вызывает PendingAllocations.Remove(Id)
1275   Завершает вызов без значения
1278 Записывает в Id значение FailedAllocations.FindId(Texture)
1279 Если (Id.IsValidId())
1281   Вызывает check(FailedAllocations[Id].RefCount)
1282   Если (!--FailedAllocations[Id].RefCount)
1284     Вызывает check(!PendingStreamingTextures.Contains(Texture))
1285     Вызывает FailedAllocations.Remove(Id)
1287   Завершает вызов без значения
1290 Записывает в Id значение CurrentAllocations.FindId(Texture)
1291 Если (Id.IsValidId())
1293   Объявляет — FAllocation& Allocation = CurrentAllocations[Id];
1294   Вызывает check(Allocation.RefCount && Allocation.Handle != INDEX_NONE)
1295   Если (!--Allocation.RefCount)
1297     Вызывает AddrSpaceAllocator.Free(Allocation.Handle)
1298     Вызывает PendingStreamingTextures.Remove(Texture)
1299     Вызывает CurrentAllocations.Remove(Id)
```

<a id="sym-1325484"></a>

## FUploadLandscapeTextureToAtlasCS::SHADER_PARAMETER

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1308 · prototype

```
FSharedParameters, FUploadLandscapeTextureToAtlasCS::SHADER_PARAMETER(FUintVector4,UpdateRegionOffsetAndSize)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1325485"></a>

## FUploadLandscapeTextureToAtlasCS::FUploadLandscapeTextureToAtlasCS

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1317 · function

```
FUploadLandscapeTextureToAtlasCS::FUploadLandscapeTextureToAtlasCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1317–1319

```
1318 Инициализирует — : FGlobalShader(Initializer)
1319 Пустое тело функции.
```

<a id="sym-1325486"></a>

## FUploadLandscapeTextureToAtlasCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1321 · function

```
bool FUploadLandscapeTextureToAtlasCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 1321–1324

```
1323 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && ShouldCompileDistanceFieldShaders(Parameters.Platform)
```

<a id="sym-1325487"></a>

## FUploadLandscapeTextureToAtlasCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1326 · function

```
void FUploadLandscapeTextureToAtlasCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 1326–1331

```
1328 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
1329 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEX"), ThreadGroupSizeX)
1330 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUP_SIZEY"), ThreadGroupSizeY)
```

<a id="sym-1325488"></a>

## FUploadHeightFieldToAtlasCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1339 · prototype

```
FUploadHeightFieldToAtlasCS::DECLARE_GLOBAL_SHADER(FUploadHeightFieldToAtlasCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1325489"></a>

## FUploadHeightFieldToAtlasCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1340 · prototype

```
FUploadHeightFieldToAtlasCS::SHADER_USE_PARAMETER_STRUCT(FUploadHeightFieldToAtlasCS,FUploadLandscapeTextureToAtlasCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1325490"></a>

## FUploadVisibilityToAtlasCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1354 · prototype

```
FUploadVisibilityToAtlasCS::DECLARE_GLOBAL_SHADER(FUploadVisibilityToAtlasCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1325491"></a>

## FUploadVisibilityToAtlasCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1355 · prototype

```
FUploadVisibilityToAtlasCS::SHADER_USE_PARAMETER_STRUCT(FUploadVisibilityToAtlasCS,FUploadLandscapeTextureToAtlasCS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1325492"></a>

## FLandscapeTextureAtlas::CalculateDownSampleLevel

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1368 · function

```
uint32 FLandscapeTextureAtlas::CalculateDownSampleLevel(uint32 SizeX,uint32 SizeY) const
```

AST · строки 1368–1384

```
1370 Объявляет — const uint32 TileSize = AddrSpaceAllocator.TileSize;
1372 Цикл — for (uint32 CurLevel = 0; CurLevel <= MaxDownSampleLevel; ++CurLevel)
1374   Объявляет — const uint32 DownSampledSizeX = SizeX >> CurLevel;
1375   Объявляет — const uint32 DownSampledSizeY = SizeY >> CurLevel;
1377   Если (DownSampledSizeX <= TileSize && DownSampledSizeY <= TileSize)
1379     Возвращает CurLevel
1383 Возвращает MaxDownSampleLevel
```

<a id="sym-1325493"></a>

## FLandscapeTextureAtlas::UpdateAllocations

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1386 · function

```
void FLandscapeTextureAtlas::UpdateAllocations(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1386–1539

```
1389 Вызывает check(GraphBuilder.RHICmdList.GetGPUMask() == FRHIGPUMask::All())
1391 Вызывает InitializeIfNeeded()
1393 Объявляет — TArray<FPendingUpload, TInlineAllocator<8>> PendingUploads;
1395 Объявляет — auto AllocSortPred = [](const FAllocation& A, const FAllocation& B) { const int32 SizeA = FMath::Max(A.SourceTexture->GetSizeX(), A.SourceTexture->GetSizeY()); const int32 SizeB = FMath::Max(B.SourceTexture->GetSizeX(), B.SourceTexture->GetSizeY()); return SizeA < SizeB; };
1402 Цикл — for (int32 Idx = 0; Idx < PendingStreamingTextures.Num(); ++Idx)
1404   Объявляет — UTexture2D* SourceTexture = PendingStreamingTextures[Idx];
1405   Объявляет — const uint32 SizeX = SourceTexture->GetSizeX();
1406   Объявляет — const uint32 SizeY = SourceTexture->GetSizeY();
1407   Объявляет — const uint32 DownSampleLevel = CalculateDownSampleLevel(SizeX, SizeY);
1408   Объявляет — const uint32 NumMissingMips = SourceTexture->GetNumMips() - SourceTexture->GetNumResidentMips();
1410   Если (NumMissingMips <= DownSampleLevel)
1412     Записывает в SourceTexture->bForceMiplevelsToBeResident значение false
1413     Объявляет — const uint32 SourceMipBias = DownSampleLevel - NumMissingMips;
1414     Объявляет — const FAllocation* Allocation = CurrentAllocations.Find(SourceTexture);
1415     Вызывает check(Allocation && Allocation->Handle != INDEX_NONE)
1416     Объявляет — const uint32 VisibilityChannel = Allocation->VisibilityChannel;
1417     Вызывает PendingUploads.Emplace(SourceTexture, SizeX >> DownSampleLevel, SizeY >> DownSampleLevel, SourceMipBias, Allocation->Handle, VisibilityChannel)
1418     Вызывает PendingStreamingTextures.RemoveAtSwap(Idx--)
1422 Если (PendingAllocations.Num())
1424   Вызывает PendingAllocations.Sort(AllocSortPred)
1425   Объявляет — bool bAllocFailed = false;
1427   Цикл — for (TSet<FAllocation>::TConstIterator It(PendingAllocations); It; ++It)
1429     Объявляет — FAllocation TmpAllocation = *It;
1431     Если (!bAllocFailed)
1433       Объявляет — UTexture2D* SourceTexture = TmpAllocation.SourceTexture;
1434       Объявляет — const uint32 SizeX = SourceTexture->GetSizeX();
1435       Объявляет — const uint32 SizeY = SourceTexture->GetSizeY();
1436       Объявляет — const uint32 DownSampleLevel = CalculateDownSampleLevel(SizeX, SizeY);
1437       Объявляет — const uint32 DownSampledSizeX = SizeX >> DownSampleLevel;
1438       Объявляет — const uint32 DownSampledSizeY = SizeY >> DownSampleLevel;
1439       Объявляет — const uint32 Handle = AddrSpaceAllocator.Alloc(DownSampledSizeX, DownSampledSizeY);
1440       Объявляет — const uint32 VisibilityChannel = TmpAllocation.VisibilityChannel;
1442       Если (Handle == INDEX_NONE)
1444         Вызывает FailedAllocations.Add(TmpAllocation)
1445         Записывает в bAllocFailed значение true
1446         Переходит к следующей итерации — continue;
1449       Объявляет — const uint32 NumMissingMips = SourceTexture->GetNumMips() - SourceTexture->GetNumResidentMips();
1450       Объявляет — const uint32 SourceMipBias = NumMissingMips > DownSampleLevel ? 0 : DownSampleLevel - NumMissingMips;
1452       Если (NumMissingMips > DownSampleLevel)
1454         Записывает в SourceTexture->bForceMiplevelsToBeResident значение true
1455         Вызывает check(!PendingStreamingTextures.Contains(SourceTexture))
1456         Вызывает PendingStreamingTextures.Add(SourceTexture)
1459       Записывает в TmpAllocation.Handle значение Handle
1460       Вызывает CurrentAllocations.Add(TmpAllocation)
1461       Вызывает PendingUploads.Emplace(SourceTexture, DownSampledSizeX, DownSampledSizeY, SourceMipBias, Handle, VisibilityChannel)
1463     Иначе
1465       Вызывает FailedAllocations.Add(TmpAllocation)
1469   Если (bAllocFailed)
1471     Вызывает FailedAllocations.Sort(AllocSortPred)
1473   Вызывает PendingAllocations.Empty()
1476 Если (FailedAllocations.Num())
1478   Цикл — for (TSet<FAllocation>::TIterator It(FailedAllocations); It; ++It)
1480     Объявляет — FAllocation TmpAllocation = *It;
1481     Объявляет — UTexture2D* SourceTexture = TmpAllocation.SourceTexture;
1482     Объявляет — const uint32 SizeX = SourceTexture->GetSizeX();
1483     Объявляет — const uint32 SizeY = SourceTexture->GetSizeY();
1484     Объявляет — const uint32 DownSampleLevel = CalculateDownSampleLevel(SizeX, SizeY);
1485     Объявляет — const uint32 DownSampledSizeX = SizeX >> DownSampleLevel;
1486     Объявляет — const uint32 DownSampledSizeY = SizeY >> DownSampleLevel;
1487     Объявляет — const uint32 Handle = AddrSpaceAllocator.Alloc(DownSampledSizeX, DownSampledSizeY);
1488     Объявляет — const uint32 VisibilityChannel = TmpAllocation.VisibilityChannel;
1490     Если (Handle == INDEX_NONE)
1492       Выходит из ближайшего цикла или switch — break;
1495     Объявляет — const uint32 NumMissingMips = SourceTexture->GetNumMips() - SourceTexture->GetNumResidentMips();
1496     Объявляет — const uint32 SourceMipBias = NumMissingMips > DownSampleLevel ? 0 : DownSampleLevel - NumMissingMips;
1498     Если (NumMissingMips > DownSampleLevel)
1500       Записывает в SourceTexture->bForceMiplevelsToBeResident значение true
1501       Вызывает check(!PendingStreamingTextures.Contains(SourceTexture))
1502       Вызывает PendingStreamingTextures.Add(SourceTexture)
1505     Записывает в TmpAllocation.Handle значение Handle
1506     Вызывает CurrentAllocations.Add(TmpAllocation)
1507     Вызывает PendingUploads.Emplace(SourceTexture, DownSampledSizeX, DownSampledSizeY, SourceMipBias, Handle, VisibilityChannel)
1508     Вызывает It.RemoveCurrent()
1512 Если (PendingUploads.Num())
1514   Объявляет — FRDGTextureUAV* AtlasTextureUAV = GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(AtlasTextureRHI), ERDGUnorderedAccessViewFlags::SkipBarrier);
1516   Если (SubAllocType == SAT_Height)
1518     Объявляет — TShaderMapRef<FUploadHeightFieldToAtlasCS> ComputeShader(GetGlobalShaderMap(InFeatureLevel));
1519     Цикл — for (int32 Idx = 0; Idx < PendingUploads.Num(); ++Idx)
1521       Объявляет — typename FUploadHeightFieldToAtlasCS::FParameters* Parameters = GraphBuilder.AllocParameters<typename FUploadHeightFieldToAtlasCS::FParameters>();
1522       Объявляет — const FIntPoint UpdateRegion = PendingUploads[Idx].SetShaderParameters(Parameters, *this, AtlasTextureUAV);
1524       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("UploadHeightFieldToAtlas"), ComputeShader, Parameters, FIntVector(UpdateRegion.X, UpdateRegion.Y, 1))
1527   Иначе
1529     Объявляет — TShaderMapRef<FUploadVisibilityToAtlasCS> ComputeShader(GetGlobalShaderMap(InFeatureLevel));
1530     Цикл — for (int32 Idx = 0; Idx < PendingUploads.Num(); ++Idx)
1532       Объявляет — typename FUploadVisibilityToAtlasCS::FParameters* Parameters = GraphBuilder.AllocParameters<typename FUploadVisibilityToAtlasCS::FParameters>();
1533       Объявляет — const FIntPoint UpdateRegion = PendingUploads[Idx].SetShaderParameters(Parameters, *this, AtlasTextureUAV);
1535       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("UploadVisibilityToAtlas"), ComputeShader, Parameters, FIntVector(UpdateRegion.X, UpdateRegion.Y, 1))
```

<a id="sym-1325494"></a>

## FLandscapeTextureAtlas::UpdateAllocations::__anonecaf7b9c0702

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1396 · function

```
FLandscapeTextureAtlas::UpdateAllocations::__anonecaf7b9c0702(const FAllocation& A, const FAllocation& B)
```

Лямбда AST · строки 1396–1400

```
1395 Захват лямбды — []
1397 Объявляет — const int32 SizeA = FMath::Max(A.SourceTexture->GetSizeX(), A.SourceTexture->GetSizeY());
1398 Объявляет — const int32 SizeB = FMath::Max(B.SourceTexture->GetSizeX(), B.SourceTexture->GetSizeY());
1399 Возвращает SizeA < SizeB
```

<a id="sym-1325495"></a>

## FLandscapeTextureAtlas::UpdateAllocations

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1541 · function

```
void FLandscapeTextureAtlas::UpdateAllocations(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1541–1546

```
1543 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
1544 Вызывает UpdateAllocations(GraphBuilder, InFeatureLevel)
1545 Вызывает GraphBuilder.Execute()
```

<a id="sym-1325496"></a>

## FLandscapeTextureAtlas::GetAllocationHandle

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1548 · function

```
uint32 FLandscapeTextureAtlas::GetAllocationHandle(UTexture2D * Texture) const
```

AST · строки 1548–1552

```
1550 Объявляет — const FAllocation* Allocation = CurrentAllocations.Find(Texture);
1551 Возвращает Allocation ? Allocation->Handle : INDEX_NONE
```

<a id="sym-1325497"></a>

## FLandscapeTextureAtlas::GetAllocationScaleBias

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1554 · function

```
FVector4f FLandscapeTextureAtlas::GetAllocationScaleBias(uint32 Handle) const
```

Возвращает результат AddrSpaceAllocator.GetScaleBias с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1554–1557

```
1556 Возвращает AddrSpaceAllocator.GetScaleBias(Handle)
```

<a id="sym-1325498"></a>

## FLandscapeTextureAtlas::GetAtlasTexture

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1559 · function

```
FRDGTexture * FLandscapeTextureAtlas::GetAtlasTexture(FRDGBuilder & GraphBuilder) const
```

Возвращает результат TryRegisterExternalTexture с аргументами GraphBuilder, AtlasTextureRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1559–1562

```
1561 Возвращает TryRegisterExternalTexture(GraphBuilder, AtlasTextureRHI)
```

<a id="sym-1325499"></a>

## FLandscapeTextureAtlas::FSubAllocator::Init

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1564 · function

```
void FLandscapeTextureAtlas::FSubAllocator::Init(uint32 InTileSize,uint32 InBorderSize,uint32 InDimInTiles)
```

Границы Ctags · строки 1564–1592

```
1566 Вызывает check(InDimInTiles && !(InDimInTiles & (InDimInTiles - 1)))
1568 Записывает в TileSize значение InTileSize
1569 Записывает в BorderSize значение InBorderSize
1570 Записывает в TileSizeWithBorder значение InTileSize + 2 * InBorderSize
1571 Записывает в DimInTiles значение InDimInTiles
1572 Записывает в DimInTilesShift значение FMath::CountBits(InDimInTiles - 1)
1573 Записывает в DimInTilesMask значение InDimInTiles - 1
1574 Записывает в DimInTexels значение InDimInTiles * TileSizeWithBorder
1575 Записывает в MaxNumTiles значение InDimInTiles * InDimInTiles
1577 Записывает в TexelSize значение 1.f / DimInTexels
1578 Записывает в TileScale значение TileSize * TexelSize
1580 Вызывает LevelOffsets.Empty()
1581 Вызывает MarkerQuadTree.Empty()
1582 Вызывает SubAllocInfos.Empty()
1584 Объявляет — uint32 NumBits = 0;
1585 Цикл — for (uint32 Level = 1; Level <= DimInTiles; Level <<= 1)
1587   Объявляет — const uint32 NumQuadsInLevel = Level * Level;
1588   Вызывает LevelOffsets.Add(NumBits)
1589   Обновляет NumBits операцией += с NumQuadsInLevel
1591 Вызывает MarkerQuadTree.Add(false, NumBits)
```

<a id="sym-1325500"></a>

## FLandscapeTextureAtlas::FSubAllocator::Alloc

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1594 · function

```
uint32 FLandscapeTextureAtlas::FSubAllocator::Alloc(uint32 SizeX,uint32 SizeY)
```

Границы Ctags · строки 1594–1665

```
1596 Объявляет — const uint32 NumTiles1D = FMath::DivideAndRoundUp(FMath::Max(SizeX, SizeY), TileSize);
1597 Вызывает check(NumTiles1D <= DimInTiles)
1598 Объявляет — const uint32 NumLevels = LevelOffsets.Num();
1599 Объявляет — const uint32 Level = NumLevels - FMath::CeilLogTwo(NumTiles1D) - 1;
1600 Объявляет — const uint32 LevelOffset = LevelOffsets[Level];
1601 Объявляет — const uint32 QuadsInLevel1D = 1u << Level;
1602 Объявляет — const uint32 SearchEnd = LevelOffset + QuadsInLevel1D * QuadsInLevel1D;
1604 Объявляет — uint32 QuadIdx = LevelOffset;
1605 Цикл — for (; QuadIdx < SearchEnd; ++QuadIdx)
1607   Если (!MarkerQuadTree[QuadIdx])
1609     Выходит из ближайшего цикла или switch — break;
1613 Если (QuadIdx != SearchEnd)
1615   Объявляет — const uint32 QuadIdxInLevel = QuadIdx - LevelOffset;
1617   Объявляет — uint32 ParentLevel = Level;
1618   Объявляет — uint32 ParentQuadIdxInLevel = QuadIdxInLevel;
1619   Цикл — for (; ParentLevel != (uint32)-1; --ParentLevel)
1621     Объявляет — const uint32 ParentLevelOffset = LevelOffsets[ParentLevel];
1622     Объявляет — const uint32 ParentQuadIdx = ParentLevelOffset + ParentQuadIdxInLevel;
1623     Объявляет — FBitReference Marker = MarkerQuadTree[ParentQuadIdx];
1624     Если (Marker)
1626       Выходит из ближайшего цикла или switch — break;
1628     Записывает в Marker значение true
1629     Обновляет ParentQuadIdxInLevel операцией >>= с 2
1632   Объявляет — uint32 ChildLevel = Level + 1;
1633   Объявляет — uint32 ChildQuadIdxInLevel = QuadIdxInLevel << 2;
1634   Объявляет — uint32 NumChildren = 4;
1635   Цикл — for (; ChildLevel < NumLevels; ++ChildLevel)
1637     Объявляет — const uint32 ChildQuadIdx = ChildQuadIdxInLevel + LevelOffsets[ChildLevel];
1638     Цикл — for (uint32 Idx = 0; Idx < NumChildren; ++Idx)
1640       Вызывает check(!MarkerQuadTree[ChildQuadIdx + Idx])
1641       Записывает в MarkerQuadTree[ChildQuadIdx + Idx] значение true
1643     Обновляет ChildQuadIdxInLevel операцией <<= с 2
1644     Обновляет NumChildren операцией <<= с 2
1647   Объявляет — const uint32 QuadX = FMath::ReverseMortonCode2(QuadIdxInLevel);
1648   Объявляет — const uint32 QuadY = FMath::ReverseMortonCode2(QuadIdxInLevel >> 1);
1649   Объявляет — const uint32 QuadSizeInTiles1D = DimInTiles >> Level;
1650   Объявляет — const uint32 TileX = QuadX * QuadSizeInTiles1D;
1651   Объявляет — const uint32 TileY = QuadY * QuadSizeInTiles1D;
1653   Объявляет — FSubAllocInfo SubAllocInfo;
1654   Записывает в SubAllocInfo.Level значение Level
1655   Записывает в SubAllocInfo.QuadIdx значение QuadIdx
1656   Записывает в SubAllocInfo.UVScaleBias.X значение SizeX * TexelSize
1657   Записывает в SubAllocInfo.UVScaleBias.Y значение SizeY * TexelSize
1658   Записывает в SubAllocInfo.UVScaleBias.Z значение TileX / (float)DimInTiles + BorderSize * TexelSize
1659   Записывает в SubAllocInfo.UVScaleBias.W значение TileY / (float)DimInTiles + BorderSize * TexelSize
1661   Возвращает SubAllocInfos.Add(SubAllocInfo)
1664 Возвращает INDEX_NONE
```

<a id="sym-1325501"></a>

## FLandscapeTextureAtlas::FSubAllocator::Free

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1667 · function

```
void FLandscapeTextureAtlas::FSubAllocator::Free(uint32 Handle)
```

Границы Ctags · строки 1667–1708

```
1669 Вызывает check(SubAllocInfos.IsValidIndex(Handle))
1671 Объявляет — const FSubAllocInfo SubAllocInfo = SubAllocInfos[Handle];
1672 Вызывает SubAllocInfos.RemoveAt(Handle)
1674 Объявляет — const uint32 Level = SubAllocInfo.Level;
1675 Объявляет — const uint32 QuadIdx = SubAllocInfo.QuadIdx;
1677 Объявляет — uint32 ChildLevel = Level;
1678 Объявляет — uint32 ChildIdxInLevel = QuadIdx - LevelOffsets[Level];
1679 Объявляет — uint32 NumChildren = 1;
1680 Объявляет — const uint32 NumLevels = LevelOffsets.Num();
1681 Цикл — for (; ChildLevel < NumLevels; ++ChildLevel)
1683   Объявляет — const uint32 ChildIdx = ChildIdxInLevel + LevelOffsets[ChildLevel];
1684   Цикл — for (uint32 Idx = 0; Idx < NumChildren; ++Idx)
1686     Вызывает check(MarkerQuadTree[ChildIdx + Idx])
1687     Записывает в MarkerQuadTree[ChildIdx + Idx] значение false
1689   Обновляет ChildIdxInLevel операцией <<= с 2
1690   Обновляет NumChildren операцией <<= с 2
1693 Объявляет — uint32 TestIdxInLevel = (QuadIdx - LevelOffsets[Level]) & ~3u;
1694 Объявляет — uint32 ParentLevel = Level - 1;
1695 Цикл — for (; ParentLevel != (uint32)-1; --ParentLevel)
1697   Объявляет — const uint32 TestIdx = TestIdxInLevel + LevelOffsets[ParentLevel + 1];
1698   Объявляет — const bool bParentFree = !MarkerQuadTree[TestIdx] && !MarkerQuadTree[TestIdx + 1] && !MarkerQuadTree[TestIdx + 2] && !MarkerQuadTree[TestIdx + 3];
1699   Если (!bParentFree)
1701     Выходит из ближайшего цикла или switch — break;
1703   Объявляет — const uint32 ParentIdxInLevel = TestIdxInLevel >> 2;
1704   Объявляет — const uint32 ParentIdx = ParentIdxInLevel + LevelOffsets[ParentLevel];
1705   Записывает в MarkerQuadTree[ParentIdx] значение false
1706   Записывает в TestIdxInLevel значение ParentIdxInLevel & ~3u
```

<a id="sym-1325502"></a>

## FLandscapeTextureAtlas::FSubAllocator::GetScaleBias

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1710 · function

```
FVector4f FLandscapeTextureAtlas::FSubAllocator::GetScaleBias(uint32 Handle) const
```

Границы Ctags · строки 1710–1714

```
1712 Вызывает check(SubAllocInfos.IsValidIndex(Handle))
1713 Возвращает SubAllocInfos[Handle].UVScaleBias
```

<a id="sym-1325503"></a>

## FLandscapeTextureAtlas::FSubAllocator::GetStartOffset

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1716 · function

```
FIntPoint FLandscapeTextureAtlas::FSubAllocator::GetStartOffset(uint32 Handle) const
```

Границы Ctags · строки 1716–1725

```
1718 Вызывает check(SubAllocInfos.IsValidIndex(Handle))
1719 Объявляет — const FSubAllocInfo& Info = SubAllocInfos[Handle];
1720 Объявляет — const uint32 QuadIdxInLevel = Info.QuadIdx - LevelOffsets[Info.Level];
1721 Объявляет — const uint32 QuadX = FMath::ReverseMortonCode2(QuadIdxInLevel);
1722 Объявляет — const uint32 QuadY = FMath::ReverseMortonCode2(QuadIdxInLevel >> 1);
1723 Объявляет — const uint32 QuadSizeInTexels1D = (DimInTiles >> Info.Level) * TileSizeWithBorder;
1724 Возвращает FIntPoint(QuadX * QuadSizeInTexels1D, QuadY * QuadSizeInTexels1D)
```

<a id="sym-1325504"></a>

## FLandscapeTextureAtlas::FAllocation::FAllocation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1727 · function

```
FLandscapeTextureAtlas::FAllocation::FAllocation()
```

Границы Ctags · строки 1727–1732

```
1732 Пустое тело функции.
```

<a id="sym-1325505"></a>

## FLandscapeTextureAtlas::FAllocation::FAllocation

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1734 · function

```
FLandscapeTextureAtlas::FAllocation::FAllocation(UTexture2D * InTexture,uint32 InVisibilityChannel)
```

Границы Ctags · строки 1734–1739

```
1739 Пустое тело функции.
```

<a id="sym-1325506"></a>

## FLandscapeTextureAtlas::FPendingUpload::FPendingUpload

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1741 · function

```
FLandscapeTextureAtlas::FPendingUpload::FPendingUpload(UTexture2D * Texture,uint32 SizeX,uint32 SizeY,uint32 MipBias,uint32 InHandle,uint32 Channel)
```

Границы Ctags · строки 1741–1746

```
1746 Пустое тело функции.
```

<a id="sym-1325507"></a>

## FLandscapeTextureAtlas::FPendingUpload::SetShaderParameters

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1748 · function

```
FIntPoint FLandscapeTextureAtlas::FPendingUpload::SetShaderParameters(void * ParamsPtr,const FLandscapeTextureAtlas & Atlas,FRDGTextureUAV * AtlasUAV) const
```

Границы Ctags · строки 1748–1765

```
1750 Если (Atlas.SubAllocType == SAT_Height)
1752   Объявляет — typename FUploadHeightFieldToAtlasCS::FParameters* Params = (typename FUploadHeightFieldToAtlasCS::FParameters*)ParamsPtr;
1753   Записывает в Params->RWHeightFieldAtlas значение AtlasUAV
1754   Возвращает SetCommonShaderParameters(&Params->SharedParams, Atlas)
1756 Иначе
1758   Объявляет — typename FUploadVisibilityToAtlasCS::FParameters* Params = (typename FUploadVisibilityToAtlasCS::FParameters*)ParamsPtr;
1759   Объявляет — FVector4f ChannelMask(ForceInitToZero);
1760   Записывает в ChannelMask[VisibilityChannel] значение 1.f
1761   Записывает в Params->VisibilityChannelMask значение ChannelMask
1762   Записывает в Params->RWVisibilityAtlas значение AtlasUAV
1763   Возвращает SetCommonShaderParameters(&Params->SharedParams, Atlas)
```

<a id="sym-1325508"></a>

## FLandscapeTextureAtlas::FPendingUpload::SetCommonShaderParameters

Source/Runtime/Engine/Private/DistanceFieldAtlas.cpp, строка 1767 · function

```
FIntPoint FLandscapeTextureAtlas::FPendingUpload::SetCommonShaderParameters(void * ParamsPtr,const FLandscapeTextureAtlas & Atlas) const
```

Границы Ctags · строки 1767–1789

```
1769 Объявляет — const uint32 DownSampledSizeX = SizesAndMipBias.X;
1770 Объявляет — const uint32 DownSampledSizeY = SizesAndMipBias.Y;
1771 Объявляет — const uint32 SourceMipBias = SizesAndMipBias.Z;
1772 Объявляет — const float InvDownSampledSizeX = 1.f / DownSampledSizeX;
1773 Объявляет — const float InvDownSampledSizeY = 1.f / DownSampledSizeY;
1774 Объявляет — const uint32 BorderSize = Atlas.AddrSpaceAllocator.BorderSize;
1775 Объявляет — const uint32 UpdateRegionSizeX = DownSampledSizeX + 2 * BorderSize;
1776 Объявляет — const uint32 UpdateRegionSizeY = DownSampledSizeY + 2 * BorderSize;
1777 Объявляет — const FIntPoint StartOffset = Atlas.AddrSpaceAllocator.GetStartOffset(Handle);
1779 Объявляет — typename FUploadLandscapeTextureToAtlasCS::FSharedParameters* CommonParams = (typename FUploadLandscapeTextureToAtlasCS::FSharedParameters*)ParamsPtr;
1780 Записывает в CommonParams->UpdateRegionOffsetAndSize значение FUintVector4(StartOffset.X, StartOffset.Y, UpdateRegionSizeX, UpdateRegionSizeY)
1781 Записывает в CommonParams->SourceScaleBias значение FVector4f(InvDownSampledSizeX, InvDownSampledSizeY, (.5f - BorderSize) * InvDownSampledSizeX, (.5f - BorderSize) * InvDownSampledSizeY)
1782 Записывает в CommonParams->SourceMipBias значение SourceMipBias
1783 Записывает в CommonParams->SourceTexture значение SourceTexture
1784 Записывает в CommonParams->SourceTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1786 Объявляет — const uint32 NumGroupsX = FMath::DivideAndRoundUp(UpdateRegionSizeX, FUploadLandscapeTextureToAtlasCS::ThreadGroupSizeX);
1787 Объявляет — const uint32 NumGroupsY = FMath::DivideAndRoundUp(UpdateRegionSizeY, FUploadLandscapeTextureToAtlasCS::ThreadGroupSizeY);
1788 Возвращает FIntPoint(NumGroupsX, NumGroupsY)
```

<a id="sym-1325509"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Distributions.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDistributions,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-424)

Комментарий исходника

```
Log category for distributions.
```

<a id="sym-1325510"></a>

## UDistribution::UDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 49 · function

```
UDistribution::UDistribution(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–52

```
50 Инициализирует — : Super(ObjectInitializer)
51 Пустое тело функции.
```

<a id="sym-1325511"></a>

## UDistribution::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Distributions.cpp, строка 54 · function

```
bool UDistribution::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-1325512"></a>

## BuildConstantLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 70 · function

```
void BuildConstantLookupTable(FDistributionLookupTable * OutTable,int32 ValuesPerEntry,const float * Values)
```

AST · строки 70–87

```
72 Вызывает check( OutTable != NULL )
73 Вызывает check( Values != NULL )
75 Вызывает OutTable->Values.Empty(ValuesPerEntry)
76 Вызывает OutTable->Values.AddUninitialized(ValuesPerEntry)
77 Записывает в OutTable->Op значение RDO_None
78 Записывает в OutTable->EntryCount значение 1
79 Записывает в OutTable->EntryStride значение ValuesPerEntry
80 Записывает в OutTable->SubEntryStride значение 0
81 Записывает в OutTable->TimeBias значение 0.0f
82 Записывает в OutTable->TimeScale значение 0.0f
83 Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
85   Записывает в OutTable->Values[ValueIndex] значение Values[ValueIndex]
```

<a id="sym-1325513"></a>

## BuildZeroLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 94 · function

```
void BuildZeroLookupTable(FDistributionLookupTable * OutTable,int32 ValuesPerEntry)
```

AST · строки 94–101

```
96 Вызывает check( OutTable != NULL )
97 Вызывает check( ValuesPerEntry >= 1 && ValuesPerEntry <= 4 )
99 Объявляет — float Zero[4] = {0};
100 Вызывает BuildConstantLookupTable( OutTable, ValuesPerEntry, Zero )
```

<a id="sym-1325514"></a>

## BuildLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 109 · function

```
void BuildLookupTable(FDistributionLookupTable * OutTable,const DistributionType & Distribution)
```

AST · строки 109–162

```
111 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
112 Вызывает check(Distribution)
115 Вызывает OutTable->Empty()
118 Если ( !Distribution->CanBeBaked() )
120   Вызывает BuildZeroLookupTable( OutTable, Distribution->GetValueCount() )
121   Завершает вызов без значения
125 Объявляет — const int32 EntryCount = LOOKUP_TABLE_MAX_SAMPLES;
128 Объявляет — float MinIn, MaxIn;
129 Вызывает Distribution->GetInRange( MinIn, MaxIn )
130 Объявляет — const float TimeScale = (MaxIn - MinIn) / (float)(EntryCount - 1);
133 Объявляет — const uint8 Op = Distribution->GetOperation();
134 Объявляет — const int32 ValuesPerEntry = Distribution->GetValueCount();
135 Объявляет — const uint32 EntryStride = ((Op == RDO_None) ? 1 : 2) * (uint32)ValuesPerEntry;
138 Объявляет — const uint8 LockFlag = Distribution->GetLockFlag();
141 Записывает в OutTable->Op значение Op
142 Записывает в OutTable->EntryCount значение EntryCount
143 Записывает в OutTable->EntryStride значение EntryStride
144 Записывает в OutTable->SubEntryStride значение (Op == RDO_None) ? 0 : ValuesPerEntry
145 Записывает в OutTable->TimeScale значение (TimeScale > 0.0f) ? (1.0f / TimeScale) : 0.0f
146 Записывает в OutTable->TimeBias значение MinIn
147 Вызывает OutTable->Values.Empty( EntryCount * EntryStride )
148 Вызывает OutTable->Values.AddZeroed( EntryCount * EntryStride )
149 Записывает в OutTable->LockFlag значение LockFlag
152 Цикл — for ( uint32 SampleIndex = 0; SampleIndex < EntryCount; SampleIndex++ )
154   Объявляет — const float Time = MinIn + SampleIndex * TimeScale;
155   Объявляет — float Values[8];
156   Вызывает Distribution->InitializeRawEntry( Time, Values )
157   Цикл — for ( uint32 ValueIndex = 0; ValueIndex < EntryStride; ValueIndex++ )
159     Записывает в OutTable->Values[SampleIndex * EntryStride + ValueIndex] значение Values[ValueIndex]
```

<a id="sym-1325515"></a>

## AppendLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 169 · function

```
void AppendLookupTable(FDistributionLookupTable * Table,const FDistributionLookupTable & OtherTable)
```

AST · строки 169–241

```
171 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
172 Вызывает check( Table != NULL )
173 Вызывает check( Table->GetValuesPerEntry() >= 1 && Table->GetValuesPerEntry() <= 3 )
174 Вызывает check( OtherTable.GetValuesPerEntry() == 1 )
177 Объявляет — FDistributionLookupTable TableCopy = *Table;
180 Объявляет — const float OneOverTimeScale = (TableCopy.TimeScale == 0.0f) ? 0.0f : 1.0f / TableCopy.TimeScale;
181 Объявляет — const float OneOverOtherTimeScale = (OtherTable.TimeScale == 0.0f) ? 0.0f : 1.0f / OtherTable.TimeScale;
182 Объявляет — const float MinIn = FMath::Min( TableCopy.TimeBias, OtherTable.TimeBias );
183 Объявляет — const float MaxIn = FMath::Max( TableCopy.TimeBias + (TableCopy.EntryCount-1) * OneOverTimeScale, OtherTable.TimeBias + (OtherTable.EntryCount-1) * OneOverOtherTimeScale );
185 Объявляет — const int32 InValuesPerEntry = TableCopy.GetValuesPerEntry();
186 Объявляет — const int32 OtherValuesPerEntry = 1;
187 Объявляет — const int32 NewValuesPerEntry = InValuesPerEntry + OtherValuesPerEntry;
188 Объявляет — const uint8 NewOp = (TableCopy.Op == RDO_None) ? OtherTable.Op : TableCopy.Op;
189 Объявляет — const int32 NewEntryCount = LOOKUP_TABLE_MAX_SAMPLES;
190 Объявляет — const int32 NewStride = (NewOp == RDO_None) ? NewValuesPerEntry : NewValuesPerEntry * 2;
191 Объявляет — const float NewTimeScale = (MaxIn - MinIn) / (float)(NewEntryCount - 1);
194 Записывает в Table->Op значение NewOp
195 Записывает в Table->EntryCount значение NewEntryCount
196 Записывает в Table->EntryStride значение NewStride
197 Записывает в Table->SubEntryStride значение (NewOp == RDO_None) ? 0 : NewValuesPerEntry
198 Записывает в Table->TimeScale значение (NewTimeScale > 0.0f) ? 1.0f / NewTimeScale : 0.0f
199 Записывает в Table->TimeBias значение MinIn
200 Вызывает Table->Values.Empty( NewEntryCount * NewStride )
201 Вызывает Table->Values.AddZeroed( NewEntryCount * NewStride )
202 Цикл — for ( int32 SampleIndex = 0; SampleIndex < NewEntryCount; ++SampleIndex )
204   Объявляет — const float* InEntry1;
205   Объявляет — const float* InEntry2;
206   Объявляет — const float* OtherEntry1;
207   Объявляет — const float* OtherEntry2;
208   Объявляет — float InLerpAlpha;
209   Объявляет — float OtherLerpAlpha;
211   Объявляет — const float Time = MinIn + SampleIndex * NewTimeScale;
212   Вызывает TableCopy.GetEntry( Time, InEntry1, InEntry2, InLerpAlpha )
213   Вызывает OtherTable.GetEntry( Time, OtherEntry1, OtherEntry2, OtherLerpAlpha )
216   Цикл — for ( int32 ValueIndex = 0; ValueIndex < InValuesPerEntry; ++ValueIndex )
218     Записывает в Table->Values[SampleIndex * NewStride + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha )
221   Записывает в Table->Values[SampleIndex * NewStride + InValuesPerEntry] значение FMath::Lerp( OtherEntry1[0], OtherEntry2[0], OtherLerpAlpha )
225   Если ( NewOp != RDO_None )
227     Обновляет InEntry1 операцией += с TableCopy.SubEntryStride
228     Обновляет InEntry2 операцией += с TableCopy.SubEntryStride
229     Обновляет OtherEntry1 операцией += с OtherTable.SubEntryStride
230     Обновляет OtherEntry2 операцией += с OtherTable.SubEntryStride
232     Цикл — for ( int32 ValueIndex = 0; ValueIndex < InValuesPerEntry; ++ValueIndex )
234       Записывает в Table->Values[SampleIndex * NewStride + NewValuesPerEntry + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha )
237     Записывает в Table->Values[SampleIndex * NewStride + NewValuesPerEntry + InValuesPerEntry] значение FMath::Lerp( OtherEntry1[0], OtherEntry2[0], OtherLerpAlpha )
```

<a id="sym-1325516"></a>

## SliceLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 248 · function

```
void SliceLookupTable(FDistributionLookupTable * Table,int32 ChannelsToKeep)
```

AST с фрагментами · строки 248–294

```
250 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
251 Вызывает check( Table != NULL )
252 Вызывает check( Table->GetValuesPerEntry() >= ChannelsToKeep )
255 Если ( Table->GetValuesPerEntry() == ChannelsToKeep )
257   Завершает вызов без значения
261 Объявляет — FDistributionLookupTable OldTable = *Table;
264 Объявляет — const int32 NewEntryCount = OldTable.EntryCount;
265 Объявляет — const int32 NewStride = (OldTable.Op == RDO_None) ? (ChannelsToKeep) : (2*ChannelsToKeep);
266 Записывает в Table->Op значение OldTable.Op
267 Записывает в Table->EntryCount значение NewEntryCount
268 Записывает в Table->EntryStride значение NewStride
269 Записывает в Table->SubEntryStride значение (OldTable.Op == RDO_None) ? (0) : (ChannelsToKeep)
270 Записывает в Table->TimeBias значение OldTable.TimeBias
271 Записывает в Table->TimeScale значение OldTable.TimeScale
272 Вызывает Table->Values.Empty( NewEntryCount * NewStride )
273 Вызывает Table->Values.AddZeroed( NewEntryCount * NewStride )
276 Цикл — for ( int32 EntryIndex = 0; EntryIndex < NewEntryCount; ++EntryIndex )
278   Объявляет — const float* RESTRICT SrcValues = &OldTable.Values[EntryIndex * OldTable.EntryStride];
279   Объявляет — float* RESTRICT DestValues = &Table->Values[EntryIndex * Table->EntryStride];
280   Цикл — for ( int32 ValueIndex = 0; ValueIndex < ChannelsToKeep; ++ValueIndex )
282     Записывает в DestValues[ValueIndex] значение SrcValues[ValueIndex]
284   Если ( OldTable.SubEntryStride > 0 )
286     Обновляет SrcValues операцией += с OldTable.SubEntryStride
287     Обновляет DestValues операцией += с Table->SubEntryStride
288     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ChannelsToKeep; ++ValueIndex )
290       Записывает в DestValues[ValueIndex] значение SrcValues[ValueIndex]
```

<a id="sym-1325517"></a>

## ScaleLookupTableByConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 301 · function

```
void ScaleLookupTableByConstant(FDistributionLookupTable * Table,float Scale)
```

AST · строки 301–310

```
303 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
304 Вызывает check( Table != NULL )
306 Цикл — for ( int32 ValueIndex = 0; ValueIndex < Table->Values.Num(); ++ValueIndex )
308   Обновляет Table->Values[ValueIndex] операцией *= с Scale
```

<a id="sym-1325518"></a>

## ScaleLookupTableByConstants

Source/Runtime/Engine/Private/Distributions.cpp, строка 318 · function

```
void ScaleLookupTableByConstants(FDistributionLookupTable * Table,const float * Scale,int32 ValueCount)
```

AST с фрагментами · строки 318–343

```
320 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
321 Вызывает check( Table != NULL )
322 Вызывает check( ValueCount == Table->GetValuesPerEntry() )
324 Объявляет — const int32 EntryCount = Table->EntryCount;
325 Объявляет — const int32 SubEntryCount = (Table->SubEntryStride > 0) ? 2 : 1;
326 Объявляет — const int32 Stride = Table->EntryStride;
327 Объявляет — const int32 SubEntryStride = Table->SubEntryStride;
328 Объявляет — float* RESTRICT Values = Table->Values.GetData();
330 Цикл — for ( int32 Index = 0; Index < EntryCount; ++Index )
332   Объявляет — float* RESTRICT EntryValues = Values;
333   Цикл — for ( int32 SubEntryIndex = 0; SubEntryIndex < SubEntryCount; ++SubEntryIndex )
335     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex )
337       Обновляет EntryValues[ValueIndex] операцией *= с Scale[ValueIndex]
339     Обновляет EntryValues операцией += с SubEntryStride
341   Обновляет Values операцией += с Stride
```

<a id="sym-1325519"></a>

## AddConstantToLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 351 · function

```
void AddConstantToLookupTable(FDistributionLookupTable * Table,const float * Addend,int32 ValueCount)
```

AST с фрагментами · строки 351–376

```
353 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
354 Вызывает check( Table != NULL )
355 Вызывает check( ValueCount == Table->GetValuesPerEntry() )
357 Объявляет — const int32 EntryCount = Table->EntryCount;
358 Объявляет — const int32 SubEntryCount = (Table->SubEntryStride > 0) ? 2 : 1;
359 Объявляет — const int32 Stride = Table->EntryStride;
360 Объявляет — const int32 SubEntryStride = Table->SubEntryStride;
361 Объявляет — float* RESTRICT Values = Table->Values.GetData();
363 Цикл — for ( int32 Index = 0; Index < EntryCount; ++Index )
365   Объявляет — float* RESTRICT EntryValues = Values;
366   Цикл — for ( int32 SubEntryIndex = 0; SubEntryIndex < SubEntryCount; ++SubEntryIndex )
368     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex )
370       Обновляет EntryValues[ValueIndex] операцией += с Addend[ValueIndex]
372     Обновляет EntryValues операцией += с SubEntryStride
374   Обновляет Values операцией += с Stride
```

<a id="sym-1325520"></a>

## ScaleLookupTableByLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 383 · function

```
void ScaleLookupTableByLookupTable(FDistributionLookupTable * Table,const FDistributionLookupTable & OtherTable)
```

AST · строки 383–451

```
385 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
386 Вызывает check( Table != NULL )
387 Вызывает check( OtherTable.GetValuesPerEntry() == 1 || OtherTable.GetValuesPerEntry() == Table->GetValuesPerEntry() )
390 Объявляет — FDistributionLookupTable InTable = *Table;
393 Объявляет — const float OneOverTimeScale = (InTable.TimeScale == 0.0f) ? 0.0f : 1.0f / InTable.TimeScale;
394 Объявляет — const float OneOverOtherTimeScale = (OtherTable.TimeScale == 0.0f) ? 0.0f : 1.0f / OtherTable.TimeScale;
395 Объявляет — const float MinIn = FMath::Min( InTable.TimeBias, OtherTable.TimeBias );
396 Объявляет — const float MaxIn = FMath::Max( InTable.TimeBias + (InTable.EntryCount-1) * OneOverTimeScale, OtherTable.TimeBias + (OtherTable.EntryCount-1) * OneOverOtherTimeScale );
398 Объявляет — const int32 ValuesPerEntry = InTable.GetValuesPerEntry();
399 Объявляет — const int32 OtherValuesPerEntry = OtherTable.GetValuesPerEntry();
400 Объявляет — const uint8 NewOp = (InTable.Op == RDO_None) ? OtherTable.Op : InTable.Op;
401 Объявляет — const int32 NewEntryCount = LOOKUP_TABLE_MAX_SAMPLES;
402 Объявляет — const int32 NewStride = (NewOp == RDO_None) ? ValuesPerEntry : ValuesPerEntry * 2;
403 Объявляет — const float NewTimeScale = (MaxIn - MinIn) / (float)(NewEntryCount - 1);
406 Записывает в Table->Op значение NewOp
407 Записывает в Table->EntryCount значение NewEntryCount
408 Записывает в Table->EntryStride значение NewStride
409 Записывает в Table->SubEntryStride значение (NewOp == RDO_None) ? 0 : ValuesPerEntry
410 Записывает в Table->TimeScale значение (NewTimeScale > 0.0f) ? 1.0f / NewTimeScale : 0.0f
411 Записывает в Table->TimeBias значение MinIn
412 Вызывает Table->Values.Empty( NewEntryCount * NewStride )
413 Вызывает Table->Values.AddZeroed( NewEntryCount * NewStride )
414 Цикл — for ( int32 SampleIndex = 0; SampleIndex < NewEntryCount; ++SampleIndex )
416   Объявляет — const float* InEntry1;
417   Объявляет — const float* InEntry2;
418   Объявляет — const float* OtherEntry1;
419   Объявляет — const float* OtherEntry2;
420   Объявляет — float InLerpAlpha;
421   Объявляет — float OtherLerpAlpha;
423   Объявляет — const float Time = MinIn + SampleIndex * NewTimeScale;
424   Вызывает InTable.GetEntry( Time, InEntry1, InEntry2, InLerpAlpha )
425   Вызывает OtherTable.GetEntry( Time, OtherEntry1, OtherEntry2, OtherLerpAlpha )
428   Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
430     Записывает в Table->Values[SampleIndex * NewStride + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha ) * FMath::Lerp( OtherEntry1[ValueIndex % OtherValuesPerEntry], OtherEntry2[ValueIndex % OtherValuesPerEntry], OtherLerpAlpha )
436   Если ( NewOp != RDO_None )
438     Обновляет InEntry1 операцией += с InTable.SubEntryStride
439     Обновляет InEntry2 операцией += с InTable.SubEntryStride
440     Обновляет OtherEntry1 операцией += с OtherTable.SubEntryStride
441     Обновляет OtherEntry2 операцией += с OtherTable.SubEntryStride
443     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
445       Записывает в Table->Values[SampleIndex * NewStride + ValuesPerEntry + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha ) * FMath::Lerp( OtherEntry1[ValueIndex % OtherValuesPerEntry], OtherEntry2[ValueIndex % OtherValuesPerEntry], OtherLerpAlpha )
```

<a id="sym-1325521"></a>

## AddLookupTableToLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 458 · function

```
void AddLookupTableToLookupTable(FDistributionLookupTable * Table,const FDistributionLookupTable & OtherTable)
```

AST · строки 458–526

```
460 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
461 Вызывает check( Table != NULL )
462 Вызывает check( OtherTable.GetValuesPerEntry() == 1 || OtherTable.GetValuesPerEntry() == Table->GetValuesPerEntry() )
465 Объявляет — FDistributionLookupTable InTable = *Table;
468 Объявляет — const float OneOverTimeScale = (InTable.TimeScale == 0.0f) ? 0.0f : 1.0f / InTable.TimeScale;
469 Объявляет — const float OneOverOtherTimeScale = (OtherTable.TimeScale == 0.0f) ? 0.0f : 1.0f / OtherTable.TimeScale;
470 Объявляет — const float MinIn = FMath::Min( InTable.TimeBias, OtherTable.TimeBias );
471 Объявляет — const float MaxIn = FMath::Max( InTable.TimeBias + (InTable.EntryCount-1) * OneOverTimeScale, OtherTable.TimeBias + (OtherTable.EntryCount-1) * OneOverOtherTimeScale );
473 Объявляет — const int32 ValuesPerEntry = InTable.GetValuesPerEntry();
474 Объявляет — const int32 OtherValuesPerEntry = OtherTable.GetValuesPerEntry();
475 Объявляет — const uint8 NewOp = (InTable.Op == RDO_None) ? OtherTable.Op : InTable.Op;
476 Объявляет — const int32 NewEntryCount = LOOKUP_TABLE_MAX_SAMPLES;
477 Объявляет — const int32 NewStride = (NewOp == RDO_None) ? ValuesPerEntry : ValuesPerEntry * 2;
478 Объявляет — const float NewTimeScale = (MaxIn - MinIn) / (float)(NewEntryCount - 1);
481 Записывает в Table->Op значение NewOp
482 Записывает в Table->EntryCount значение NewEntryCount
483 Записывает в Table->EntryStride значение NewStride
484 Записывает в Table->SubEntryStride значение (NewOp == RDO_None) ? 0 : ValuesPerEntry
485 Записывает в Table->TimeScale значение (NewTimeScale > 0.0f) ? 1.0f / NewTimeScale : 0.0f
486 Записывает в Table->TimeBias значение MinIn
487 Вызывает Table->Values.Empty( NewEntryCount * NewStride )
488 Вызывает Table->Values.AddZeroed( NewEntryCount * NewStride )
489 Цикл — for ( int32 SampleIndex = 0; SampleIndex < NewEntryCount; ++SampleIndex )
491   Объявляет — const float* InEntry1;
492   Объявляет — const float* InEntry2;
493   Объявляет — const float* OtherEntry1;
494   Объявляет — const float* OtherEntry2;
495   Объявляет — float InLerpAlpha;
496   Объявляет — float OtherLerpAlpha;
498   Объявляет — const float Time = MinIn + SampleIndex * NewTimeScale;
499   Вызывает InTable.GetEntry( Time, InEntry1, InEntry2, InLerpAlpha )
500   Вызывает OtherTable.GetEntry( Time, OtherEntry1, OtherEntry2, OtherLerpAlpha )
503   Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
505     Записывает в Table->Values[SampleIndex * NewStride + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha ) + FMath::Lerp( OtherEntry1[ValueIndex % OtherValuesPerEntry], OtherEntry2[ValueIndex % OtherValuesPerEntry], OtherLerpAlpha )
511   Если ( NewOp != RDO_None )
513     Обновляет InEntry1 операцией += с InTable.SubEntryStride
514     Обновляет InEntry2 операцией += с InTable.SubEntryStride
515     Обновляет OtherEntry1 операцией += с OtherTable.SubEntryStride
516     Обновляет OtherEntry2 операцией += с OtherTable.SubEntryStride
518     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
520       Записывает в Table->Values[SampleIndex * NewStride + ValuesPerEntry + ValueIndex] значение FMath::Lerp( InEntry1[ValueIndex], InEntry2[ValueIndex], InLerpAlpha ) + FMath::Lerp( OtherEntry1[ValueIndex % OtherValuesPerEntry], OtherEntry2[ValueIndex % OtherValuesPerEntry], OtherLerpAlpha )
```

<a id="sym-1325522"></a>

## ComputeSampleDistance

Source/Runtime/Engine/Private/Distributions.cpp, строка 535 · function

```
float ComputeSampleDistance(const float * Values1,const float * Values2,int32 ValueCount)
```

AST · строки 535–544

```
537 Объявляет — float Dist = 0.0f;
538 Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValueCount; ++ValueIndex )
540   Объявляет — const float Diff = Values1[ValueIndex] - Values2[ValueIndex];
541   Обновляет Dist операцией += с (Diff * Diff)
543 Возвращает FMath::Sqrt( Dist )
```

<a id="sym-1325523"></a>

## ComputeLookupTableError

Source/Runtime/Engine/Private/Distributions.cpp, строка 555 · function

```
float ComputeLookupTableError(const FDistributionLookupTable & InTable1,const FDistributionLookupTable & InTable2,float MinIn,float MaxIn,int32 SampleCount)
```

AST · строки 555–603

```
557 Вызывает check( InTable1.EntryStride == InTable2.EntryStride )
558 Вызывает check( InTable1.SubEntryStride == InTable2.SubEntryStride )
559 Вызывает check( SampleCount > 0 )
561 Объявляет — const FDistributionLookupTable* Table1 = (InTable2.EntryCount > InTable1.EntryCount) ? &InTable2 : &InTable1;
562 Объявляет — const FDistributionLookupTable* Table2 = (Table1 == &InTable1) ? &InTable2 : &InTable1;
563 Объявляет — const int32 ValuesPerEntry = Table1->GetValuesPerEntry();
564 Объявляет — const float TimeStep = (SampleCount > 1) ? ((MaxIn - MinIn) / (float)(SampleCount-1)) : 0.0f;
566 Объявляет — float Values1[4] = {0};
567 Объявляет — float Values2[4] = {0};
568 Объявляет — float Error = 0.0f;
569 Объявляет — float Time = MinIn;
570 Цикл — for ( int32 SampleIndex = 0; SampleIndex < SampleCount; ++SampleIndex, Time += TimeStep )
572   Объявляет — const float* Table1Entry1 = NULL;
573   Объявляет — const float* Table1Entry2 = NULL;
574   Объявляет — float Table1LerpAlpha = 0.0f;
575   Объявляет — const float* Table2Entry1 = NULL;
576   Объявляет — const float* Table2Entry2 = NULL;
577   Объявляет — float Table2LerpAlpha = 0.0f;
579   Вызывает Table1->GetEntry( Time, Table1Entry1, Table1Entry2, Table1LerpAlpha )
580   Вызывает Table2->GetEntry( Time, Table2Entry1, Table2Entry2, Table2LerpAlpha )
581   Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
583     Записывает в Values1[ValueIndex] значение FMath::Lerp( Table1Entry1[ValueIndex], Table1Entry2[ValueIndex], Table1LerpAlpha )
584     Записывает в Values2[ValueIndex] значение FMath::Lerp( Table2Entry1[ValueIndex], Table2Entry2[ValueIndex], Table2LerpAlpha )
586   Записывает в Error значение FMath::Max<float>( Error, ComputeSampleDistance( Values1, Values2, ValuesPerEntry ) )
588   Если ( Table1->SubEntryStride > 0 )
590     Обновляет Table1Entry1 операцией += с Table1->SubEntryStride
591     Обновляет Table1Entry2 операцией += с Table1->SubEntryStride
592     Обновляет Table2Entry1 операцией += с Table2->SubEntryStride
593     Обновляет Table2Entry2 операцией += с Table2->SubEntryStride
594     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
596       Записывает в Values1[ValueIndex] значение FMath::Lerp( Table1Entry1[ValueIndex], Table1Entry2[ValueIndex], Table1LerpAlpha )
597       Записывает в Values2[ValueIndex] значение FMath::Lerp( Table2Entry1[ValueIndex], Table2Entry2[ValueIndex], Table2LerpAlpha )
599     Записывает в Error значение FMath::Max<float>( Error, ComputeSampleDistance( Values1, Values2, ValuesPerEntry ) )
602 Возвращает Error
```

<a id="sym-1325524"></a>

## ResampleLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 613 · function

```
void ResampleLookupTable(FDistributionLookupTable * OutTable,const FDistributionLookupTable & InTable,float MinIn,float MaxIn,int32 SampleCount)
```

AST · строки 613–644

```
615 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
616 Объявляет — const int32 Stride = InTable.EntryStride;
617 Объявляет — const float OneOverTimeScale = (InTable.TimeScale == 0.0f) ? 0.0f : 1.0f / InTable.TimeScale;
618 Объявляет — const float TimeScale = (SampleCount > 1) ? ((MaxIn - MinIn) / (float)(SampleCount-1)) : 0.0f;
621 Записывает в OutTable->Op значение InTable.Op
622 Записывает в OutTable->EntryCount значение SampleCount
623 Записывает в OutTable->EntryStride значение InTable.EntryStride
624 Записывает в OutTable->SubEntryStride значение InTable.SubEntryStride
625 Записывает в OutTable->TimeBias значение MinIn
626 Записывает в OutTable->TimeScale значение (TimeScale > 0.0f) ? (1.0f / TimeScale) : 0.0f
627 Вызывает OutTable->Values.Empty( SampleCount * InTable.EntryStride )
628 Вызывает OutTable->Values.AddZeroed( SampleCount * InTable.EntryStride )
631 Цикл — for ( int32 SampleIndex = 0; SampleIndex < SampleCount; ++SampleIndex )
633   Объявляет — const float* Entry1 = NULL;
634   Объявляет — const float* Entry2 = NULL;
635   Объявляет — float LerpAlpha = 0.0f;
636   Объявляет — const float Time = MinIn + TimeScale * SampleIndex;
637   Вызывает InTable.GetEntry( Time, Entry1, Entry2, LerpAlpha )
638   Цикл — for ( int32 ValueIndex = 0; ValueIndex < Stride; ++ValueIndex )
640     Записывает в OutTable->Values[SampleIndex * Stride + ValueIndex] значение FMath::Lerp( Entry1[ValueIndex], Entry2[ValueIndex], LerpAlpha )
```

<a id="sym-1325525"></a>

## OptimizeLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 651 · function

```
void OptimizeLookupTable(FDistributionLookupTable * Table,float ErrorThreshold)
```

AST · строки 651–679

```
653 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
654 Вызывает check( Table != NULL )
655 Вызывает check( (Table->EntryCount & (Table->EntryCount-1)) == 0 )
658 Объявляет — const float OneOverTimeScale = (Table->TimeScale == 0.0f) ? 0.0f : 1.0f / Table->TimeScale;
659 Объявляет — const float MinIn = Table->TimeBias;
660 Объявляет — const float MaxIn = Table->TimeBias + (Table->EntryCount-1) * OneOverTimeScale;
663 Объявляет — FDistributionLookupTable OriginalTable = *Table;
666 Объявляет — const int32 MinSampleCount = 1;
667 Объявляет — const int32 MaxSampleCount = LOOKUP_TABLE_MAX_SAMPLES;
668 Цикл — for ( int32 SampleCount = MinSampleCount; SampleCount < MaxSampleCount; SampleCount <<= 1 )
670   Вызывает ResampleLookupTable( Table, OriginalTable, MinIn, MaxIn, SampleCount )
671   Если ( ComputeLookupTableError( *Table, OriginalTable, MinIn, MaxIn, LOOKUP_TABLE_MAX_SAMPLES ) < ErrorThreshold )
673     Завершает вызов без значения
678 Записывает в *Table значение OriginalTable
```

<a id="sym-1325526"></a>

## FRawDistribution::GetValue1

Source/Runtime/Engine/Private/Distributions.cpp, строка 681 · function

```
void FRawDistribution::GetValue1(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 681–699

```
683 Выбор ветви — switch (LookupTable.Op)
685   Ветка RDO_None
686     Вызывает GetValue1None(Time,Value)
687     Выходит из ближайшего цикла или switch — break;
688   Ветка RDO_Extreme
689     Вызывает GetValue1Extreme(Time,Value,Extreme,InRandomStream)
690     Выходит из ближайшего цикла или switch — break;
691   Ветка RDO_Random
692     Вызывает GetValue1Random(Time,Value,InRandomStream)
693     Выходит из ближайшего цикла или switch — break;
694   Ветка default
695     Вызывает checkSlow(0)
696     Записывает в *Value значение 0.0f
697     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325527"></a>

## FRawDistribution::GetValue3

Source/Runtime/Engine/Private/Distributions.cpp, строка 701 · function

```
void FRawDistribution::GetValue3(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 701–715

```
703 Выбор ветви — switch (LookupTable.Op)
705   Ветка RDO_None
706     Вызывает GetValue3None(Time,Value)
707     Выходит из ближайшего цикла или switch — break;
708   Ветка RDO_Extreme
709     Вызывает GetValue3Extreme(Time,Value,Extreme,InRandomStream)
710     Выходит из ближайшего цикла или switch — break;
711   Ветка RDO_Random
712     Вызывает GetValue3Random(Time,Value,InRandomStream)
713     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325528"></a>

## FRawDistribution::GetValue1Extreme

Source/Runtime/Engine/Private/Distributions.cpp, строка 717 · function

```
void FRawDistribution::GetValue1Extreme(float Time,float * InValue,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST с фрагментами · строки 717–729

```
719 Объявляет — float* RESTRICT Value = InValue;
720 Объявляет — const float* Entry1;
721 Объявляет — const float* Entry2;
722 Объявляет — float LerpAlpha = 0.0f;
723 Объявляет — float RandValue = DIST_GET_RANDOM_VALUE(InRandomStream);
724 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, LerpAlpha )
725 Объявляет — const float* RESTRICT NewEntry1 = Entry1;
726 Объявляет — const float* RESTRICT NewEntry2 = Entry2;
727 Объявляет — int32 InitialElement = ((Extreme > 0) || ((Extreme == 0) && (RandValue > 0.5f)));
728 Записывает в Value[0] значение FMath::Lerp(NewEntry1[InitialElement + 0], NewEntry2[InitialElement + 0], LerpAlpha)
```

<a id="sym-1325529"></a>

## FRawDistribution::GetValue3Extreme

Source/Runtime/Engine/Private/Distributions.cpp, строка 731 · function

```
void FRawDistribution::GetValue3Extreme(float Time,float * InValue,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST с фрагментами · строки 731–749

```
733 Объявляет — float* RESTRICT Value = InValue;
734 Объявляет — const float* Entry1;
735 Объявляет — const float* Entry2;
736 Объявляет — float LerpAlpha = 0.0f;
737 Объявляет — float RandValue = DIST_GET_RANDOM_VALUE(InRandomStream);
738 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, LerpAlpha )
739 Объявляет — const float* RESTRICT NewEntry1 = Entry1;
740 Объявляет — const float* RESTRICT NewEntry2 = Entry2;
741 Объявляет — int32 InitialElement = ((Extreme > 0) || ((Extreme == 0) && (RandValue > 0.5f)));
742 Обновляет InitialElement операцией *= с 3
743 Объявляет — float T0 = FMath::Lerp(NewEntry1[InitialElement + 0], NewEntry2[InitialElement + 0], LerpAlpha);
744 Объявляет — float T1 = FMath::Lerp(NewEntry1[InitialElement + 1], NewEntry2[InitialElement + 1], LerpAlpha);
745 Объявляет — float T2 = FMath::Lerp(NewEntry1[InitialElement + 2], NewEntry2[InitialElement + 2], LerpAlpha);
746 Записывает в Value[0] значение T0
747 Записывает в Value[1] значение T1
748 Записывает в Value[2] значение T2
```

<a id="sym-1325530"></a>

## FRawDistribution::GetValue1Random

Source/Runtime/Engine/Private/Distributions.cpp, строка 751 · function

```
void FRawDistribution::GetValue1Random(float Time,float * InValue,struct FRandomStream * InRandomStream) const
```

AST с фрагментами · строки 751–765

```
753 Объявляет — float* RESTRICT Value = InValue;
754 Объявляет — const float* Entry1;
755 Объявляет — const float* Entry2;
756 Объявляет — float LerpAlpha = 0.0f;
757 Объявляет — float RandValue = DIST_GET_RANDOM_VALUE(InRandomStream);
758 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, LerpAlpha )
759 Объявляет — const float* RESTRICT NewEntry1 = Entry1;
760 Объявляет — const float* RESTRICT NewEntry2 = Entry2;
761 Объявляет — float Value1,Value2;
762 Записывает в Value1 значение FMath::Lerp(NewEntry1[0], NewEntry2[0], LerpAlpha)
763 Записывает в Value2 значение FMath::Lerp(NewEntry1[1 + 0], NewEntry2[1 + 0], LerpAlpha)
764 Записывает в Value[0] значение Value1 + (Value2 - Value1) * RandValue
```

<a id="sym-1325531"></a>

## FRawDistribution::GetValue3Random

Source/Runtime/Engine/Private/Distributions.cpp, строка 767 · function

```
void FRawDistribution::GetValue3Random(float Time,float * InValue,struct FRandomStream * InRandomStream) const
```

AST с фрагментами · строки 767–810

```
769 Объявляет — float* RESTRICT Value = InValue;
770 Объявляет — const float* Entry1;
771 Объявляет — const float* Entry2;
772 Объявляет — float LerpAlpha = 0.0f;
773 Объявляет — FVector RandValues;
775 Записывает в RandValues[0] значение DIST_GET_RANDOM_VALUE(InRandomStream)
776 Записывает в RandValues[1] значение DIST_GET_RANDOM_VALUE(InRandomStream)
777 Записывает в RandValues[2] значение DIST_GET_RANDOM_VALUE(InRandomStream)
778 Выбор ветви — switch(LookupTable.LockFlag)
780   Ветка EDVLF_XY
781     Записывает в RandValues.Y значение RandValues.X
782     Выходит из ближайшего цикла или switch — break;
783   Ветка EDVLF_XZ
784     Записывает в RandValues.Z значение RandValues.X
785     Выходит из ближайшего цикла или switch — break;
786   Ветка EDVLF_YZ
787     Записывает в RandValues.Z значение RandValues.Y
788     Выходит из ближайшего цикла или switch — break;
789   Ветка EDVLF_XYZ
790     Записывает в RandValues.Y значение RandValues.X
791     Записывает в RandValues.Z значение RandValues.X
792     Выходит из ближайшего цикла или switch — break;
795 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, LerpAlpha )
796 Объявляет — const float* RESTRICT NewEntry1 = Entry1;
797 Объявляет — const float* RESTRICT NewEntry2 = Entry2;
798 Объявляет — float X0,X1;
799 Объявляет — float Y0,Y1;
800 Объявляет — float Z0,Z1;
801 Записывает в X0 значение FMath::Lerp(NewEntry1[0], NewEntry2[0], LerpAlpha)
802 Записывает в Y0 значение FMath::Lerp(NewEntry1[1], NewEntry2[1], LerpAlpha)
803 Записывает в Z0 значение FMath::Lerp(NewEntry1[2], NewEntry2[2], LerpAlpha)
804 Записывает в X1 значение FMath::Lerp(NewEntry1[3 + 0], NewEntry2[3 + 0], LerpAlpha)
805 Записывает в Y1 значение FMath::Lerp(NewEntry1[3 + 1], NewEntry2[3 + 1], LerpAlpha)
806 Записывает в Z1 значение FMath::Lerp(NewEntry1[3 + 2], NewEntry2[3 + 2], LerpAlpha)
807 Записывает в Value[0] значение X0 + (X1 - X0) * RandValues[0]
808 Записывает в Value[1] значение Y0 + (Y1 - Y0) * RandValues[1]
809 Записывает в Value[2] значение Z0 + (Z1 - Z0) * RandValues[2]
```

<a id="sym-1325532"></a>

## FRawDistribution::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 812 · function

```
void FRawDistribution::GetValue(float Time,float * Value,int32 NumCoords,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 812–848

```
814 Вызывает checkSlow(NumCoords == 3 || NumCoords == 1)
815 Выбор ветви — switch (LookupTable.Op)
817   Ветка RDO_None
818     Если (NumCoords == 1)
820       Вызывает GetValue1None(Time,Value)
822     Иначе
824       Вызывает GetValue3None(Time,Value)
826     Выходит из ближайшего цикла или switch — break;
827   Ветка RDO_Extreme
828     Если (NumCoords == 1)
830       Вызывает GetValue1Extreme(Time,Value,Extreme,InRandomStream)
832     Иначе
834       Вызывает GetValue3Extreme(Time,Value,Extreme,InRandomStream)
836     Выходит из ближайшего цикла или switch — break;
837   Ветка RDO_Random
838     Если (NumCoords == 1)
840       Вызывает GetValue1Random(Time,Value,InRandomStream)
842     Иначе
844       Вызывает GetValue3Random(Time,Value,InRandomStream)
846     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325533"></a>

## FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty

Source/Runtime/Engine/Private/Distributions.cpp, строка 850 · function

```
UObject * FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(FStructProperty * Property,uint8 * Data)
```

AST · строки 850–867

```
853 Если (Property->Struct->GetFName() == NAME_RawDistributionFloat)
856   Возвращает Property->ContainerPtrToValuePtr<FRawDistributionFloat>(Data)->Distribution
859 Иначе
859   Если (Property->Struct->GetFName() == NAME_RawDistributionVector)
862     Возвращает Property->ContainerPtrToValuePtr<FRawDistributionVector>(Data)->Distribution
866 Возвращает NULL
```

<a id="sym-1325534"></a>

## FRawDistributionFloat::Initialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 872 · function

```
void FRawDistributionFloat::Initialize()
```

AST · строки 872–924

```
875 Если ( Distribution == NULL )
877   Завершает вызов без значения
881 Объявляет — bool bNeedsUpdating = false;
882 Если (Distribution->bIsDirty || (LookupTable.IsEmpty() && Distribution->CanBeBaked()))
884   Если (!Distribution->bIsDirty)
886     Вызывает UE_LOGF(LogDistributions,Log,"Somehow Distribution %ls wasn't dirty, but its FRawDistribution wasn't ever initialized!", *Distribution->GetFullName())
888   Записывает в bNeedsUpdating значение true
891 Если (!bNeedsUpdating)
893   Завершает вызов без значения
895 Если (!GIsEditor && !IsInGameThread() && !IsInAsyncLoadingThread())
897   Завершает вызов без значения
899 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
902 Вызывает LookupTable.Empty()
907 Если (!Distribution->IsTemplate())
909   Записывает в Distribution->bIsDirty значение false
913 Если (!Distribution->CanBeBaked())
915   Завершает вызов без значения
919 Вызывает BuildLookupTable( &LookupTable, Distribution )
920 Вызывает OptimizeLookupTable( &LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
923 Вызывает Distribution->GetOutRange(MinValue, MaxValue)
```

<a id="sym-1325535"></a>

## FRawDistributionFloat::IsCreated

Source/Runtime/Engine/Private/Distributions.cpp, строка 927 · function

```
bool FRawDistributionFloat::IsCreated()
```

AST · строки 927–930

```
929 Возвращает HasLookupTable(/*bInitializeIfNeeded=*/ false) || (Distribution != nullptr)
```

<a id="sym-1325536"></a>

## FRawDistributionVector::IsCreated

Source/Runtime/Engine/Private/Distributions.cpp, строка 932 · function

```
bool FRawDistributionVector::IsCreated()
```

AST · строки 932–935

```
934 Возвращает HasLookupTable(/*bInitializeIfNeeded=*/ false) || (Distribution != nullptr)
```

<a id="sym-1325537"></a>

## FRawDistributionFloat::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 937 · function

```
float FRawDistributionFloat::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream)
```

AST · строки 937–954

```
939 Если (!HasLookupTable())
941   Если (!Distribution)
943     Возвращает 0.0f
945   Возвращает Distribution->GetValue(F, Data, InRandomStream)
949 Вызывает check(!LookupTable.IsEmpty())
951 Объявляет — float Value;
952 Вызывает FRawDistribution::GetValue1(F, &Value, 0, InRandomStream)
953 Возвращает Value
```

<a id="sym-1325538"></a>

## FRawDistributionFloat::GetFastRawDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 956 · function

```
const FRawDistribution * FRawDistributionFloat::GetFastRawDistribution()
```

AST · строки 956–967

```
958 Если (!IsSimple() || !HasLookupTable())
960   Возвращает 0
964 Вызывает check(!LookupTable.IsEmpty())
966 Возвращает this
```

<a id="sym-1325539"></a>

## FRawDistributionFloat::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 969 · function

```
void FRawDistributionFloat::GetOutRange(float & MinOut,float & MaxOut)
```

AST · строки 969–981

```
971 Если (!HasLookupTable() && Distribution)
973   Вызывает check(Distribution)
974   Вызывает Distribution->GetOutRange(MinOut, MaxOut)
976 Иначе
978   Записывает в MinOut значение MinValue
979   Записывает в MaxOut значение MaxValue
```

<a id="sym-1325540"></a>

## FRawDistributionFloat::InitLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 983 · function

```
void FRawDistributionFloat::InitLookupTable()
```

AST · строки 983–996

```
985 Ветка препроцессора — #if WITH_EDITOR
987   Если (Distribution)
989     Если ( GIsEditor || Distribution->bIsDirty)
991       Вызывает Distribution->ConditionalPostLoad()
992       Вызывает Initialize()
```

<a id="sym-1325541"></a>

## HasBakedDistributionDataHelper

Source/Runtime/Engine/Private/Distributions.cpp, строка 1000 · function

```
bool HasBakedDistributionDataHelper(const UDistribution * GivenDistribution)
```

AST · строки 1000–1057

```
1002 Если (UObject* Outer = GivenDistribution->GetOuter())
1004   Цикл — for (TFieldIterator<FProperty> It(Outer->GetClass()); It; ++It)
1006     Объявляет — FProperty* Property = *It;
1008     Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
1010       Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(StructProp, reinterpret_cast<uint8*>(Outer));
1011       Если (Distribution == GivenDistribution)
1013         Если (RawDistributionType* RawDistributionVector = StructProp->ContainerPtrToValuePtr<RawDistributionType>(reinterpret_cast<uint8*>(Outer)))
1015           Если (RawDistributionVector->HasLookupTable(false))
1017             Возвращает true
1021         Возвращает false
1024     Иначе
1024       Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
1026         Если (FStructProperty* InnerStructProp = CastField<FStructProperty>(ArrayProp->Inner))
1028           Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, Property->ContainerPtrToValuePtr<void>(Outer));
1029           Цикл — for (int32 Idx = 0; Idx < ArrayHelper.Num(); ++Idx)
1031             Цикл — for (FProperty* ArrayProperty = InnerStructProp->Struct->PropertyLink; ArrayProperty; ArrayProperty = ArrayProperty->PropertyLinkNext)
1033               Если (FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProperty))
1035                 Объявляет — UObject* Distribution = FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(ArrayStructProp, ArrayHelper.GetRawPtr(Idx));
1036                 Если (Distribution == GivenDistribution)
1038                   Если (RawDistributionType* RawDistributionVector = ArrayStructProp->ContainerPtrToValuePtr<RawDistributionType>(ArrayHelper.GetRawPtr(Idx)))
1040                     Если (RawDistributionVector->HasLookupTable(false))
1042                       Возвращает true
1046                   Возвращает false
1056 Возвращает false
```

<a id="sym-1325542"></a>

## UDistributionFloat::Serialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1060 · function

```
void UDistributionFloat::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1060–1072

```
1062 Ветка препроцессора — #if WITH_EDITOR
1063   Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
1065   Если (UnderlyingArchive.IsCooking() || UnderlyingArchive.IsSaving())
1067     Записывает в bBakedDataSuccesfully значение HasBakedDistributionDataHelper<FRawDistributionFloat>(this)
1071 Вызывает Super::Serialize(Record)
```

<a id="sym-1325543"></a>

## UDistributionFloat::NeedsLoadForClient

Source/Runtime/Engine/Private/Distributions.cpp, строка 1075 · function

```
bool UDistributionFloat::NeedsLoadForClient() const
```

AST · строки 1075–1085

```
1077 Ветка препроцессора — #if DISTRIBUTIONS_BAKES_OUT
1078   Если (CanBeBaked() && HasBakedSuccesfully())
1080     Возвращает false
1084 Возвращает true
```

<a id="sym-1325544"></a>

## UDistributionFloat::NeedsLoadForServer

Source/Runtime/Engine/Private/Distributions.cpp, строка 1088 · function

```
bool UDistributionFloat::NeedsLoadForServer() const
```

AST · строки 1088–1098

```
1090 Ветка препроцессора — #if DISTRIBUTIONS_BAKES_OUT
1091   Если (CanBeBaked() && HasBakedSuccesfully())
1093     Возвращает false
1097 Возвращает true
```

<a id="sym-1325545"></a>

## UDistributionFloat::NeedsLoadForEditorGame

Source/Runtime/Engine/Private/Distributions.cpp, строка 1100 · function

```
bool UDistributionFloat::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1100–1103

```
1102 Возвращает true
```

<a id="sym-1325546"></a>

## UDistributionFloat::PostEditChangeProperty

Source/Runtime/Engine/Private/Distributions.cpp, строка 1106 · function

```
void UDistributionFloat::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1106–1110

```
1108 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1109 Записывает в bIsDirty значение true
```

<a id="sym-1325547"></a>

## UDistributionFloat::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1113 · function

```
float UDistributionFloat::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

AST · строки 1113–1116

```
1115 Возвращает 0.0
```

<a id="sym-1325548"></a>

## UDistributionFloat::GetFloatValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1118 · function

```
float UDistributionFloat::GetFloatValue(float F)
```

Возвращает результат GetValue с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1121

```
1120 Возвращает GetValue(F)
```

<a id="sym-1325549"></a>

## UDistributionFloat::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1123 · function

```
void UDistributionFloat::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 1123–1127

```
1125 Записывает в MinIn значение 0.0f
1126 Записывает в MaxIn значение 0.0f
```

<a id="sym-1325550"></a>

## UDistributionFloat::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1129 · function

```
void UDistributionFloat::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 1129–1133

```
1131 Записывает в MinOut значение 0.0f
1132 Записывает в MaxOut значение 0.0f
```

<a id="sym-1325551"></a>

## UDistributionFloat::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 1136 · function

```
uint32 UDistributionFloat::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 1136–1140

```
1138 Записывает в Values[0] значение GetValue(Time)
1139 Возвращает 1
```

<a id="sym-1325552"></a>

## FRawDistributionVector::Initialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1143 · function

```
void FRawDistributionVector::Initialize()
```

AST · строки 1143–1196

```
1146 Если ( Distribution == NULL )
1148   Завершает вызов без значения
1152 Вызывает Distribution->GetOutRange(MinValue, MaxValue)
1153 Вызывает Distribution->GetRange(MinValueVec, MaxValueVec)
1156 Объявляет — bool bNeedsUpdating = false;
1157 Если (Distribution->bIsDirty || (LookupTable.IsEmpty() && Distribution->CanBeBaked()))
1159   Если (!Distribution->bIsDirty)
1161     Вызывает UE_LOGF(LogDistributions,Log,"Somehow Distribution %ls wasn't dirty, but its FRawDistribution wasn't ever initialized!", *Distribution->GetFullName())
1163   Записывает в bNeedsUpdating значение true
1167 Если (!bNeedsUpdating)
1169   Завершает вызов без значения
1171 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread())
1174 Вызывает LookupTable.Empty()
1179 Если (!Distribution->IsTemplate())
1181   Записывает в Distribution->bIsDirty значение false
1185 Если (!Distribution->CanBeBaked())
1187   Завершает вызов без значения
1191 Вызывает BuildLookupTable( &LookupTable, Distribution )
1192 Объявляет — const float MinIn = LookupTable.TimeBias;
1193 Объявляет — const float MaxIn = MinIn + (LookupTable.EntryCount-1) * (LookupTable.TimeScale == 0.0f ? 0.0f : (1.0f / LookupTable.TimeScale));
1194 Вызывает OptimizeLookupTable( &LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325553"></a>

## FRawDistributionVector::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1199 · function

```
FVector FRawDistributionVector::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream)
```

AST · строки 1199–1216

```
1201 Если (!HasLookupTable())
1203   Если (!Distribution)
1205     Возвращает FVector::ZeroVector
1207   Возвращает Distribution->GetValue(F, Data, Extreme, InRandomStream)
1211 Вызывает check(!LookupTable.IsEmpty())
1213 Объявляет — FVector3f Value;
1214 Вызывает FRawDistribution::GetValue3(F, &Value.X, Extreme, InRandomStream)
1215 Возвращает (FVector)Value
```

<a id="sym-1325554"></a>

## FRawDistributionVector::GetFastRawDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1218 · function

```
const FRawDistribution * FRawDistributionVector::GetFastRawDistribution()
```

AST · строки 1218–1229

```
1220 Если (!IsSimple() || !HasLookupTable())
1222   Возвращает 0
1226 Вызывает check(!LookupTable.IsEmpty())
1228 Возвращает this
```

<a id="sym-1325555"></a>

## FRawDistributionVector::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1231 · function

```
void FRawDistributionVector::GetOutRange(float & MinOut,float & MaxOut)
```

AST · строки 1231–1243

```
1233 Если (!HasLookupTable() && Distribution)
1235   Вызывает check(Distribution)
1236   Вызывает Distribution->GetOutRange(MinOut, MaxOut)
1238 Иначе
1240   Записывает в MinOut значение MinValue
1241   Записывает в MaxOut значение MaxValue
```

<a id="sym-1325556"></a>

## FRawDistributionVector::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1245 · function

```
void FRawDistributionVector::GetRange(FVector & MinOut,FVector & MaxOut)
```

AST · строки 1245–1257

```
1247 Если (Distribution)
1249   Вызывает check(Distribution)
1250   Вызывает Distribution->GetRange(MinOut, MaxOut)
1252 Иначе
1254   Записывает в MinOut значение MinValueVec
1255   Записывает в MaxOut значение MaxValueVec
```

<a id="sym-1325557"></a>

## FRawDistributionVector::InitLookupTable

Source/Runtime/Engine/Private/Distributions.cpp, строка 1259 · function

```
void FRawDistributionVector::InitLookupTable()
```

AST · строки 1259–1268

```
1261 Ветка препроцессора — #if WITH_EDITOR
1263   Если ( GIsEditor || (Distribution && Distribution->bIsDirty) )
1265     Вызывает Initialize()
```

<a id="sym-1325558"></a>

## UDistributionVector::Serialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1270 · function

```
void UDistributionVector::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1270–1282

```
1272 Ветка препроцессора — #if WITH_EDITOR
1273   Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
1275   Если (UnderlyingArchive.IsCooking() || UnderlyingArchive.IsSaving())
1277     Записывает в bBakedDataSuccesfully значение HasBakedDistributionDataHelper<FRawDistributionVector>(this)
1281 Вызывает Super::Serialize(Record)
```

<a id="sym-1325559"></a>

## UDistributionVector::NeedsLoadForClient

Source/Runtime/Engine/Private/Distributions.cpp, строка 1284 · function

```
bool UDistributionVector::NeedsLoadForClient() const
```

AST · строки 1284–1294

```
1286 Ветка препроцессора — #if DISTRIBUTIONS_BAKES_OUT
1287   Если (CanBeBaked() && HasBakedSuccesfully())
1289     Возвращает false
1293 Возвращает true
```

<a id="sym-1325560"></a>

## UDistributionVector::NeedsLoadForServer

Source/Runtime/Engine/Private/Distributions.cpp, строка 1296 · function

```
bool UDistributionVector::NeedsLoadForServer() const
```

AST · строки 1296–1306

```
1298 Ветка препроцессора — #if DISTRIBUTIONS_BAKES_OUT
1299   Если (CanBeBaked() && HasBakedSuccesfully())
1301     Возвращает false
1305 Возвращает true
```

<a id="sym-1325561"></a>

## UDistributionVector::NeedsLoadForEditorGame

Source/Runtime/Engine/Private/Distributions.cpp, строка 1308 · function

```
bool UDistributionVector::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1308–1311

```
1310 Возвращает true
```

<a id="sym-1325562"></a>

## UDistributionVector::PostEditChangeProperty

Source/Runtime/Engine/Private/Distributions.cpp, строка 1314 · function

```
void UDistributionVector::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1314–1318

```
1316 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1317 Записывает в bIsDirty значение true
```

<a id="sym-1325563"></a>

## UDistributionVector::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1321 · function

```
FVector UDistributionVector::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 1321–1324

```
1323 Возвращает FVector::ZeroVector
```

<a id="sym-1325564"></a>

## UDistributionVector::GetVectorValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1326 · function

```
FVector UDistributionVector::GetVectorValue(float F)
```

Возвращает результат GetValue с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1326–1329

```
1328 Возвращает GetValue(F)
```

<a id="sym-1325565"></a>

## UDistributionVector::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1331 · function

```
void UDistributionVector::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 1331–1335

```
1333 Записывает в MinIn значение 0.0f
1334 Записывает в MaxIn значение 0.0f
```

<a id="sym-1325566"></a>

## UDistributionVector::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1337 · function

```
void UDistributionVector::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 1337–1341

```
1339 Записывает в MinOut значение 0.0f
1340 Записывает в MaxOut значение 0.0f
```

<a id="sym-1325567"></a>

## UDistributionVector::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1343 · function

```
void UDistributionVector::GetRange(FVector & OutMin,FVector & OutMax) const
```

AST · строки 1343–1347

```
1345 Записывает в OutMin значение FVector::ZeroVector
1346 Записывает в OutMax значение FVector::ZeroVector
```

<a id="sym-1325568"></a>

## UDistributionVector::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 1350 · function

```
uint32 UDistributionVector::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 1350–1357

```
1352 Объявляет — FVector Value = GetValue(Time);
1353 Записывает в Values[0] значение Value.X
1354 Записывает в Values[1] значение Value.Y
1355 Записывает в Values[2] значение Value.Z
1356 Возвращает 3
```

<a id="sym-1325569"></a>

## FFloatDistribution::FFloatDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1359 · function

```
FFloatDistribution::FFloatDistribution()
```

Передаёт управление BuildZeroLookupTable с аргументами  &LookupTable, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 1359–1362

```
1361 Вызывает BuildZeroLookupTable( &LookupTable, 1 )
```

<a id="sym-1325570"></a>

## FVectorDistribution::FVectorDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1365 · function

```
FVectorDistribution::FVectorDistribution()
```

Передаёт управление BuildZeroLookupTable с аргументами  &LookupTable, 3 . Сам вызов записан как отдельная инструкция.

AST · строки 1365–1368

```
1367 Вызывает BuildZeroLookupTable( &LookupTable, 3 )
```

<a id="sym-1325571"></a>

## FVector4Distribution::FVector4Distribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1371 · function

```
FVector4Distribution::FVector4Distribution()
```

Передаёт управление BuildZeroLookupTable с аргументами  &LookupTable, 4 . Сам вызов записан как отдельная инструкция.

AST · строки 1371–1374

```
1373 Вызывает BuildZeroLookupTable( &LookupTable, 4 )
```

<a id="sym-1325572"></a>

## FComposableDistribution::BuildFloat

Source/Runtime/Engine/Private/Distributions.cpp, строка 1377 · function

```
void FComposableDistribution::BuildFloat(FFloatDistribution & OutDistribution,const FComposableFloatDistribution & X)
```

AST · строки 1377–1383

```
1379 Вызывает checkDistribution( X.LookupTable.GetValuesPerEntry() == 1 )
1381 Записывает в OutDistribution.LookupTable значение X.LookupTable
1382 Вызывает OptimizeLookupTable( &OutDistribution.LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325573"></a>

## FComposableDistribution::BuildVector

Source/Runtime/Engine/Private/Distributions.cpp, строка 1385 · function

```
void FComposableDistribution::BuildVector(FVectorDistribution & OutDistribution,const FComposableVectorDistribution & XYZ)
```

AST · строки 1385–1391

```
1387 Вызывает checkDistribution( XYZ.LookupTable.GetValuesPerEntry() == 3 )
1389 Записывает в OutDistribution.LookupTable значение XYZ.LookupTable
1390 Вызывает OptimizeLookupTable( &OutDistribution.LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325574"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Private/Distributions.cpp, строка 1393 · function

```
void FComposableDistribution::BuildVector4(FVector4Distribution & OutDistribution,const class FComposableVectorDistribution & XYZ,const class FComposableFloatDistribution & W)
```

AST · строки 1393–1401

```
1395 Вызывает checkDistribution( XYZ.LookupTable.GetValuesPerEntry() == 3 )
1396 Вызывает checkDistribution( W.LookupTable.GetValuesPerEntry() == 1 )
1398 Записывает в OutDistribution.LookupTable значение XYZ.LookupTable
1399 Вызывает AppendLookupTable( &OutDistribution.LookupTable, W.LookupTable )
1400 Вызывает OptimizeLookupTable( &OutDistribution.LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325575"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Private/Distributions.cpp, строка 1404 · function

```
void FComposableDistribution::BuildVector4(class FVector4Distribution & OutDistribution,const class FComposableVectorDistribution & XY0,const class FComposableFloatDistribution & Z,const class FComposableFloatDistribution & W)
```

AST · строки 1404–1419

```
1410 Вызывает checkDistribution( XY0.LookupTable.GetValuesPerEntry() == 3 )
1411 Вызывает checkDistribution( Z.LookupTable.GetValuesPerEntry() == 1 )
1412 Вызывает checkDistribution( W.LookupTable.GetValuesPerEntry() == 1 )
1414 Записывает в OutDistribution.LookupTable значение XY0.LookupTable
1415 Вызывает SliceLookupTable( &OutDistribution.LookupTable, 2 )
1416 Вызывает AppendLookupTable( &OutDistribution.LookupTable, Z.LookupTable )
1417 Вызывает AppendLookupTable( &OutDistribution.LookupTable, W.LookupTable )
1418 Вызывает OptimizeLookupTable( &OutDistribution.LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325576"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Private/Distributions.cpp, строка 1421 · function

```
void FComposableDistribution::BuildVector4(FVector4Distribution & OutDistribution,const class FComposableFloatDistribution & X,const class FComposableFloatDistribution & Y,const class FComposableFloatDistribution & Z,const class FComposableFloatDistribution & W)
```

AST · строки 1421–1438

```
1428 Вызывает checkDistribution( X.LookupTable.GetValuesPerEntry() == 1 )
1429 Вызывает checkDistribution( Y.LookupTable.GetValuesPerEntry() == 1 )
1430 Вызывает checkDistribution( Z.LookupTable.GetValuesPerEntry() == 1 )
1431 Вызывает checkDistribution( W.LookupTable.GetValuesPerEntry() == 1 )
1433 Записывает в OutDistribution.LookupTable значение X.LookupTable
1434 Вызывает AppendLookupTable( &OutDistribution.LookupTable, Y.LookupTable )
1435 Вызывает AppendLookupTable( &OutDistribution.LookupTable, Z.LookupTable )
1436 Вызывает AppendLookupTable( &OutDistribution.LookupTable, W.LookupTable )
1437 Вызывает OptimizeLookupTable( &OutDistribution.LookupTable, LOOKUP_TABLE_ERROR_THRESHOLD )
```

<a id="sym-1325577"></a>

## FComposableDistribution::QuantizeVector4

Source/Runtime/Engine/Private/Distributions.cpp, строка 1441 · function

```
void FComposableDistribution::QuantizeVector4(TArray<FColor> & OutQuantizedSamples,FVector4 & OutScale,FVector4 & OutBias,const FVector4Distribution & Distribution)
```

AST с фрагментами · строки 1441–1504

```
1447 Объявляет — FVector4 Mins( +FLT_MAX, +FLT_MAX, +FLT_MAX, +FLT_MAX );
1448 Объявляет — FVector4 Maxs( -FLT_MAX, -FLT_MAX, -FLT_MAX, -FLT_MAX );
1449 Объявляет — const FDistributionLookupTable& Table = Distribution.LookupTable;
1450 Объявляет — const int32 EntryCount = Table.EntryCount;
1451 Объявляет — const int32 EntryStride = Table.EntryStride;
1452 Объявляет — const float* RESTRICT Values = Table.Values.GetData();
1455 Цикл — for ( int32 EntryIndex = 0; EntryIndex < EntryCount; ++EntryIndex )
1457   Записывает в Mins.X значение FMath::Min<float>( Mins.X, Values[0] )
1458   Записывает в Mins.Y значение FMath::Min<float>( Mins.Y, Values[1] )
1459   Записывает в Mins.Z значение FMath::Min<float>( Mins.Z, Values[2] )
1460   Записывает в Mins.W значение FMath::Min<float>( Mins.W, Values[3] )
1462   Записывает в Maxs.X значение FMath::Max<float>( Maxs.X, Values[0] )
1463   Записывает в Maxs.Y значение FMath::Max<float>( Maxs.Y, Values[1] )
1464   Записывает в Maxs.Z значение FMath::Max<float>( Maxs.Z, Values[2] )
1465   Записывает в Maxs.W значение FMath::Max<float>( Maxs.W, Values[3] )
1467   Обновляет Values операцией += с EntryStride
1471 Объявляет — const FVector4 Scale( Maxs - Mins );
1472 Объявляет — const FVector4 InvScale( (Scale.X > UE_KINDA_SMALL_NUMBER ? (1.0f / Scale.X) : 0.0f) * 255.0f, (Scale.Y > UE_KINDA_SMALL_NUMBER ? (1.0f / Scale.Y) : 0.0f) * 255.0f, (Scale.Z > UE_KINDA_SMALL_NUMBER ? (1.0f / Scale.Z) : 0.0f) * 255.0f, (Scale.W > UE_KINDA_SMALL_NUMBER ? (1.0f / Scale.W) : 0.0f) * 255.0f );
1478 Объявляет — const FVector4 Bias( Mins );
1481 Если ( EntryCount == 1 )
1483   Записывает в OutScale значение Scale
1484   Записывает в OutBias значение Bias
1485   Завершает вызов без значения
1489 Вызывает OutQuantizedSamples.Empty( EntryCount )
1490 Вызывает OutQuantizedSamples.AddUninitialized( EntryCount )
1491 Операция — FColor* RESTRICT QuantizedValues = OutQuantizedSamples.GetData()
1492 Записывает в Values значение Table.Values.GetData()
1493 Цикл — for ( int32 EntryIndex = 0; EntryIndex < EntryCount; ++EntryIndex )
1495   Записывает в QuantizedValues->R значение FMath::Clamp<int32>( FMath::TruncToInt( (Values[0] - Bias.X) * InvScale.X ), 0, 255 )
1496   Записывает в QuantizedValues->G значение FMath::Clamp<int32>( FMath::TruncToInt( (Values[1] - Bias.Y) * InvScale.Y ), 0, 255 )
1497   Записывает в QuantizedValues->B значение FMath::Clamp<int32>( FMath::TruncToInt( (Values[2] - Bias.Z) * InvScale.Z ), 0, 255 )
1498   Записывает в QuantizedValues->A значение FMath::Clamp<int32>( FMath::TruncToInt( (Values[3] - Bias.W) * InvScale.W ), 0, 255 )
1499   Обновляет Values операцией += с EntryStride
1500   Операция — QuantizedValues++
1502 Записывает в OutScale значение Scale
1503 Записывает в OutBias значение Bias
```

<a id="sym-1325578"></a>

## FComposableFloatDistribution::FComposableFloatDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1506 · function

```
FComposableFloatDistribution::FComposableFloatDistribution()
```

Передаёт управление BuildZeroLookupTable с аргументами  &LookupTable, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 1506–1509

```
1508 Вызывает BuildZeroLookupTable( &LookupTable, 1 )
```

<a id="sym-1325579"></a>

## FComposableFloatDistribution::Initialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1511 · function

```
void FComposableFloatDistribution::Initialize(const UDistributionFloat * FloatDistribution)
```

AST · строки 1511–1523

```
1513 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
1514 Если ( FloatDistribution != NULL && FloatDistribution->CanBeBaked() )
1516   Вызывает BuildLookupTable( &LookupTable, FloatDistribution )
1518 Иначе
1520   Вызывает BuildZeroLookupTable( &LookupTable, 1 )
1522 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
```

<a id="sym-1325580"></a>

## FComposableFloatDistribution::InitializeWithConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 1525 · function

```
void FComposableFloatDistribution::InitializeWithConstant(float Value)
```

AST · строки 1525–1530

```
1527 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
1528 Вызывает BuildConstantLookupTable( &LookupTable, 1, &Value )
1529 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
```

<a id="sym-1325581"></a>

## FComposableFloatDistribution::ScaleByConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 1532 · function

```
void FComposableFloatDistribution::ScaleByConstant(float Scale)
```

AST · строки 1532–1537

```
1534 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
1535 Вызывает ScaleLookupTableByConstant( &LookupTable, Scale )
1536 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
```

<a id="sym-1325582"></a>

## FComposableFloatDistribution::ScaleByDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1539 · function

```
void FComposableFloatDistribution::ScaleByDistribution(const UDistributionFloat * FloatDistribution)
```

AST · строки 1539–1553

```
1541 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
1542 Если ( FloatDistribution && FloatDistribution->CanBeBaked() )
1544   Объявляет — FDistributionLookupTable TableToScaleBy;
1545   Вызывает BuildLookupTable( &TableToScaleBy, FloatDistribution )
1546   Вызывает ScaleLookupTableByLookupTable( &LookupTable, TableToScaleBy )
1548 Иначе
1550   Вызывает BuildZeroLookupTable( &LookupTable, 1 )
1552 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
```

<a id="sym-1325583"></a>

## FComposableFloatDistribution::AddDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1555 · function

```
void FComposableFloatDistribution::AddDistribution(const UDistributionFloat * FloatDistribution)
```

AST · строки 1555–1565

```
1557 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
1558 Если ( FloatDistribution && FloatDistribution->CanBeBaked() )
1560   Объявляет — FDistributionLookupTable TableToAdd;
1561   Вызывает BuildLookupTable( &TableToAdd, FloatDistribution )
1562   Вызывает AddLookupTableToLookupTable( &LookupTable, TableToAdd )
1564 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
```

<a id="sym-1325584"></a>

## FComposableFloatDistribution::Normalize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1567 · function

```
void FComposableFloatDistribution::Normalize(float * OutScale,float * OutBias)
```

AST · строки 1567–1580

```
1569 Объявляет — float MinValue, MaxValue;
1570 Объявляет — float InvScale, InvBias;
1572 Вызывает LookupTable.GetRange( &MinValue, &MaxValue )
1573 Записывает в *OutBias значение MinValue
1574 Записывает в InvBias значение -MinValue
1575 Записывает в *OutScale значение MaxValue - MinValue
1576 Записывает в InvScale значение (FMath::Abs(MaxValue - MinValue) > UE_SMALL_NUMBER) ? (1.0f / (MaxValue - MinValue)) : 1.0f
1578 Вызывает AddConstantToLookupTable( &LookupTable, &InvBias, 1 )
1579 Вызывает ScaleLookupTableByConstant( &LookupTable, InvScale )
```

<a id="sym-1325585"></a>

## FComposableFloatDistribution::Resample

Source/Runtime/Engine/Private/Distributions.cpp, строка 1582 · function

```
void FComposableFloatDistribution::Resample(float MinIn,float MaxIn)
```

AST · строки 1582–1586

```
1584 Объявляет — FDistributionLookupTable OldTable = LookupTable;
1585 Вызывает ResampleLookupTable( &LookupTable, OldTable, MinIn, MaxIn, LOOKUP_TABLE_MAX_SAMPLES )
```

<a id="sym-1325586"></a>

## FComposableVectorDistribution::FComposableVectorDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1589 · function

```
FComposableVectorDistribution::FComposableVectorDistribution()
```

AST · строки 1589–1593

```
1591 Объявляет — const float Zero[3] = {0};
1592 Вызывает BuildZeroLookupTable( &LookupTable, 3 )
```

<a id="sym-1325587"></a>

## FComposableVectorDistribution::Initialize

Source/Runtime/Engine/Private/Distributions.cpp, строка 1595 · function

```
void FComposableVectorDistribution::Initialize(const UDistributionVector * VectorDistribution)
```

AST · строки 1595–1607

```
1597 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1598 Если ( VectorDistribution != NULL && VectorDistribution->CanBeBaked() )
1600   Вызывает BuildLookupTable( &LookupTable, VectorDistribution )
1602 Иначе
1604   Вызывает BuildZeroLookupTable( &LookupTable, 3 )
1606 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325588"></a>

## FComposableVectorDistribution::InitializeWithConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 1609 · function

```
void FComposableVectorDistribution::InitializeWithConstant(const FVector & Value)
```

AST · строки 1609–1615

```
1611 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1612 Объявляет — FVector3f AsFloat = (FVector3f)Value;
1613 Вызывает BuildConstantLookupTable(&LookupTable, 3, (float*)&AsFloat)
1614 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325589"></a>

## FComposableVectorDistribution::ScaleByConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 1617 · function

```
void FComposableVectorDistribution::ScaleByConstant(float Scale)
```

AST · строки 1617–1622

```
1619 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1620 Вызывает ScaleLookupTableByConstant(&LookupTable, Scale)
1621 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325590"></a>

## FComposableVectorDistribution::ScaleByConstantVector

Source/Runtime/Engine/Private/Distributions.cpp, строка 1624 · function

```
void FComposableVectorDistribution::ScaleByConstantVector(const FVector & Scale)
```

AST · строки 1624–1630

```
1626 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1627 Объявляет — FVector3f AsFloat = (FVector3f)Scale;
1628 Вызывает ScaleLookupTableByConstants(&LookupTable, (const float*)&AsFloat, 3)
1629 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325591"></a>

## FComposableVectorDistribution::AddConstantVector

Source/Runtime/Engine/Private/Distributions.cpp, строка 1632 · function

```
void FComposableVectorDistribution::AddConstantVector(const FVector & Value)
```

AST · строки 1632–1638

```
1634 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1635 Объявляет — FVector3f AsFloat = (FVector3f)Value;
1636 Вызывает AddConstantToLookupTable( &LookupTable, (const float*)&AsFloat, 3 )
1637 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325592"></a>

## FComposableVectorDistribution::ScaleByDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1640 · function

```
void FComposableVectorDistribution::ScaleByDistribution(const UDistributionFloat * FloatDistribution)
```

AST · строки 1640–1654

```
1642 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1643 Если ( FloatDistribution && FloatDistribution->CanBeBaked() )
1645   Объявляет — FDistributionLookupTable TableToScaleBy;
1646   Вызывает BuildLookupTable( &TableToScaleBy, FloatDistribution )
1647   Вызывает ScaleLookupTableByLookupTable( &LookupTable, TableToScaleBy )
1649 Иначе
1651   Вызывает BuildZeroLookupTable( &LookupTable, 3 )
1653 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325593"></a>

## FComposableVectorDistribution::ScaleByVectorDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1656 · function

```
void FComposableVectorDistribution::ScaleByVectorDistribution(const UDistributionVector * VectorDistribution)
```

AST · строки 1656–1670

```
1658 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1659 Если ( VectorDistribution && VectorDistribution->CanBeBaked() )
1661   Объявляет — FDistributionLookupTable TableToScaleBy;
1662   Вызывает BuildLookupTable( &TableToScaleBy, VectorDistribution )
1663   Вызывает ScaleLookupTableByLookupTable( &LookupTable, TableToScaleBy )
1665 Иначе
1667   Вызывает BuildZeroLookupTable( &LookupTable, 3 )
1669 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325594"></a>

## FComposableVectorDistribution::AddDistribution

Source/Runtime/Engine/Private/Distributions.cpp, строка 1672 · function

```
void FComposableVectorDistribution::AddDistribution(const UDistributionVector * VectorDistribution)
```

AST · строки 1672–1682

```
1674 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1675 Если ( VectorDistribution && VectorDistribution->CanBeBaked() )
1677   Объявляет — FDistributionLookupTable TableToAdd;
1678   Вызывает BuildLookupTable( &TableToAdd, VectorDistribution )
1679   Вызывает AddLookupTableToLookupTable( &LookupTable, TableToAdd )
1681 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325595"></a>

## FComposableVectorDistribution::Splat

Source/Runtime/Engine/Private/Distributions.cpp, строка 1684 · function

```
void FComposableVectorDistribution::Splat(int32 ChannelIndex)
```

AST · строки 1684–1700

```
1686 Вызывает check( ChannelIndex >= 0 && ChannelIndex <= 3 )
1687 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
1689 Объявляет — const int32 ValueCount = LookupTable.Values.Num();
1690 Цикл — for ( int32 Index = 0; Index < ValueCount; Index += 3 )
1692   Объявляет — float* Entry = &LookupTable.Values[Index];
1693   Объявляет — const float ValueToSplat = Entry[ChannelIndex];
1694   Цикл — for ( int32 ValueIndex = 0; ValueIndex < 3; ++ValueIndex )
1696     Записывает в Entry[ValueIndex] значение ValueToSplat
1699 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
```

<a id="sym-1325596"></a>

## FComposableVectorDistribution::Resample

Source/Runtime/Engine/Private/Distributions.cpp, строка 1702 · function

```
void FComposableVectorDistribution::Resample(float MinIn,float MaxIn)
```

AST · строки 1702–1706

```
1704 Объявляет — FDistributionLookupTable OldTable = LookupTable;
1705 Вызывает ResampleLookupTable( &LookupTable, OldTable, MinIn, MaxIn, LOOKUP_TABLE_MAX_SAMPLES )
```

<a id="sym-1325597"></a>

## UDistributionFloatConstant::UDistributionFloatConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 1708 · function

```
UDistributionFloatConstant::UDistributionFloatConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1708–1711

```
1709 Инициализирует — : Super(ObjectInitializer)
1710 Пустое тело функции.
```

<a id="sym-1325598"></a>

## UDistributionFloatConstant::PostInitProperties

Source/Runtime/Engine/Private/Distributions.cpp, строка 1713 · function

```
void UDistributionFloatConstant::PostInitProperties()
```

AST · строки 1713–1722

```
1715 Вызывает Super::PostInitProperties()
1716 Если (HasAnyFlags(RF_NeedLoad) && (GetOuter()->IsA(UParticleModule::StaticClass()) || GetOuter()->IsA(USoundNode::StaticClass())))
1720   Записывает в Constant значение UDistribution::DefaultValue
```

<a id="sym-1325599"></a>

## UDistributionFloatConstant::PostLoad

Source/Runtime/Engine/Private/Distributions.cpp, строка 1724 · function

```
void UDistributionFloatConstant::PostLoad()
```

AST · строки 1724–1732

```
1726 Вызывает Super::PostLoad()
1727 Если (Constant == UDistribution::DefaultValue)
1730   Записывает в Constant значение 0.0f
```

<a id="sym-1325600"></a>

## UDistributionFloatConstant::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1734 · function

```
float UDistributionFloatConstant::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

AST · строки 1734–1737

```
1736 Возвращает Constant
```

<a id="sym-1325601"></a>

## UDistributionFloatConstant::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 1740 · function

```
int32 UDistributionFloatConstant::GetNumKeys() const
```

AST · строки 1740–1743

```
1742 Возвращает 1
```

<a id="sym-1325602"></a>

## UDistributionFloatConstant::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 1745 · function

```
int32 UDistributionFloatConstant::GetNumSubCurves() const
```

AST · строки 1745–1748

```
1747 Возвращает 1
```

<a id="sym-1325603"></a>

## UDistributionFloatConstant::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 1750 · function

```
float UDistributionFloatConstant::GetKeyIn(int32 KeyIndex)
```

AST · строки 1750–1754

```
1752 Вызывает check( KeyIndex == 0 )
1753 Возвращает 0.f
```

<a id="sym-1325604"></a>

## UDistributionFloatConstant::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 1756 · function

```
float UDistributionFloatConstant::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 1756–1761

```
1758 Вызывает check( SubIndex == 0 )
1759 Вызывает check( KeyIndex == 0 )
1760 Возвращает Constant
```

<a id="sym-1325605"></a>

## UDistributionFloatConstant::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 1763 · function

```
FColor UDistributionFloatConstant::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 1763–1772

```
1766 Вызывает check( SubIndex == 0 )
1768 Вызывает check( KeyIndex == 0 )
1771 Возвращает FColor::Red
```

<a id="sym-1325606"></a>

## UDistributionFloatConstant::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1774 · function

```
void UDistributionFloatConstant::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 1774–1778

```
1776 Записывает в MinIn значение 0.f
1777 Записывает в MaxIn значение 0.f
```

<a id="sym-1325607"></a>

## UDistributionFloatConstant::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1780 · function

```
void UDistributionFloatConstant::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 1780–1784

```
1782 Записывает в MinOut значение Constant
1783 Записывает в MaxOut значение Constant
```

<a id="sym-1325608"></a>

## UDistributionFloatConstant::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 1786 · function

```
EInterpCurveMode UDistributionFloatConstant::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 1786–1790

```
1788 Вызывает check( KeyIndex == 0 )
1789 Возвращает CIM_Constant
```

<a id="sym-1325609"></a>

## UDistributionFloatConstant::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 1792 · function

```
void UDistributionFloatConstant::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 1792–1798

```
1794 Вызывает check( SubIndex == 0 )
1795 Вызывает check( KeyIndex == 0 )
1796 Записывает в ArriveTangent значение 0.f
1797 Записывает в LeaveTangent значение 0.f
```

<a id="sym-1325610"></a>

## UDistributionFloatConstant::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 1800 · function

```
float UDistributionFloatConstant::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 1800–1804

```
1802 Вызывает check(SubIndex == 0)
1803 Возвращает Constant
```

<a id="sym-1325611"></a>

## UDistributionFloatConstant::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 1806 · function

```
int32 UDistributionFloatConstant::CreateNewKey(float KeyIn)
```

AST · строки 1806–1809

```
1808 Возвращает 0
```

<a id="sym-1325612"></a>

## UDistributionFloatConstant::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 1811 · function

```
void UDistributionFloatConstant::DeleteKey(int32 KeyIndex)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 1811–1814

```
1813 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325613"></a>

## UDistributionFloatConstant::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 1816 · function

```
int32 UDistributionFloatConstant::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 1816–1820

```
1818 Вызывает check( KeyIndex == 0 )
1819 Возвращает 0
```

<a id="sym-1325614"></a>

## UDistributionFloatConstant::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 1822 · function

```
void UDistributionFloatConstant::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 1822–1829

```
1824 Вызывает check( SubIndex == 0 )
1825 Вызывает check( KeyIndex == 0 )
1826 Записывает в Constant значение NewOutVal
1828 Записывает в bIsDirty значение true
```

<a id="sym-1325615"></a>

## UDistributionFloatConstant::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 1831 · function

```
void UDistributionFloatConstant::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 1831–1834

```
1833 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325616"></a>

## UDistributionFloatConstant::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 1836 · function

```
void UDistributionFloatConstant::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 1836–1840

```
1838 Вызывает check( SubIndex == 0 )
1839 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325617"></a>

## UDistributionFloatConstantCurve::UDistributionFloatConstantCurve

Source/Runtime/Engine/Private/Distributions.cpp, строка 1842 · function

```
UDistributionFloatConstantCurve::UDistributionFloatConstantCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1842–1845

```
1843 Инициализирует — : Super(ObjectInitializer)
1844 Пустое тело функции.
```

<a id="sym-1325618"></a>

## UDistributionFloatConstantCurve::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 1847 · function

```
float UDistributionFloatConstantCurve::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

Возвращает результат ConstantCurve.Eval с аргументами F, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1847–1850

```
1849 Возвращает ConstantCurve.Eval(F, 0.f)
```

<a id="sym-1325619"></a>

## UDistributionFloatConstantCurve::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 1853 · function

```
int32 UDistributionFloatConstantCurve::GetNumKeys() const
```

Возвращает результат ConstantCurve.Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1853–1856

```
1855 Возвращает ConstantCurve.Points.Num()
```

<a id="sym-1325620"></a>

## UDistributionFloatConstantCurve::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 1858 · function

```
int32 UDistributionFloatConstantCurve::GetNumSubCurves() const
```

AST · строки 1858–1861

```
1860 Возвращает 1
```

<a id="sym-1325621"></a>

## UDistributionFloatConstantCurve::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 1863 · function

```
float UDistributionFloatConstantCurve::GetKeyIn(int32 KeyIndex)
```

AST · строки 1863–1867

```
1865 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1866 Возвращает ConstantCurve.Points[KeyIndex].InVal
```

<a id="sym-1325622"></a>

## UDistributionFloatConstantCurve::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 1869 · function

```
float UDistributionFloatConstantCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 1869–1874

```
1871 Вызывает check( SubIndex == 0 )
1872 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1873 Возвращает ConstantCurve.Points[KeyIndex].OutVal
```

<a id="sym-1325623"></a>

## UDistributionFloatConstantCurve::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 1876 · function

```
FColor UDistributionFloatConstantCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 1876–1885

```
1879 Вызывает check( SubIndex == 0 )
1881 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1884 Возвращает FColor::Red
```

<a id="sym-1325624"></a>

## UDistributionFloatConstantCurve::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1887 · function

```
void UDistributionFloatConstantCurve::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 1887–1913

```
1889 Если (ConstantCurve.Points.Num() == 0)
1891   Записывает в MinIn значение 0.f
1892   Записывает в MaxIn значение 0.f
1894 Иначе
1896   Объявляет — float Min = UE_BIG_NUMBER;
1897   Объявляет — float Max = -UE_BIG_NUMBER;
1898   Цикл — for (int32 Index = 0; Index < ConstantCurve.Points.Num(); Index++)
1900     Объявляет — float Value = ConstantCurve.Points[Index].InVal;
1901     Если (Value < Min)
1903       Записывает в Min значение Value
1905     Если (Value > Max)
1907       Записывает в Max значение Value
1910   Записывает в MinIn значение Min
1911   Записывает в MaxIn значение Max
```

<a id="sym-1325625"></a>

## UDistributionFloatConstantCurve::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 1915 · function

```
void UDistributionFloatConstantCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

Передаёт управление ConstantCurve.CalcBounds с аргументами MinOut, MaxOut, 0.f. Сам вызов записан как отдельная инструкция.

AST · строки 1915–1918

```
1917 Вызывает ConstantCurve.CalcBounds(MinOut, MaxOut, 0.f)
```

<a id="sym-1325626"></a>

## UDistributionFloatConstantCurve::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 1920 · function

```
EInterpCurveMode UDistributionFloatConstantCurve::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 1920–1924

```
1922 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1923 Возвращает ConstantCurve.Points[KeyIndex].InterpMode
```

<a id="sym-1325627"></a>

## UDistributionFloatConstantCurve::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 1926 · function

```
void UDistributionFloatConstantCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 1926–1932

```
1928 Вызывает check( SubIndex == 0 )
1929 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1930 Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent
1931 Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent
```

<a id="sym-1325628"></a>

## UDistributionFloatConstantCurve::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 1934 · function

```
float UDistributionFloatConstantCurve::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 1934–1938

```
1936 Вызывает check(SubIndex == 0)
1937 Возвращает ConstantCurve.Eval(InVal, 0.f)
```

<a id="sym-1325629"></a>

## UDistributionFloatConstantCurve::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 1940 · function

```
int32 UDistributionFloatConstantCurve::CreateNewKey(float KeyIn)
```

AST · строки 1940–1949

```
1942 Объявляет — float NewKeyOut = ConstantCurve.Eval(KeyIn, 0.f);
1943 Объявляет — int32 NewPointIndex = ConstantCurve.AddPoint(KeyIn, NewKeyOut);
1944 Вызывает ConstantCurve.AutoSetTangents(0.f)
1946 Записывает в bIsDirty значение true
1948 Возвращает NewPointIndex
```

<a id="sym-1325630"></a>

## UDistributionFloatConstantCurve::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 1951 · function

```
void UDistributionFloatConstantCurve::DeleteKey(int32 KeyIndex)
```

AST · строки 1951–1958

```
1953 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1954 Вызывает ConstantCurve.Points.RemoveAt(KeyIndex)
1955 Вызывает ConstantCurve.AutoSetTangents(0.f)
1957 Записывает в bIsDirty значение true
```

<a id="sym-1325631"></a>

## UDistributionFloatConstantCurve::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 1960 · function

```
int32 UDistributionFloatConstantCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 1960–1969

```
1962 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1963 Объявляет — int32 NewPointIndex = ConstantCurve.MovePoint(KeyIndex, NewInVal);
1964 Вызывает ConstantCurve.AutoSetTangents(0.f)
1966 Записывает в bIsDirty значение true
1968 Возвращает NewPointIndex
```

<a id="sym-1325632"></a>

## UDistributionFloatConstantCurve::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 1971 · function

```
void UDistributionFloatConstantCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 1971–1979

```
1973 Вызывает check( SubIndex == 0 )
1974 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1975 Записывает в ConstantCurve.Points[KeyIndex].OutVal значение NewOutVal
1976 Вызывает ConstantCurve.AutoSetTangents(0.f)
1978 Записывает в bIsDirty значение true
```

<a id="sym-1325633"></a>

## UDistributionFloatConstantCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 1981 · function

```
void UDistributionFloatConstantCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

AST · строки 1981–1988

```
1983 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1984 Записывает в ConstantCurve.Points[KeyIndex].InterpMode значение NewMode
1985 Вызывает ConstantCurve.AutoSetTangents(0.f)
1987 Записывает в bIsDirty значение true
```

<a id="sym-1325634"></a>

## UDistributionFloatConstantCurve::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 1990 · function

```
void UDistributionFloatConstantCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 1990–1998

```
1992 Вызывает check( SubIndex == 0 )
1993 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
1994 Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent значение ArriveTangent
1995 Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent значение LeaveTangent
1997 Записывает в bIsDirty значение true
```

<a id="sym-1325635"></a>

## UDistributionFloatUniform::UDistributionFloatUniform

Source/Runtime/Engine/Private/Distributions.cpp, строка 2001 · function

```
UDistributionFloatUniform::UDistributionFloatUniform(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2001–2004

```
2002 Инициализирует — : Super(ObjectInitializer)
2003 Пустое тело функции.
```

<a id="sym-1325636"></a>

## UDistributionFloatUniform::PostInitProperties

Source/Runtime/Engine/Private/Distributions.cpp, строка 2006 · function

```
void UDistributionFloatUniform::PostInitProperties()
```

AST · строки 2006–2016

```
2008 Вызывает Super::PostInitProperties()
2009 Если (HasAnyFlags(RF_NeedLoad) && (GetOuter()->IsA(UParticleModule::StaticClass()) || GetOuter()->IsA(USoundNode::StaticClass())))
2013   Записывает в Min значение UDistribution::DefaultValue
2014   Записывает в Max значение UDistribution::DefaultValue
```

<a id="sym-1325637"></a>

## UDistributionFloatUniform::PostLoad

Source/Runtime/Engine/Private/Distributions.cpp, строка 2018 · function

```
void UDistributionFloatUniform::PostLoad()
```

AST · строки 2018–2030

```
2020 Вызывает Super::PostLoad()
2022 Если (Min == UDistribution::DefaultValue)
2024   Записывает в Min значение 0.0f
2026 Если (Max == UDistribution::DefaultValue)
2028   Записывает в Max значение 0.0f
```

<a id="sym-1325638"></a>

## UDistributionFloatUniform::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 2032 · function

```
float UDistributionFloatUniform::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

AST · строки 2032–2035

```
2034 Возвращает Max + (Min - Max) * DIST_GET_RANDOM_VALUE(InRandomStream)
```

<a id="sym-1325639"></a>

## UDistributionFloatUniform::GetOperation

Source/Runtime/Engine/Private/Distributions.cpp, строка 2038 · function

```
ERawDistributionOperation UDistributionFloatUniform::GetOperation() const
```

AST · строки 2038–2046

```
2040 Если (Min == Max)
2043   Возвращает RDO_None
2045 Возвращает RDO_Random
```

<a id="sym-1325640"></a>

## UDistributionFloatUniform::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 2048 · function

```
uint32 UDistributionFloatUniform::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 2048–2053

```
2050 Записывает в Values[0] значение Min
2051 Записывает в Values[1] значение Max
2052 Возвращает 2
```

<a id="sym-1325641"></a>

## UDistributionFloatUniform::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 2055 · function

```
int32 UDistributionFloatUniform::GetNumKeys() const
```

AST · строки 2055–2058

```
2057 Возвращает 1
```

<a id="sym-1325642"></a>

## UDistributionFloatUniform::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 2060 · function

```
int32 UDistributionFloatUniform::GetNumSubCurves() const
```

AST · строки 2060–2063

```
2062 Возвращает 2
```

<a id="sym-1325643"></a>

## UDistributionFloatUniform::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2065 · function

```
FColor UDistributionFloatUniform::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 2065–2090

```
2068 Вызывает check(SubCurveIndex >= 0)
2069 Вызывает check(SubCurveIndex < GetNumSubCurves())
2071 Объявляет — FColor ButtonColor;
2073 Выбор ветви — switch(SubCurveIndex)
2075   Ветка 0
2077     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
2078     Выходит из ближайшего цикла или switch — break;
2079   Ветка 1
2081     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
2082     Выходит из ближайшего цикла или switch — break;
2083   Ветка default
2085     Вызывает check(false)
2086     Выходит из ближайшего цикла или switch — break;
2089 Возвращает ButtonColor
```

<a id="sym-1325644"></a>

## UDistributionFloatUniform::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2092 · function

```
float UDistributionFloatUniform::GetKeyIn(int32 KeyIndex)
```

AST · строки 2092–2096

```
2094 Вызывает check( KeyIndex == 0 )
2095 Возвращает 0.f
```

<a id="sym-1325645"></a>

## UDistributionFloatUniform::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2098 · function

```
float UDistributionFloatUniform::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 2098–2103

```
2100 Вызывает check( SubIndex == 0 || SubIndex == 1)
2101 Вызывает check( KeyIndex == 0 )
2102 Возвращает (SubIndex == 0) ? Min : Max
```

<a id="sym-1325646"></a>

## UDistributionFloatUniform::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2105 · function

```
FColor UDistributionFloatUniform::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 2105–2124

```
2108 Вызывает check( SubIndex == 0 || SubIndex == 1)
2110 Вызывает check( KeyIndex == 0 )
2112 Объявляет — FColor KeyColor;
2114 Если ( 0 == SubIndex )
2116   Записывает в KeyColor значение FColor::Red
2118 Иначе
2120   Записывает в KeyColor значение FColor::Green
2123 Возвращает KeyColor
```

<a id="sym-1325647"></a>

## UDistributionFloatUniform::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2126 · function

```
void UDistributionFloatUniform::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 2126–2130

```
2128 Записывает в MinIn значение 0.f
2129 Записывает в MaxIn значение 0.f
```

<a id="sym-1325648"></a>

## UDistributionFloatUniform::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2132 · function

```
void UDistributionFloatUniform::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 2132–2136

```
2134 Записывает в MinOut значение Min
2135 Записывает в MaxOut значение Max
```

<a id="sym-1325649"></a>

## UDistributionFloatUniform::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2138 · function

```
EInterpCurveMode UDistributionFloatUniform::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 2138–2142

```
2140 Вызывает check( KeyIndex == 0 )
2141 Возвращает CIM_Constant
```

<a id="sym-1325650"></a>

## UDistributionFloatUniform::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2144 · function

```
void UDistributionFloatUniform::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 2144–2150

```
2146 Вызывает check( SubIndex == 0 || SubIndex == 1)
2147 Вызывает check( KeyIndex == 0 )
2148 Записывает в ArriveTangent значение 0.f
2149 Записывает в LeaveTangent значение 0.f
```

<a id="sym-1325651"></a>

## UDistributionFloatUniform::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 2152 · function

```
float UDistributionFloatUniform::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 2152–2156

```
2154 Вызывает check( SubIndex == 0 || SubIndex == 1)
2155 Возвращает (SubIndex == 0) ? Min : Max
```

<a id="sym-1325652"></a>

## UDistributionFloatUniform::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2158 · function

```
int32 UDistributionFloatUniform::CreateNewKey(float KeyIn)
```

AST · строки 2158–2161

```
2160 Возвращает 0
```

<a id="sym-1325653"></a>

## UDistributionFloatUniform::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2163 · function

```
void UDistributionFloatUniform::DeleteKey(int32 KeyIndex)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 2163–2166

```
2165 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325654"></a>

## UDistributionFloatUniform::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2168 · function

```
int32 UDistributionFloatUniform::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 2168–2172

```
2170 Вызывает check( KeyIndex == 0 )
2171 Возвращает 0
```

<a id="sym-1325655"></a>

## UDistributionFloatUniform::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2174 · function

```
void UDistributionFloatUniform::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 2174–2190

```
2176 Вызывает check( SubIndex == 0 || SubIndex == 1)
2177 Вызывает check( KeyIndex == 0 )
2180 Если (SubIndex == 0)
2182   Записывает в Min значение FMath::Min<float>(NewOutVal, Max)
2184 Иначе
2186   Записывает в Max значение FMath::Max<float>(NewOutVal, Min)
2189 Записывает в bIsDirty значение true
```

<a id="sym-1325656"></a>

## UDistributionFloatUniform::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2192 · function

```
void UDistributionFloatUniform::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 2192–2195

```
2194 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325657"></a>

## UDistributionFloatUniform::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2197 · function

```
void UDistributionFloatUniform::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 2197–2201

```
2199 Вызывает check( SubIndex == 0 || SubIndex == 1)
2200 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325658"></a>

## UDistributionFloatUniformCurve::UDistributionFloatUniformCurve

Source/Runtime/Engine/Private/Distributions.cpp, строка 2203 · function

```
UDistributionFloatUniformCurve::UDistributionFloatUniformCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2203–2206

```
2204 Инициализирует — : Super(ObjectInitializer)
2205 Пустое тело функции.
```

<a id="sym-1325659"></a>

## UDistributionFloatUniformCurve::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 2208 · function

```
float UDistributionFloatUniformCurve::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

AST · строки 2208–2212

```
2210 Объявляет — FVector2D Val = ConstantCurve.Eval(F, FVector2D(0.f, 0.f));
2211 Возвращает Val.X + (Val.Y - Val.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
```

<a id="sym-1325660"></a>

## UDistributionFloatUniformCurve::GetOperation

Source/Runtime/Engine/Private/Distributions.cpp, строка 2215 · function

```
ERawDistributionOperation UDistributionFloatUniformCurve::GetOperation() const
```

AST · строки 2215–2228

```
2217 Если (ConstantCurve.Points.Num() == 1)
2220   Объявляет — const FInterpCurvePoint<FVector2D>& Value = ConstantCurve.Points[0];
2221   Если (Value.OutVal.X == Value.OutVal.Y)
2224     Возвращает RDO_None
2227 Возвращает RDO_Random
```

<a id="sym-1325661"></a>

## UDistributionFloatUniformCurve::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 2230 · function

```
uint32 UDistributionFloatUniformCurve::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 2230–2236

```
2232 Объявляет — FVector2D MinMax = GetMinMaxValue(Time, NULL);
2233 Записывает в Values[0] значение MinMax.X
2234 Записывает в Values[1] значение MinMax.Y
2235 Возвращает 2
```

<a id="sym-1325662"></a>

## UDistributionFloatUniformCurve::GetMinMaxValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 2239 · function

```
FVector2D UDistributionFloatUniformCurve::GetMinMaxValue(float F,UObject * Data) const
```

AST · строки 2239–2242

```
2241 Возвращает ConstantCurve.Eval(F, FVector2D(0.f, 0.f))
```

<a id="sym-1325663"></a>

## UDistributionFloatUniformCurve::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 2244 · function

```
int32 UDistributionFloatUniformCurve::GetNumKeys() const
```

Возвращает результат ConstantCurve.Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2244–2247

```
2246 Возвращает ConstantCurve.Points.Num()
```

<a id="sym-1325664"></a>

## UDistributionFloatUniformCurve::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 2249 · function

```
int32 UDistributionFloatUniformCurve::GetNumSubCurves() const
```

AST · строки 2249–2252

```
2251 Возвращает 2
```

<a id="sym-1325665"></a>

## UDistributionFloatUniformCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2254 · function

```
FColor UDistributionFloatUniformCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 2254–2279

```
2257 Вызывает check(SubCurveIndex >= 0)
2258 Вызывает check(SubCurveIndex < GetNumSubCurves())
2260 Объявляет — FColor ButtonColor;
2262 Выбор ветви — switch(SubCurveIndex)
2264   Ветка 0
2266     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
2267     Выходит из ближайшего цикла или switch — break;
2268   Ветка 1
2270     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
2271     Выходит из ближайшего цикла или switch — break;
2272   Ветка default
2274     Вызывает check(false)
2275     Выходит из ближайшего цикла или switch — break;
2278 Возвращает ButtonColor
```

<a id="sym-1325666"></a>

## UDistributionFloatUniformCurve::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2281 · function

```
float UDistributionFloatUniformCurve::GetKeyIn(int32 KeyIndex)
```

AST · строки 2281–2285

```
2283 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2284 Возвращает ConstantCurve.Points[KeyIndex].InVal
```

<a id="sym-1325667"></a>

## UDistributionFloatUniformCurve::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2287 · function

```
float UDistributionFloatUniformCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 2287–2300

```
2289 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2290 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2292 Если (SubIndex == 0)
2294   Возвращает ConstantCurve.Points[KeyIndex].OutVal.X
2296 Иначе
2298   Возвращает ConstantCurve.Points[KeyIndex].OutVal.Y
```

<a id="sym-1325668"></a>

## UDistributionFloatUniformCurve::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2302 · function

```
FColor UDistributionFloatUniformCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 2302–2315

```
2304 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2305 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2307 Если (SubIndex == 0)
2309   Возвращает FColor::Red
2311 Иначе
2313   Возвращает FColor::Green
```

<a id="sym-1325669"></a>

## UDistributionFloatUniformCurve::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2317 · function

```
void UDistributionFloatUniformCurve::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 2317–2343

```
2319 Если (ConstantCurve.Points.Num() == 0)
2321   Записывает в MinIn значение 0.f
2322   Записывает в MaxIn значение 0.f
2324 Иначе
2326   Объявляет — float Min = UE_BIG_NUMBER;
2327   Объявляет — float Max = -UE_BIG_NUMBER;
2328   Цикл — for (int32 Index = 0; Index < ConstantCurve.Points.Num(); Index++)
2330     Объявляет — float Value = ConstantCurve.Points[Index].InVal;
2331     Если (Value < Min)
2333       Записывает в Min значение Value
2335     Если (Value > Max)
2337       Записывает в Max значение Value
2340   Записывает в MinIn значение Min
2341   Записывает в MaxIn значение Max
```

<a id="sym-1325670"></a>

## UDistributionFloatUniformCurve::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2345 · function

```
void UDistributionFloatUniformCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 2345–2351

```
2347 Объявляет — FVector2D MinVec, MaxVec;
2348 Вызывает ConstantCurve.CalcBounds(MinVec, MaxVec, FVector2D::ZeroVector)
2349 Записывает в MinOut значение MinVec.GetMin()
2350 Записывает в MaxOut значение MaxVec.GetMax()
```

<a id="sym-1325671"></a>

## UDistributionFloatUniformCurve::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2353 · function

```
EInterpCurveMode UDistributionFloatUniformCurve::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 2353–2357

```
2355 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2356 Возвращает ConstantCurve.Points[KeyIndex].InterpMode
```

<a id="sym-1325672"></a>

## UDistributionFloatUniformCurve::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2359 · function

```
void UDistributionFloatUniformCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 2359–2374

```
2361 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2362 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2364 Если (SubIndex == 0)
2366   Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.X
2367   Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.X
2369 Иначе
2371   Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.Y
2372   Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.Y
```

<a id="sym-1325673"></a>

## UDistributionFloatUniformCurve::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 2376 · function

```
float UDistributionFloatUniformCurve::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 2376–2390

```
2378 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2380 Объявляет — FVector2D OutVal = ConstantCurve.Eval(InVal, FVector2D::ZeroVector);
2382 Если (SubIndex == 0)
2384   Возвращает OutVal.X
2386 Иначе
2388   Возвращает OutVal.Y
```

<a id="sym-1325674"></a>

## UDistributionFloatUniformCurve::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2392 · function

```
int32 UDistributionFloatUniformCurve::CreateNewKey(float KeyIn)
```

AST · строки 2392–2401

```
2394 Объявляет — FVector2D NewKeyVal = ConstantCurve.Eval(KeyIn, FVector2D::ZeroVector);
2395 Объявляет — int32 NewPointIndex = ConstantCurve.AddPoint(KeyIn, NewKeyVal);
2396 Вызывает ConstantCurve.AutoSetTangents(0.f)
2398 Записывает в bIsDirty значение true
2400 Возвращает NewPointIndex
```

<a id="sym-1325675"></a>

## UDistributionFloatUniformCurve::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2403 · function

```
void UDistributionFloatUniformCurve::DeleteKey(int32 KeyIndex)
```

AST · строки 2403–2410

```
2405 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2406 Вызывает ConstantCurve.Points.RemoveAt(KeyIndex)
2407 Вызывает ConstantCurve.AutoSetTangents(0.f)
2409 Записывает в bIsDirty значение true
```

<a id="sym-1325676"></a>

## UDistributionFloatUniformCurve::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2412 · function

```
int32 UDistributionFloatUniformCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 2412–2421

```
2414 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2415 Объявляет — int32 NewPointIndex = ConstantCurve.MovePoint(KeyIndex, NewInVal);
2416 Вызывает ConstantCurve.AutoSetTangents(0.f)
2418 Записывает в bIsDirty значение true
2420 Возвращает NewPointIndex
```

<a id="sym-1325677"></a>

## UDistributionFloatUniformCurve::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2423 · function

```
void UDistributionFloatUniformCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 2423–2440

```
2425 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2426 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2428 Если (SubIndex == 0)
2430   Записывает в ConstantCurve.Points[KeyIndex].OutVal.X значение NewOutVal
2432 Иначе
2434   Записывает в ConstantCurve.Points[KeyIndex].OutVal.Y значение NewOutVal
2437 Вызывает ConstantCurve.AutoSetTangents(0.f)
2439 Записывает в bIsDirty значение true
```

<a id="sym-1325678"></a>

## UDistributionFloatUniformCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2442 · function

```
void UDistributionFloatUniformCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

AST · строки 2442–2449

```
2444 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2445 Записывает в ConstantCurve.Points[KeyIndex].InterpMode значение NewMode
2446 Вызывает ConstantCurve.AutoSetTangents(0.f)
2448 Записывает в bIsDirty значение true
```

<a id="sym-1325679"></a>

## UDistributionFloatUniformCurve::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2451 · function

```
void UDistributionFloatUniformCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 2451–2468

```
2453 Вызывает check((SubIndex >= 0) && (SubIndex < 2))
2454 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
2456 Если (SubIndex == 0)
2458   Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.X значение ArriveTangent
2459   Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.X значение LeaveTangent
2461 Иначе
2463   Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.Y значение ArriveTangent
2464   Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.Y значение LeaveTangent
2467 Записывает в bIsDirty значение true
```

<a id="sym-1325680"></a>

## UDistributionVectorConstant::UDistributionVectorConstant

Source/Runtime/Engine/Private/Distributions.cpp, строка 2470 · function

```
UDistributionVectorConstant::UDistributionVectorConstant(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2470–2473

```
2471 Инициализирует — : Super(ObjectInitializer)
2472 Пустое тело функции.
```

<a id="sym-1325681"></a>

## UDistributionVectorConstant::PostInitProperties

Source/Runtime/Engine/Private/Distributions.cpp, строка 2475 · function

```
void UDistributionVectorConstant::PostInitProperties()
```

AST · строки 2475–2484

```
2477 Вызывает Super::PostInitProperties()
2478 Если (HasAnyFlags(RF_NeedLoad) && (GetOuter()->IsA(UParticleModule::StaticClass()) || GetOuter()->IsA(USoundNode::StaticClass())))
2482   Записывает в Constant значение FVector(UDistribution::DefaultValue)
```

<a id="sym-1325682"></a>

## UDistributionVectorConstant::PostLoad

Source/Runtime/Engine/Private/Distributions.cpp, строка 2486 · function

```
void UDistributionVectorConstant::PostLoad()
```

AST · строки 2486–2494

```
2488 Вызывает Super::PostLoad()
2490 Если (Constant == FVector(UDistribution::DefaultValue))
2492   Записывает в Constant значение FVector::ZeroVector
```

<a id="sym-1325683"></a>

## UDistributionVectorConstant::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 2496 · function

```
FVector UDistributionVectorConstant::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 2496–2512

```
2498 Выбор ветви — switch (LockedAxes)
2500   Ветка EDVLF_XY
2501     Возвращает FVector(Constant.X, Constant.X, Constant.Z)
2502   Ветка EDVLF_XZ
2503     Возвращает FVector(Constant.X, Constant.Y, Constant.X)
2504   Ветка EDVLF_YZ
2505     Возвращает FVector(Constant.X, Constant.Y, Constant.Y)
2506   Ветка EDVLF_XYZ
2507     Возвращает FVector(Constant.X)
2508   Ветка EDVLF_None
2509   Ветка default
2510     Возвращает Constant
```

<a id="sym-1325684"></a>

## UDistributionVectorConstant::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 2514 · function

```
int32 UDistributionVectorConstant::GetNumKeys() const
```

AST · строки 2514–2517

```
2516 Возвращает 1
```

<a id="sym-1325685"></a>

## UDistributionVectorConstant::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 2519 · function

```
int32 UDistributionVectorConstant::GetNumSubCurves() const
```

AST · строки 2519–2531

```
2521 Выбор ветви — switch (LockedAxes)
2523   Ветка EDVLF_XY
2524   Ветка EDVLF_XZ
2525   Ветка EDVLF_YZ
2526     Возвращает 2
2527   Ветка EDVLF_XYZ
2528     Возвращает 1
2530 Возвращает 3
```

<a id="sym-1325686"></a>

## UDistributionVectorConstant::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2533 · function

```
FColor UDistributionVectorConstant::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 2533–2562

```
2536 Вызывает check(SubCurveIndex >= 0)
2537 Вызывает check(SubCurveIndex < GetNumSubCurves())
2539 Объявляет — FColor ButtonColor;
2541 Выбор ветви — switch(SubCurveIndex)
2543   Ветка 0
2545     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
2546     Выходит из ближайшего цикла или switch — break;
2547   Ветка 1
2549     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
2550     Выходит из ближайшего цикла или switch — break;
2551   Ветка 2
2553     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
2554     Выходит из ближайшего цикла или switch — break;
2555   Ветка default
2557     Вызывает check(false)
2558     Выходит из ближайшего цикла или switch — break;
2561 Возвращает ButtonColor
```

<a id="sym-1325687"></a>

## UDistributionVectorConstant::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2564 · function

```
float UDistributionVectorConstant::GetKeyIn(int32 KeyIndex)
```

AST · строки 2564–2568

```
2566 Вызывает check( KeyIndex == 0 )
2567 Возвращает 0.f
```

<a id="sym-1325688"></a>

## UDistributionVectorConstant::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2570 · function

```
float UDistributionVectorConstant::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 2570–2607

```
2572 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2573 Вызывает check( KeyIndex == 0 )
2575 Если (SubIndex == 0)
2577   Возвращает Constant.X
2579 Иначе
2580   Если (SubIndex == 1)
2582     Если ((LockedAxes == EDVLF_XY) || (LockedAxes == EDVLF_XYZ))
2584       Возвращает Constant.X
2586     Иначе
2588       Возвращает Constant.Y
2591   Иначе
2593     Если ((LockedAxes == EDVLF_XZ) || (LockedAxes == EDVLF_XYZ))
2595       Возвращает Constant.X
2597     Иначе
2598       Если (LockedAxes == EDVLF_YZ)
2600         Возвращает Constant.Y
2602       Иначе
2604         Возвращает Constant.Z
```

<a id="sym-1325689"></a>

## UDistributionVectorConstant::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2609 · function

```
FColor UDistributionVectorConstant::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 2609–2626

```
2611 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2612 Вызывает check( KeyIndex == 0 )
2614 Если (SubIndex == 0)
2616   Возвращает FColor::Red
2618 Иначе
2618   Если (SubIndex == 1)
2620     Возвращает FColor::Green
2622   Иначе
2624     Возвращает FColor::Blue
```

<a id="sym-1325690"></a>

## UDistributionVectorConstant::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2628 · function

```
void UDistributionVectorConstant::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 2628–2632

```
2630 Записывает в MinIn значение 0.f
2631 Записывает в MaxIn значение 0.f
```

<a id="sym-1325691"></a>

## UDistributionVectorConstant::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2634 · function

```
void UDistributionVectorConstant::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 2634–2660

```
2636 Объявляет — FVector Local;
2638 Выбор ветви — switch (LockedAxes)
2640   Ветка EDVLF_XY
2641     Записывает в Local значение FVector(Constant.X, Constant.X, Constant.Z)
2642     Выходит из ближайшего цикла или switch — break;
2643   Ветка EDVLF_XZ
2644     Записывает в Local значение FVector(Constant.X, Constant.Y, Constant.X)
2645     Выходит из ближайшего цикла или switch — break;
2646   Ветка EDVLF_YZ
2647     Записывает в Local значение FVector(Constant.X, Constant.Y, Constant.Y)
2648     Выходит из ближайшего цикла или switch — break;
2649   Ветка EDVLF_XYZ
2650     Записывает в Local значение FVector(Constant.X)
2651     Выходит из ближайшего цикла или switch — break;
2652   Ветка EDVLF_None
2653   Ветка default
2654     Записывает в Local значение FVector(Constant)
2655     Выходит из ближайшего цикла или switch — break;
2658 Записывает в MinOut значение Local.GetMin()
2659 Записывает в MaxOut значение Local.GetMax()
```

<a id="sym-1325692"></a>

## UDistributionVectorConstant::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2662 · function

```
EInterpCurveMode UDistributionVectorConstant::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 2662–2666

```
2664 Вызывает check( KeyIndex == 0 )
2665 Возвращает CIM_Constant
```

<a id="sym-1325693"></a>

## UDistributionVectorConstant::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2668 · function

```
void UDistributionVectorConstant::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 2668–2674

```
2670 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2671 Вызывает check( KeyIndex == 0 )
2672 Записывает в ArriveTangent значение 0.f
2673 Записывает в LeaveTangent значение 0.f
```

<a id="sym-1325694"></a>

## UDistributionVectorConstant::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 2676 · function

```
float UDistributionVectorConstant::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 2676–2680

```
2678 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2679 Возвращает GetKeyOut(SubIndex, 0)
```

<a id="sym-1325695"></a>

## UDistributionVectorConstant::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2682 · function

```
int32 UDistributionVectorConstant::CreateNewKey(float KeyIn)
```

AST · строки 2682–2685

```
2684 Возвращает 0
```

<a id="sym-1325696"></a>

## UDistributionVectorConstant::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2687 · function

```
void UDistributionVectorConstant::DeleteKey(int32 KeyIndex)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 2687–2690

```
2689 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325697"></a>

## UDistributionVectorConstant::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2692 · function

```
int32 UDistributionVectorConstant::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 2692–2696

```
2694 Вызывает check( KeyIndex == 0 )
2695 Возвращает 0
```

<a id="sym-1325698"></a>

## UDistributionVectorConstant::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2698 · function

```
void UDistributionVectorConstant::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 2698–2711

```
2700 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2701 Вызывает check( KeyIndex == 0 )
2703 Если (SubIndex == 0)
2704   Записывает в Constant.X значение NewOutVal
2705 Иначе
2705   Если (SubIndex == 1)
2706     Записывает в Constant.Y значение NewOutVal
2707   Иначе
2707     Если (SubIndex == 2)
2708       Записывает в Constant.Z значение NewOutVal
2710 Записывает в bIsDirty значение true
```

<a id="sym-1325699"></a>

## UDistributionVectorConstant::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2713 · function

```
void UDistributionVectorConstant::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 2713–2716

```
2715 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325700"></a>

## UDistributionVectorConstant::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2718 · function

```
void UDistributionVectorConstant::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 2718–2722

```
2720 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2721 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325701"></a>

## UDistributionVectorConstant::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2724 · function

```
void UDistributionVectorConstant::GetRange(FVector & OutMin,FVector & OutMax) const
```

AST · строки 2724–2728

```
2726 Записывает в OutMin значение Constant
2727 Записывает в OutMax значение Constant
```

<a id="sym-1325702"></a>

## UDistributionVectorConstantCurve::UDistributionVectorConstantCurve

Source/Runtime/Engine/Private/Distributions.cpp, строка 2730 · function

```
UDistributionVectorConstantCurve::UDistributionVectorConstantCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2730–2733

```
2731 Инициализирует — : Super(ObjectInitializer)
2732 Пустое тело функции.
```

<a id="sym-1325703"></a>

## UDistributionVectorConstantCurve::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 2735 · function

```
FVector UDistributionVectorConstantCurve::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 2735–2752

```
2737 Объявляет — FVector Val = ConstantCurve.Eval(F, FVector::ZeroVector);
2738 Выбор ветви — switch (LockedAxes)
2740   Ветка EDVLF_XY
2741     Возвращает FVector(Val.X, Val.X, Val.Z)
2742   Ветка EDVLF_XZ
2743     Возвращает FVector(Val.X, Val.Y, Val.X)
2744   Ветка EDVLF_YZ
2745     Возвращает FVector(Val.X, Val.Y, Val.Y)
2746   Ветка EDVLF_XYZ
2747     Возвращает FVector(Val.X)
2748   Ветка EDVLF_None
2749   Ветка default
2750     Возвращает Val
```

<a id="sym-1325704"></a>

## UDistributionVectorConstantCurve::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 2754 · function

```
int32 UDistributionVectorConstantCurve::GetNumKeys() const
```

Возвращает результат ConstantCurve.Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2754–2757

```
2756 Возвращает ConstantCurve.Points.Num()
```

<a id="sym-1325705"></a>

## UDistributionVectorConstantCurve::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 2759 · function

```
int32 UDistributionVectorConstantCurve::GetNumSubCurves() const
```

AST · строки 2759–2771

```
2761 Выбор ветви — switch (LockedAxes)
2763   Ветка EDVLF_XY
2764   Ветка EDVLF_XZ
2765   Ветка EDVLF_YZ
2766     Возвращает 2
2767   Ветка EDVLF_XYZ
2768     Возвращает 1
2770 Возвращает 3
```

<a id="sym-1325706"></a>

## UDistributionVectorConstantCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2773 · function

```
FColor UDistributionVectorConstantCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 2773–2802

```
2776 Вызывает check(SubCurveIndex >= 0)
2777 Вызывает check(SubCurveIndex < GetNumSubCurves())
2779 Объявляет — FColor ButtonColor;
2781 Выбор ветви — switch(SubCurveIndex)
2783   Ветка 0
2785     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
2786     Выходит из ближайшего цикла или switch — break;
2787   Ветка 1
2789     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
2790     Выходит из ближайшего цикла или switch — break;
2791   Ветка 2
2793     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
2794     Выходит из ближайшего цикла или switch — break;
2795   Ветка default
2797     Вызывает check(false)
2798     Выходит из ближайшего цикла или switch — break;
2801 Возвращает ButtonColor
```

<a id="sym-1325707"></a>

## UDistributionVectorConstantCurve::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2804 · function

```
float UDistributionVectorConstantCurve::GetKeyIn(int32 KeyIndex)
```

AST · строки 2804–2808

```
2806 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2807 Возвращает ConstantCurve.Points[KeyIndex].InVal
```

<a id="sym-1325708"></a>

## UDistributionVectorConstantCurve::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2810 · function

```
float UDistributionVectorConstantCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 2810–2843

```
2812 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2813 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2815 Если (SubIndex == 0)
2817   Возвращает ConstantCurve.Points[KeyIndex].OutVal.X
2819 Иначе
2820   Если (SubIndex == 1)
2822     Если ((LockedAxes == EDVLF_XY) || (LockedAxes == EDVLF_XYZ))
2824       Возвращает ConstantCurve.Points[KeyIndex].OutVal.X
2827     Возвращает ConstantCurve.Points[KeyIndex].OutVal.Y
2829   Иначе
2831     Если ((LockedAxes == EDVLF_XZ) || (LockedAxes == EDVLF_XYZ))
2833       Возвращает ConstantCurve.Points[KeyIndex].OutVal.X
2835     Иначе
2836       Если (LockedAxes == EDVLF_YZ)
2838         Возвращает ConstantCurve.Points[KeyIndex].OutVal.Y
2841     Возвращает ConstantCurve.Points[KeyIndex].OutVal.Z
```

<a id="sym-1325709"></a>

## UDistributionVectorConstantCurve::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 2845 · function

```
FColor UDistributionVectorConstantCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 2845–2862

```
2847 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2848 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2850 Если (SubIndex == 0)
2852   Возвращает FColor::Red
2854 Иначе
2854   Если (SubIndex == 1)
2856     Возвращает FColor::Green
2858   Иначе
2860     Возвращает FColor::Blue
```

<a id="sym-1325710"></a>

## UDistributionVectorConstantCurve::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2864 · function

```
void UDistributionVectorConstantCurve::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 2864–2890

```
2866 Если ( ConstantCurve.Points.Num() == 0 )
2868   Записывает в MinIn значение 0.f
2869   Записывает в MaxIn значение 0.f
2871 Иначе
2873   Объявляет — float Min = UE_BIG_NUMBER;
2874   Объявляет — float Max = -UE_BIG_NUMBER;
2875   Цикл — for (int32 Index = 0; Index < ConstantCurve.Points.Num(); Index++)
2877     Объявляет — float Value = ConstantCurve.Points[Index].InVal;
2878     Если (Value < Min)
2880       Записывает в Min значение Value
2882     Если (Value > Max)
2884       Записывает в Max значение Value
2887   Записывает в MinIn значение Min
2888   Записывает в MaxIn значение Max
```

<a id="sym-1325711"></a>

## UDistributionVectorConstantCurve::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 2892 · function

```
void UDistributionVectorConstantCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 2892–2924

```
2894 Объявляет — FVector MinVec, MaxVec;
2895 Вызывает ConstantCurve.CalcBounds(MinVec, MaxVec, FVector::ZeroVector)
2897 Выбор ветви — switch (LockedAxes)
2899   Ветка EDVLF_XY
2900     Записывает в MinVec.Y значение MinVec.X
2901     Записывает в MaxVec.Y значение MaxVec.X
2902     Выходит из ближайшего цикла или switch — break;
2903   Ветка EDVLF_XZ
2904     Записывает в MinVec.Z значение MinVec.X
2905     Записывает в MaxVec.Z значение MaxVec.X
2906     Выходит из ближайшего цикла или switch — break;
2907   Ветка EDVLF_YZ
2908     Записывает в MinVec.Z значение MinVec.Y
2909     Записывает в MaxVec.Z значение MaxVec.Y
2910     Выходит из ближайшего цикла или switch — break;
2911   Ветка EDVLF_XYZ
2912     Записывает в MinVec.Y значение MinVec.X
2913     Записывает в MinVec.Z значение MinVec.X
2914     Записывает в MaxVec.Y значение MaxVec.X
2915     Записывает в MaxVec.Z значение MaxVec.X
2916     Выходит из ближайшего цикла или switch — break;
2917   Ветка EDVLF_None
2918   Ветка default
2919     Выходит из ближайшего цикла или switch — break;
2922 Записывает в MinOut значение MinVec.GetMin()
2923 Записывает в MaxOut значение MaxVec.GetMax()
```

<a id="sym-1325712"></a>

## UDistributionVectorConstantCurve::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 2926 · function

```
EInterpCurveMode UDistributionVectorConstantCurve::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 2926–2930

```
2928 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2929 Возвращает ConstantCurve.Points[KeyIndex].InterpMode
```

<a id="sym-1325713"></a>

## UDistributionVectorConstantCurve::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 2932 · function

```
void UDistributionVectorConstantCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 2932–2952

```
2934 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2935 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2937 Если (SubIndex == 0)
2939   Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.X
2940   Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.X
2942 Иначе
2942   Если (SubIndex == 1)
2944     Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.Y
2945     Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.Y
2947   Иначе
2947     Если (SubIndex == 2)
2949       Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.Z
2950       Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.Z
```

<a id="sym-1325714"></a>

## UDistributionVectorConstantCurve::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 2954 · function

```
float UDistributionVectorConstantCurve::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 2954–2966

```
2956 Вызывает check( SubIndex >= 0 && SubIndex < 3)
2958 Объявляет — FVector OutVal = ConstantCurve.Eval(InVal, FVector::ZeroVector);
2960 Если (SubIndex == 0)
2961   Возвращает OutVal.X
2962 Иначе
2962   Если (SubIndex == 1)
2963     Возвращает OutVal.Y
2964   Иначе
2965     Возвращает OutVal.Z
```

<a id="sym-1325715"></a>

## UDistributionVectorConstantCurve::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2968 · function

```
int32 UDistributionVectorConstantCurve::CreateNewKey(float KeyIn)
```

AST · строки 2968–2977

```
2970 Объявляет — FVector NewKeyVal = ConstantCurve.Eval(KeyIn, FVector::ZeroVector);
2971 Объявляет — int32 NewPointIndex = ConstantCurve.AddPoint(KeyIn, NewKeyVal);
2972 Вызывает ConstantCurve.AutoSetTangents(0.f)
2974 Записывает в bIsDirty значение true
2976 Возвращает NewPointIndex
```

<a id="sym-1325716"></a>

## UDistributionVectorConstantCurve::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 2979 · function

```
void UDistributionVectorConstantCurve::DeleteKey(int32 KeyIndex)
```

AST · строки 2979–2986

```
2981 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2982 Вызывает ConstantCurve.Points.RemoveAt(KeyIndex)
2983 Вызывает ConstantCurve.AutoSetTangents(0.f)
2985 Записывает в bIsDirty значение true
```

<a id="sym-1325717"></a>

## UDistributionVectorConstantCurve::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 2988 · function

```
int32 UDistributionVectorConstantCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 2988–2997

```
2990 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
2991 Объявляет — int32 NewPointIndex = ConstantCurve.MovePoint(KeyIndex, NewInVal);
2992 Вызывает ConstantCurve.AutoSetTangents(0.f)
2994 Записывает в bIsDirty значение true
2996 Возвращает NewPointIndex
```

<a id="sym-1325718"></a>

## UDistributionVectorConstantCurve::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 2999 · function

```
void UDistributionVectorConstantCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 2999–3014

```
3001 Вызывает check( SubIndex >= 0 && SubIndex < 3)
3002 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
3004 Если (SubIndex == 0)
3005   Записывает в ConstantCurve.Points[KeyIndex].OutVal.X значение NewOutVal
3006 Иначе
3006   Если (SubIndex == 1)
3007     Записывает в ConstantCurve.Points[KeyIndex].OutVal.Y значение NewOutVal
3008   Иначе
3009     Записывает в ConstantCurve.Points[KeyIndex].OutVal.Z значение NewOutVal
3011 Вызывает ConstantCurve.AutoSetTangents(0.f)
3013 Записывает в bIsDirty значение true
```

<a id="sym-1325719"></a>

## UDistributionVectorConstantCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 3016 · function

```
void UDistributionVectorConstantCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

AST · строки 3016–3024

```
3018 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
3020 Записывает в ConstantCurve.Points[KeyIndex].InterpMode значение NewMode
3021 Вызывает ConstantCurve.AutoSetTangents(0.f)
3023 Записывает в bIsDirty значение true
```

<a id="sym-1325720"></a>

## UDistributionVectorConstantCurve::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 3026 · function

```
void UDistributionVectorConstantCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 3026–3048

```
3028 Вызывает check( SubIndex >= 0 && SubIndex < 3)
3029 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
3031 Если (SubIndex == 0)
3033   Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.X значение ArriveTangent
3034   Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.X значение LeaveTangent
3036 Иначе
3036   Если (SubIndex == 1)
3038     Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.Y значение ArriveTangent
3039     Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.Y значение LeaveTangent
3041   Иначе
3041     Если (SubIndex == 2)
3043       Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.Z значение ArriveTangent
3044       Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.Z значение LeaveTangent
3047 Записывает в bIsDirty значение true
```

<a id="sym-1325721"></a>

## UDistributionVectorConstantCurve::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3051 · function

```
void UDistributionVectorConstantCurve::GetRange(FVector & OutMin,FVector & OutMax) const
```

AST · строки 3051–3083

```
3053 Объявляет — FVector MinVec, MaxVec;
3054 Вызывает ConstantCurve.CalcBounds(MinVec, MaxVec, FVector::ZeroVector)
3056 Выбор ветви — switch (LockedAxes)
3058   Ветка EDVLF_XY
3059     Записывает в MinVec.Y значение MinVec.X
3060     Записывает в MaxVec.Y значение MaxVec.X
3061     Выходит из ближайшего цикла или switch — break;
3062   Ветка EDVLF_XZ
3063     Записывает в MinVec.Z значение MinVec.X
3064     Записывает в MaxVec.Z значение MaxVec.X
3065     Выходит из ближайшего цикла или switch — break;
3066   Ветка EDVLF_YZ
3067     Записывает в MinVec.Z значение MinVec.Y
3068     Записывает в MaxVec.Z значение MaxVec.Y
3069     Выходит из ближайшего цикла или switch — break;
3070   Ветка EDVLF_XYZ
3071     Записывает в MinVec.Y значение MinVec.X
3072     Записывает в MinVec.Z значение MinVec.X
3073     Записывает в MaxVec.Y значение MaxVec.X
3074     Записывает в MaxVec.Z значение MaxVec.X
3075     Выходит из ближайшего цикла или switch — break;
3076   Ветка EDVLF_None
3077   Ветка default
3078     Выходит из ближайшего цикла или switch — break;
3081 Записывает в OutMin значение MinVec
3082 Записывает в OutMax значение MaxVec
```

<a id="sym-1325722"></a>

## UDistributionVectorUniform::UDistributionVectorUniform

Source/Runtime/Engine/Private/Distributions.cpp, строка 3085 · function

```
UDistributionVectorUniform::UDistributionVectorUniform(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3085–3092

```
3086 Инициализирует — : Super(ObjectInitializer)
3088 Записывает в MirrorFlags[0] значение EDVMF_Different
3089 Записывает в MirrorFlags[1] значение EDVMF_Different
3090 Записывает в MirrorFlags[2] значение EDVMF_Different
3091 Записывает в bUseExtremes значение false
```

<a id="sym-1325723"></a>

## UDistributionVectorUniform::PostInitProperties

Source/Runtime/Engine/Private/Distributions.cpp, строка 3094 · function

```
void UDistributionVectorUniform::PostInitProperties()
```

AST · строки 3094–3104

```
3096 Вызывает Super::PostInitProperties()
3097 Если (HasAnyFlags(RF_NeedLoad) && (GetOuter()->IsA(UParticleModule::StaticClass()) || GetOuter()->IsA(USoundNode::StaticClass())))
3101   Записывает в Min значение FVector(UDistribution::DefaultValue)
3102   Записывает в Max значение FVector(UDistribution::DefaultValue)
```

<a id="sym-1325724"></a>

## UDistributionVectorUniform::PostLoad

Source/Runtime/Engine/Private/Distributions.cpp, строка 3106 · function

```
void UDistributionVectorUniform::PostLoad()
```

AST · строки 3106–3118

```
3108 Вызывает Super::PostLoad()
3110 Если (Min == FVector(UDistribution::DefaultValue))
3112   Записывает в Min значение FVector::ZeroVector
3114 Если (Max == FVector(UDistribution::DefaultValue))
3116   Записывает в Max значение FVector::ZeroVector
```

<a id="sym-1325725"></a>

## UDistributionVectorUniform::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3120 · function

```
FVector UDistributionVectorUniform::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 3120–3260

```
3122 Объявляет — FVector LocalMax = Max;
3123 Объявляет — FVector LocalMin = Min;
3125 Записывает в LocalMin.X значение (MirrorFlags[0] == EDVMF_Different) ? LocalMin.X : ((MirrorFlags[0] == EDVMF_Mirror) ? -LocalMax.X : LocalMax.X)
3126 Записывает в LocalMin.Y значение (MirrorFlags[1] == EDVMF_Different) ? LocalMin.Y : ((MirrorFlags[1] == EDVMF_Mirror) ? -LocalMax.Y : LocalMax.Y)
3127 Записывает в LocalMin.Z значение (MirrorFlags[2] == EDVMF_Different) ? LocalMin.Z : ((MirrorFlags[2] == EDVMF_Mirror) ? -LocalMax.Z : LocalMax.Z)
3129 Объявляет — float fX;
3130 Объявляет — float fY;
3131 Объявляет — float fZ;
3133 Объявляет — bool bMin = true;
3134 Если (bUseExtremes)
3136   Если (Extreme == 0)
3138     Если (DIST_GET_RANDOM_VALUE(InRandomStream) > 0.5f)
3140       Записывает в bMin значение false
3143   Иначе
3143     Если (Extreme > 0)
3145       Записывает в bMin значение false
3149 Выбор ветви — switch (LockedAxes)
3151   Ветка EDVLF_XY
3152     Если (bUseExtremes)
3154       Если (bMin)
3156         Записывает в fX значение LocalMin.X
3157         Записывает в fZ значение LocalMin.Z
3159       Иначе
3161         Записывает в fX значение LocalMax.X
3162         Записывает в fZ значение LocalMax.Z
3165     Иначе
3167       Записывает в fX значение LocalMax.X + (LocalMin.X - LocalMax.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
3168       Записывает в fZ значение LocalMax.Z + (LocalMin.Z - LocalMax.Z) * DIST_GET_RANDOM_VALUE(InRandomStream)
3170     Записывает в fY значение fX
3171     Выходит из ближайшего цикла или switch — break;
3172   Ветка EDVLF_XZ
3173     Если (bUseExtremes)
3175       Если (bMin)
3177         Записывает в fX значение LocalMin.X
3178         Записывает в fY значение LocalMin.Y
3180       Иначе
3182         Записывает в fX значение LocalMax.X
3183         Записывает в fY значение LocalMax.Y
3186     Иначе
3188       Записывает в fX значение LocalMax.X + (LocalMin.X - LocalMax.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
3189       Записывает в fY значение LocalMax.Y + (LocalMin.Y - LocalMax.Y) * DIST_GET_RANDOM_VALUE(InRandomStream)
3191     Записывает в fZ значение fX
3192     Выходит из ближайшего цикла или switch — break;
3193   Ветка EDVLF_YZ
3194     Если (bUseExtremes)
3196       Если (bMin)
3198         Записывает в fX значение LocalMin.X
3199         Записывает в fY значение LocalMin.Y
3201       Иначе
3203         Записывает в fX значение LocalMax.X
3204         Записывает в fY значение LocalMax.Y
3207     Иначе
3209       Записывает в fX значение LocalMax.X + (LocalMin.X - LocalMax.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
3210       Записывает в fY значение LocalMax.Y + (LocalMin.Y - LocalMax.Y) * DIST_GET_RANDOM_VALUE(InRandomStream)
3212     Записывает в fZ значение fY
3213     Выходит из ближайшего цикла или switch — break;
3214   Ветка EDVLF_XYZ
3215     Если (bUseExtremes)
3217       Если (bMin)
3219         Записывает в fX значение LocalMin.X
3221       Иначе
3223         Записывает в fX значение LocalMax.X
3226     Иначе
3228       Записывает в fX значение LocalMax.X + (LocalMin.X - LocalMax.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
3230     Записывает в fY значение fX
3231     Записывает в fZ значение fX
3232     Выходит из ближайшего цикла или switch — break;
3233   Ветка EDVLF_None
3234   Ветка default
3235     Если (bUseExtremes)
3237       Если (bMin)
3239         Записывает в fX значение LocalMin.X
3240         Записывает в fY значение LocalMin.Y
3241         Записывает в fZ значение LocalMin.Z
3243       Иначе
3245         Записывает в fX значение LocalMax.X
3246         Записывает в fY значение LocalMax.Y
3247         Записывает в fZ значение LocalMax.Z
3250     Иначе
3252       Записывает в fX значение LocalMax.X + (LocalMin.X - LocalMax.X) * DIST_GET_RANDOM_VALUE(InRandomStream)
3253       Записывает в fY значение LocalMax.Y + (LocalMin.Y - LocalMax.Y) * DIST_GET_RANDOM_VALUE(InRandomStream)
3254       Записывает в fZ значение LocalMax.Z + (LocalMin.Z - LocalMax.Z) * DIST_GET_RANDOM_VALUE(InRandomStream)
3256     Выходит из ближайшего цикла или switch — break;
3259 Возвращает FVector(fX, fY, fZ)
```

<a id="sym-1325726"></a>

## UDistributionVectorUniform::GetOperation

Source/Runtime/Engine/Private/Distributions.cpp, строка 3263 · function

```
ERawDistributionOperation UDistributionVectorUniform::GetOperation() const
```

AST · строки 3263–3272

```
3265 Если (Min == Max)
3268   Возвращает RDO_None
3271 Возвращает bUseExtremes ? RDO_Extreme : RDO_Random
```

<a id="sym-1325727"></a>

## UDistributionVectorUniform::GetLockFlag

Source/Runtime/Engine/Private/Distributions.cpp, строка 3274 · function

```
uint8 UDistributionVectorUniform::GetLockFlag() const
```

AST · строки 3274–3277

```
3276 Возвращает (uint8)LockedAxes
```

<a id="sym-1325728"></a>

## UDistributionVectorUniform::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 3279 · function

```
uint32 UDistributionVectorUniform::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 3279–3293

```
3282 Объявляет — FVector ValueMin = GetMinValue();
3283 Объявляет — FVector ValueMax = GetMaxValue();
3284 Записывает в Values[0] значение ValueMin.X
3285 Записывает в Values[1] значение ValueMin.Y
3286 Записывает в Values[2] значение ValueMin.Z
3287 Записывает в Values[3] значение ValueMax.X
3288 Записывает в Values[4] значение ValueMax.Y
3289 Записывает в Values[5] значение ValueMax.Z
3292 Возвращает 6
```

<a id="sym-1325729"></a>

## UDistributionVectorUniform::GetMinValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3297 · function

```
FVector UDistributionVectorUniform::GetMinValue() const
```

AST · строки 3297–3346

```
3299 Объявляет — FVector LocalMax = Max;
3300 Объявляет — FVector LocalMin = Min;
3302 Цикл — for (int32 i = 0; i < 3; i++)
3304   Выбор ветви — switch (MirrorFlags[i])
3306     Ветка EDVMF_Same
3306       Записывает в LocalMin[i] значение LocalMax[i]
3306       Выходит из ближайшего цикла или switch — break;
3307     Ветка EDVMF_Mirror
3307       Записывает в LocalMin[i] значение -LocalMax[i]
3307       Выходит из ближайшего цикла или switch — break;
3311 Объявляет — float fX;
3312 Объявляет — float fY;
3313 Объявляет — float fZ;
3315 Выбор ветви — switch (LockedAxes)
3317   Ветка EDVLF_XY
3318     Записывает в fX значение LocalMin.X
3319     Записывает в fY значение LocalMin.X
3320     Записывает в fZ значение LocalMin.Z
3321     Выходит из ближайшего цикла или switch — break;
3322   Ветка EDVLF_XZ
3323     Записывает в fX значение LocalMin.X
3324     Записывает в fY значение LocalMin.Y
3325     Записывает в fZ значение fX
3326     Выходит из ближайшего цикла или switch — break;
3327   Ветка EDVLF_YZ
3328     Записывает в fX значение LocalMin.X
3329     Записывает в fY значение LocalMin.Y
3330     Записывает в fZ значение fY
3331     Выходит из ближайшего цикла или switch — break;
3332   Ветка EDVLF_XYZ
3333     Записывает в fX значение LocalMin.X
3334     Записывает в fY значение fX
3335     Записывает в fZ значение fX
3336     Выходит из ближайшего цикла или switch — break;
3337   Ветка EDVLF_None
3338   Ветка default
3339     Записывает в fX значение LocalMin.X
3340     Записывает в fY значение LocalMin.Y
3341     Записывает в fZ значение LocalMin.Z
3342     Выходит из ближайшего цикла или switch — break;
3345 Возвращает FVector(fX, fY, fZ)
```

<a id="sym-1325730"></a>

## UDistributionVectorUniform::GetMaxValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3348 · function

```
FVector UDistributionVectorUniform::GetMaxValue() const
```

AST · строки 3348–3387

```
3350 Объявляет — FVector LocalMax = Max;
3352 Объявляет — float fX;
3353 Объявляет — float fY;
3354 Объявляет — float fZ;
3356 Выбор ветви — switch (LockedAxes)
3358   Ветка EDVLF_XY
3359     Записывает в fX значение LocalMax.X
3360     Записывает в fY значение LocalMax.X
3361     Записывает в fZ значение LocalMax.Z
3362     Выходит из ближайшего цикла или switch — break;
3363   Ветка EDVLF_XZ
3364     Записывает в fX значение LocalMax.X
3365     Записывает в fY значение LocalMax.Y
3366     Записывает в fZ значение fX
3367     Выходит из ближайшего цикла или switch — break;
3368   Ветка EDVLF_YZ
3369     Записывает в fX значение LocalMax.X
3370     Записывает в fY значение LocalMax.Y
3371     Записывает в fZ значение fY
3372     Выходит из ближайшего цикла или switch — break;
3373   Ветка EDVLF_XYZ
3374     Записывает в fX значение LocalMax.X
3375     Записывает в fY значение fX
3376     Записывает в fZ значение fX
3377     Выходит из ближайшего цикла или switch — break;
3378   Ветка EDVLF_None
3379   Ветка default
3380     Записывает в fX значение LocalMax.X
3381     Записывает в fY значение LocalMax.Y
3382     Записывает в fZ значение LocalMax.Z
3383     Выходит из ближайшего цикла или switch — break;
3386 Возвращает FVector(fX, fY, fZ)
```

<a id="sym-1325731"></a>

## UDistributionVectorUniform::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 3389 · function

```
int32 UDistributionVectorUniform::GetNumKeys() const
```

AST · строки 3389–3392

```
3391 Возвращает 1
```

<a id="sym-1325732"></a>

## UDistributionVectorUniform::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 3394 · function

```
int32 UDistributionVectorUniform::GetNumSubCurves() const
```

AST · строки 3394–3406

```
3396 Выбор ветви — switch (LockedAxes)
3398   Ветка EDVLF_XY
3399   Ветка EDVLF_XZ
3400   Ветка EDVLF_YZ
3401     Возвращает 4
3402   Ветка EDVLF_XYZ
3403     Возвращает 2
3405 Возвращает 6
```

<a id="sym-1325733"></a>

## UDistributionVectorUniform::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 3409 · function

```
FColor UDistributionVectorUniform::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 3409–3469

```
3411 Объявляет — const int32 SubCurves = GetNumSubCurves();
3414 Вызывает check(SubCurveIndex >= 0)
3415 Вызывает check(SubCurveIndex < SubCurves)
3417 Объявляет — const bool bShouldGroupMinAndMax = ( (SubCurves == 4) || (SubCurves == 6) );
3418 Объявляет — FColor ButtonColor;
3420 Выбор ветви — switch(SubCurveIndex)
3422   Ветка 0
3424     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
3425     Выходит из ближайшего цикла или switch — break;
3426   Ветка 1
3427     Если (bShouldGroupMinAndMax)
3430       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(28, 0, 0) : FColor(196, 0, 0)
3432     Иначе
3435       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
3437     Выходит из ближайшего цикла или switch — break;
3438   Ветка 2
3439     Если (bShouldGroupMinAndMax)
3442       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
3444     Иначе
3447       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
3449     Выходит из ближайшего цикла или switch — break;
3450   Ветка 3
3452     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 28, 0) : FColor(0, 196, 0)
3453     Выходит из ближайшего цикла или switch — break;
3454   Ветка 4
3456     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
3457     Выходит из ближайшего цикла или switch — break;
3458   Ветка 5
3460     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 28) : FColor(0, 0, 196)
3461     Выходит из ближайшего цикла или switch — break;
3462   Ветка default
3464     Вызывает check(false)
3465     Выходит из ближайшего цикла или switch — break;
3468 Возвращает ButtonColor
```

<a id="sym-1325734"></a>

## UDistributionVectorUniform::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 3471 · function

```
float UDistributionVectorUniform::GetKeyIn(int32 KeyIndex)
```

AST · строки 3471–3475

```
3473 Вызывает check( KeyIndex == 0 )
3474 Возвращает 0.f
```

<a id="sym-1325735"></a>

## UDistributionVectorUniform::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 3477 · function

```
float UDistributionVectorUniform::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 3477–3523

```
3479 Вызывает check( SubIndex >= 0 && SubIndex < 6 )
3480 Вызывает check( KeyIndex == 0 )
3482 Объявляет — FVector LocalMax = Max;
3483 Объявляет — FVector LocalMin = Min;
3485 Цикл — for (int32 i = 0; i < 3; i++)
3487   Выбор ветви — switch (MirrorFlags[i])
3489     Ветка EDVMF_Same
3489       Записывает в LocalMin[i] значение LocalMax[i]
3489       Выходит из ближайшего цикла или switch — break;
3490     Ветка EDVMF_Mirror
3490       Записывает в LocalMin[i] значение -LocalMax[i]
3490       Выходит из ближайшего цикла или switch — break;
3494 Выбор ветви — switch (LockedAxes)
3496   Ветка EDVLF_XY
3497     Записывает в LocalMin.Y значение LocalMin.X
3498     Выходит из ближайшего цикла или switch — break;
3499   Ветка EDVLF_XZ
3500     Записывает в LocalMin.Z значение LocalMin.X
3501     Выходит из ближайшего цикла или switch — break;
3502   Ветка EDVLF_YZ
3503     Записывает в LocalMin.Z значение LocalMin.Y
3504     Выходит из ближайшего цикла или switch — break;
3505   Ветка EDVLF_XYZ
3506     Записывает в LocalMin.Y значение LocalMin.X
3507     Записывает в LocalMin.Z значение LocalMin.X
3508     Выходит из ближайшего цикла или switch — break;
3509   Ветка EDVLF_None
3510   Ветка default
3511     Выходит из ближайшего цикла или switch — break;
3514 Выбор ветви — switch (SubIndex)
3516   Ветка 0
3516     Возвращает LocalMin.X
3517   Ветка 1
3517     Возвращает LocalMax.X
3518   Ветка 2
3518     Возвращает LocalMin.Y
3519   Ветка 3
3519     Возвращает LocalMax.Y
3520   Ветка 4
3520     Возвращает LocalMin.Z
3522 Возвращает LocalMax.Z
```

<a id="sym-1325736"></a>

## UDistributionVectorUniform::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 3525 · function

```
FColor UDistributionVectorUniform::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 3525–3554

```
3527 Вызывает check( SubIndex >= 0 && SubIndex < 6)
3528 Вызывает check( KeyIndex == 0 )
3530 Если (SubIndex == 0)
3532   Возвращает FColor(128, 0, 0)
3534 Иначе
3534   Если (SubIndex == 1)
3536     Возвращает FColor::Red
3538   Иначе
3538     Если (SubIndex == 2)
3540       Возвращает FColor(0, 128, 0)
3542     Иначе
3542       Если (SubIndex == 3)
3544         Возвращает FColor::Green
3546       Иначе
3546         Если (SubIndex == 4)
3548           Возвращает FColor(0, 0, 128)
3550         Иначе
3552           Возвращает FColor::Blue
```

<a id="sym-1325737"></a>

## UDistributionVectorUniform::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3556 · function

```
void UDistributionVectorUniform::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 3556–3560

```
3558 Записывает в MinIn значение 0.f
3559 Записывает в MaxIn значение 0.f
```

<a id="sym-1325738"></a>

## UDistributionVectorUniform::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3562 · function

```
void UDistributionVectorUniform::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 3562–3606

```
3564 Объявляет — FVector LocalMax = Max;
3565 Объявляет — FVector LocalMin = Min;
3567 Цикл — for (int32 i = 0; i < 3; i++)
3569   Выбор ветви — switch (MirrorFlags[i])
3571     Ветка EDVMF_Same
3571       Записывает в LocalMin[i] значение LocalMax[i]
3571       Выходит из ближайшего цикла или switch — break;
3572     Ветка EDVMF_Mirror
3572       Записывает в LocalMin[i] значение -LocalMax[i]
3572       Выходит из ближайшего цикла или switch — break;
3576 Объявляет — FVector LocalMin2;
3577 Объявляет — FVector LocalMax2;
3579 Выбор ветви — switch (LockedAxes)
3581   Ветка EDVLF_XY
3582     Записывает в LocalMin2 значение FVector(LocalMin.X, LocalMin.X, LocalMin.Z)
3583     Записывает в LocalMax2 значение FVector(LocalMax.X, LocalMax.X, LocalMax.Z)
3584     Выходит из ближайшего цикла или switch — break;
3585   Ветка EDVLF_XZ
3586     Записывает в LocalMin2 значение FVector(LocalMin.X, LocalMin.Y, LocalMin.X)
3587     Записывает в LocalMax2 значение FVector(LocalMax.X, LocalMax.Y, LocalMax.X)
3588     Выходит из ближайшего цикла или switch — break;
3589   Ветка EDVLF_YZ
3590     Записывает в LocalMin2 значение FVector(LocalMin.X, LocalMin.Y, LocalMin.Y)
3591     Записывает в LocalMax2 значение FVector(LocalMax.X, LocalMax.Y, LocalMax.Y)
3592     Выходит из ближайшего цикла или switch — break;
3593   Ветка EDVLF_XYZ
3594     Записывает в LocalMin2 значение FVector(LocalMin.X)
3595     Записывает в LocalMax2 значение FVector(LocalMax.X)
3596     Выходит из ближайшего цикла или switch — break;
3597   Ветка EDVLF_None
3598   Ветка default
3599     Записывает в LocalMin2 значение FVector(LocalMin.X, LocalMin.Y, LocalMin.Z)
3600     Записывает в LocalMax2 значение FVector(LocalMax.X, LocalMax.Y, LocalMax.Z)
3601     Выходит из ближайшего цикла или switch — break;
3604 Записывает в MinOut значение LocalMin2.GetMin()
3605 Записывает в MaxOut значение LocalMax2.GetMax()
```

<a id="sym-1325739"></a>

## UDistributionVectorUniform::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 3608 · function

```
EInterpCurveMode UDistributionVectorUniform::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 3608–3612

```
3610 Вызывает check( KeyIndex == 0 )
3611 Возвращает CIM_Constant
```

<a id="sym-1325740"></a>

## UDistributionVectorUniform::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 3614 · function

```
void UDistributionVectorUniform::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 3614–3620

```
3616 Вызывает check( SubIndex >= 0 && SubIndex < 6)
3617 Вызывает check( KeyIndex == 0 )
3618 Записывает в ArriveTangent значение 0.f
3619 Записывает в LeaveTangent значение 0.f
```

<a id="sym-1325741"></a>

## UDistributionVectorUniform::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 3622 · function

```
float UDistributionVectorUniform::EvalSub(int32 SubIndex,float InVal)
```

Возвращает результат GetKeyOut с аргументами SubIndex, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3622–3625

```
3624 Возвращает GetKeyOut(SubIndex, 0)
```

<a id="sym-1325742"></a>

## UDistributionVectorUniform::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 3627 · function

```
int32 UDistributionVectorUniform::CreateNewKey(float KeyIn)
```

AST · строки 3627–3630

```
3629 Возвращает 0
```

<a id="sym-1325743"></a>

## UDistributionVectorUniform::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 3632 · function

```
void UDistributionVectorUniform::DeleteKey(int32 KeyIndex)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 3632–3635

```
3634 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325744"></a>

## UDistributionVectorUniform::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 3637 · function

```
int32 UDistributionVectorUniform::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 3637–3641

```
3639 Вызывает check( KeyIndex == 0 )
3640 Возвращает 0
```

<a id="sym-1325745"></a>

## UDistributionVectorUniform::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 3643 · function

```
void UDistributionVectorUniform::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 3643–3662

```
3645 Вызывает check( SubIndex >= 0 && SubIndex < 6 )
3646 Вызывает check( KeyIndex == 0 )
3648 Если (SubIndex == 0)
3649   Записывает в Min.X значение FMath::Min<float>(NewOutVal, Max.X)
3650 Иначе
3650   Если (SubIndex == 1)
3651     Записывает в Max.X значение FMath::Max<float>(NewOutVal, Min.X)
3652   Иначе
3652     Если (SubIndex == 2)
3653       Записывает в Min.Y значение FMath::Min<float>(NewOutVal, Max.Y)
3654     Иначе
3654       Если (SubIndex == 3)
3655         Записывает в Max.Y значение FMath::Max<float>(NewOutVal, Min.Y)
3656       Иначе
3656         Если (SubIndex == 4)
3657           Записывает в Min.Z значение FMath::Min<float>(NewOutVal, Max.Z)
3658         Иначе
3659           Записывает в Max.Z значение FMath::Max<float>(NewOutVal, Min.Z)
3661 Записывает в bIsDirty значение true
```

<a id="sym-1325746"></a>

## UDistributionVectorUniform::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 3664 · function

```
void UDistributionVectorUniform::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

Передаёт управление check с аргументами  KeyIndex == 0 . Сам вызов записан как отдельная инструкция.

AST · строки 3664–3667

```
3666 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325747"></a>

## UDistributionVectorUniform::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 3669 · function

```
void UDistributionVectorUniform::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 3669–3673

```
3671 Вызывает check( SubIndex >= 0 && SubIndex < 6)
3672 Вызывает check( KeyIndex == 0 )
```

<a id="sym-1325748"></a>

## UDistributionVectorUniform::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3676 · function

```
void UDistributionVectorUniform::GetRange(FVector & OutMin,FVector & OutMax) const
```

AST · строки 3676–3680

```
3678 Записывает в OutMin значение Min
3679 Записывает в OutMax значение Max
```

<a id="sym-1325749"></a>

## UDistributionVectorUniformCurve::UDistributionVectorUniformCurve

Source/Runtime/Engine/Private/Distributions.cpp, строка 3683 · function

```
UDistributionVectorUniformCurve::UDistributionVectorUniformCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3683–3694

```
3684 Инициализирует — : Super(ObjectInitializer)
3686 Записывает в bLockAxes1 значение false
3687 Записывает в bLockAxes2 значение false
3688 Записывает в LockedAxes[0] значение EDVLF_None
3689 Записывает в LockedAxes[1] значение EDVLF_None
3690 Записывает в MirrorFlags[0] значение EDVMF_Different
3691 Записывает в MirrorFlags[1] значение EDVMF_Different
3692 Записывает в MirrorFlags[2] значение EDVMF_Different
3693 Записывает в bUseExtremes значение false
```

<a id="sym-1325750"></a>

## UDistributionVectorUniformCurve::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3696 · function

```
FVector UDistributionVectorUniformCurve::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 3696–3728

```
3698 Объявляет — FTwoVectors Val = ConstantCurve.Eval(F, FTwoVectors());
3700 Объявляет — bool bMin = true;
3701 Если (bUseExtremes)
3703   Если (Extreme == 0)
3705     Если (DIST_GET_RANDOM_VALUE(InRandomStream) > 0.5f)
3707       Записывает в bMin значение false
3710   Иначе
3710     Если (Extreme < 0)
3712       Записывает в bMin значение false
3716 Вызывает LockAndMirror(Val)
3717 Если (bUseExtremes)
3719   Возвращает ((bMin == true) ? FVector(Val.v2.X, Val.v2.Y, Val.v2.Z) : FVector(Val.v1.X, Val.v1.Y, Val.v1.Z))
3721 Иначе
3723   Возвращает FVector( Val.v1.X + (Val.v2.X - Val.v1.X) * DIST_GET_RANDOM_VALUE(InRandomStream), Val.v1.Y + (Val.v2.Y - Val.v1.Y) * DIST_GET_RANDOM_VALUE(InRandomStream), Val.v1.Z + (Val.v2.Z - Val.v1.Z) * DIST_GET_RANDOM_VALUE(InRandomStream))
```

<a id="sym-1325751"></a>

## UDistributionVectorUniformCurve::GetOperation

Source/Runtime/Engine/Private/Distributions.cpp, строка 3731 · function

```
ERawDistributionOperation UDistributionVectorUniformCurve::GetOperation() const
```

AST · строки 3731–3744

```
3733 Если (ConstantCurve.Points.Num() == 1)
3736   Объявляет — const FInterpCurvePoint<FTwoVectors>& Value = ConstantCurve.Points[0];
3737   Если (Value.OutVal.v1 == Value.OutVal.v2)
3740     Возвращает RDO_None
3743 Возвращает bUseExtremes ? RDO_Extreme : RDO_Random
```

<a id="sym-1325752"></a>

## UDistributionVectorUniformCurve::InitializeRawEntry

Source/Runtime/Engine/Private/Distributions.cpp, строка 3747 · function

```
uint32 UDistributionVectorUniformCurve::InitializeRawEntry(float Time,float * Values) const
```

AST · строки 3747–3764

```
3750 Объявляет — FTwoVectors MinMax = GetMinMaxValue(Time, NULL);
3752 Вызывает LockAndMirror(MinMax)
3755 Записывает в Values[0] значение MinMax.v1.X
3756 Записывает в Values[1] значение MinMax.v1.Y
3757 Записывает в Values[2] значение MinMax.v1.Z
3758 Записывает в Values[3] значение MinMax.v2.X
3759 Записывает в Values[4] значение MinMax.v2.Y
3760 Записывает в Values[5] значение MinMax.v2.Z
3763 Возвращает 6
```

<a id="sym-1325753"></a>

## UDistributionVectorUniformCurve::GetMinMaxValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3769 · function

```
FTwoVectors UDistributionVectorUniformCurve::GetMinMaxValue(float F,UObject * Data) const
```

AST · строки 3769–3772

```
3771 Возвращает ConstantCurve.Eval(F, FTwoVectors())
```

<a id="sym-1325754"></a>

## UDistributionVectorUniformCurve::GetMinValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3774 · function

```
FVector UDistributionVectorUniformCurve::GetMinValue() const
```

AST · строки 3774–3778

```
3776 Вызывает check(!TEXT("Don't call me!"))
3777 Возвращает FVector::ZeroVector
```

<a id="sym-1325755"></a>

## UDistributionVectorUniformCurve::GetMaxValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 3782 · function

```
FVector UDistributionVectorUniformCurve::GetMaxValue() const
```

AST · строки 3782–3786

```
3784 Вызывает check(!TEXT("Don't call me!"))
3785 Возвращает FVector::ZeroVector
```

<a id="sym-1325756"></a>

## UDistributionVectorUniformCurve::GetNumKeys

Source/Runtime/Engine/Private/Distributions.cpp, строка 3788 · function

```
int32 UDistributionVectorUniformCurve::GetNumKeys() const
```

Возвращает результат ConstantCurve.Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3788–3791

```
3790 Возвращает ConstantCurve.Points.Num()
```

<a id="sym-1325757"></a>

## UDistributionVectorUniformCurve::GetNumSubCurves

Source/Runtime/Engine/Private/Distributions.cpp, строка 3793 · function

```
int32 UDistributionVectorUniformCurve::GetNumSubCurves() const
```

AST · строки 3793–3817

```
3795 Объявляет — int32 Count = 0;
3815 Записывает в Count значение 6
3816 Возвращает Count
```

<a id="sym-1325758"></a>

## UDistributionVectorUniformCurve::GetSubCurveButtonColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 3819 · function

```
FColor UDistributionVectorUniformCurve::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 3819–3879

```
3821 Объявляет — const int32 SubCurves = GetNumSubCurves();
3824 Вызывает check(SubCurveIndex >= 0)
3825 Вызывает check(SubCurveIndex < SubCurves)
3827 Объявляет — const bool bShouldGroupMinAndMax = ( (SubCurves == 4) || (SubCurves == 6) );
3828 Объявляет — FColor ButtonColor;
3830 Выбор ветви — switch(SubCurveIndex)
3832   Ветка 0
3834     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(32, 0, 0) : FColor::Red
3835     Выходит из ближайшего цикла или switch — break;
3836   Ветка 1
3837     Если (bShouldGroupMinAndMax)
3840       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(28, 0, 0) : FColor(196, 0, 0)
3842     Иначе
3845       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
3847     Выходит из ближайшего цикла или switch — break;
3848   Ветка 2
3849     Если (bShouldGroupMinAndMax)
3852       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 32, 0) : FColor::Green
3854     Иначе
3857       Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
3859     Выходит из ближайшего цикла или switch — break;
3860   Ветка 3
3862     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor( 0, 28, 0) : FColor(0 , 196, 0)
3863     Выходит из ближайшего цикла или switch — break;
3864   Ветка 4
3866     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor(0, 0, 32) : FColor::Blue
3867     Выходит из ближайшего цикла или switch — break;
3868   Ветка 5
3870     Записывает в ButtonColor значение bIsSubCurveHidden ? FColor( 0, 0, 28) : FColor(0, 0, 196)
3871     Выходит из ближайшего цикла или switch — break;
3872   Ветка default
3874     Вызывает check(false)
3875     Выходит из ближайшего цикла или switch — break;
3878 Возвращает ButtonColor
```

<a id="sym-1325759"></a>

## UDistributionVectorUniformCurve::GetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 3881 · function

```
float UDistributionVectorUniformCurve::GetKeyIn(int32 KeyIndex)
```

AST · строки 3881–3885

```
3883 Вызывает check( KeyIndex >= 0 && KeyIndex < ConstantCurve.Points.Num() )
3884 Возвращает ConstantCurve.Points[KeyIndex].InVal
```

<a id="sym-1325760"></a>

## UDistributionVectorUniformCurve::GetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 3887 · function

```
float UDistributionVectorUniformCurve::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 3887–3903

```
3889 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
3890 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
3894 Объявляет — FInterpCurvePoint<FTwoVectors> Point = ConstantCurve.Points[KeyIndex];
3896 Объявляет — FTwoVectors Val = Point.OutVal;
3897 Вызывает LockAndMirror(Val)
3898 Если ((SubIndex % 2) == 0)
3900   Возвращает Val.v1[SubIndex / 2]
3902 Возвращает Val.v2[SubIndex / 2]
```

<a id="sym-1325761"></a>

## UDistributionVectorUniformCurve::GetKeyColor

Source/Runtime/Engine/Private/Distributions.cpp, строка 3905 · function

```
FColor UDistributionVectorUniformCurve::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 3905–3934

```
3907 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
3908 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
3910 Если (SubIndex == 0)
3912   Возвращает FColor::Red
3914 Иначе
3914   Если (SubIndex == 1)
3916     Возвращает FColor(128,0,0)
3918   Иначе
3918     Если (SubIndex == 2)
3920       Возвращает FColor::Green
3922     Иначе
3922       Если (SubIndex == 3)
3924         Возвращает FColor(0,128,0)
3926       Иначе
3926         Если (SubIndex == 4)
3928           Возвращает FColor::Blue
3930         Иначе
3932           Возвращает FColor(0,0,128)
```

<a id="sym-1325762"></a>

## UDistributionVectorUniformCurve::GetInRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3936 · function

```
void UDistributionVectorUniformCurve::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 3936–3962

```
3938 Если (ConstantCurve.Points.Num() == 0)
3940   Записывает в MinIn значение 0.f
3941   Записывает в MaxIn значение 0.f
3943 Иначе
3945   Объявляет — float Min = UE_BIG_NUMBER;
3946   Объявляет — float Max = -UE_BIG_NUMBER;
3947   Цикл — for (int32 Index = 0; Index < ConstantCurve.Points.Num(); Index++)
3949     Объявляет — float Value = ConstantCurve.Points[Index].InVal;
3950     Если (Value < Min)
3952       Записывает в Min значение Value
3954     Если (Value > Max)
3956       Записывает в Max значение Value
3959   Записывает в MinIn значение Min
3960   Записывает в MaxIn значение Max
```

<a id="sym-1325763"></a>

## UDistributionVectorUniformCurve::GetOutRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 3964 · function

```
void UDistributionVectorUniformCurve::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 3964–3974

```
3966 Объявляет — FTwoVectors MinVec, MaxVec;
3968 Вызывает ConstantCurve.CalcBounds(MinVec, MaxVec, FTwoVectors())
3969 Вызывает LockAndMirror(MinVec)
3970 Вызывает LockAndMirror(MaxVec)
3972 Записывает в MinOut значение FMath::Min<float>(MinVec.GetMin(), MaxVec.GetMin())
3973 Записывает в MaxOut значение FMath::Max<float>(MinVec.GetMax(), MaxVec.GetMax())
```

<a id="sym-1325764"></a>

## UDistributionVectorUniformCurve::GetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 3976 · function

```
EInterpCurveMode UDistributionVectorUniformCurve::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 3976–3980

```
3978 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
3979 Возвращает ConstantCurve.Points[KeyIndex].InterpMode
```

<a id="sym-1325765"></a>

## UDistributionVectorUniformCurve::GetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 3982 · function

```
void UDistributionVectorUniformCurve::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 3982–4022

```
3984 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
3985 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
3987 Если (SubIndex == 0)
3989   Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v1.X
3990   Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v1.X
3992 Иначе
3993   Если (SubIndex == 1)
3995     Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v2.X
3996     Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v2.X
3998   Иначе
3999     Если (SubIndex == 2)
4001       Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v1.Y
4002       Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v1.Y
4004     Иначе
4005       Если (SubIndex == 3)
4007         Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v2.Y
4008         Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v2.Y
4010       Иначе
4011         Если (SubIndex == 4)
4013           Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v1.Z
4014           Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v1.Z
4016         Иначе
4017           Если (SubIndex == 5)
4019             Записывает в ArriveTangent значение ConstantCurve.Points[KeyIndex].ArriveTangent.v2.Z
4020             Записывает в LeaveTangent значение ConstantCurve.Points[KeyIndex].LeaveTangent.v2.Z
```

<a id="sym-1325766"></a>

## UDistributionVectorUniformCurve::EvalSub

Source/Runtime/Engine/Private/Distributions.cpp, строка 4024 · function

```
float UDistributionVectorUniformCurve::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 4024–4039

```
4026 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
4028 Объявляет — FTwoVectors Default;
4029 Объявляет — FTwoVectors OutVal = ConstantCurve.Eval(InVal, Default);
4030 Вызывает LockAndMirror(OutVal)
4031 Если ((SubIndex % 2) == 0)
4033   Возвращает OutVal.v1[SubIndex / 2]
4035 Иначе
4037   Возвращает OutVal.v2[SubIndex / 2]
```

<a id="sym-1325767"></a>

## UDistributionVectorUniformCurve::CreateNewKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 4041 · function

```
int32 UDistributionVectorUniformCurve::CreateNewKey(float KeyIn)
```

AST · строки 4041–4050

```
4043 Объявляет — FTwoVectors NewKeyVal = ConstantCurve.Eval(KeyIn, FTwoVectors());
4044 Объявляет — int32 NewPointIndex = ConstantCurve.AddPoint(KeyIn, NewKeyVal);
4045 Вызывает ConstantCurve.AutoSetTangents(0.f)
4047 Записывает в bIsDirty значение true
4049 Возвращает NewPointIndex
```

<a id="sym-1325768"></a>

## UDistributionVectorUniformCurve::DeleteKey

Source/Runtime/Engine/Private/Distributions.cpp, строка 4052 · function

```
void UDistributionVectorUniformCurve::DeleteKey(int32 KeyIndex)
```

AST · строки 4052–4059

```
4054 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
4055 Вызывает ConstantCurve.Points.RemoveAt(KeyIndex)
4056 Вызывает ConstantCurve.AutoSetTangents(0.f)
4058 Записывает в bIsDirty значение true
```

<a id="sym-1325769"></a>

## UDistributionVectorUniformCurve::SetKeyIn

Source/Runtime/Engine/Private/Distributions.cpp, строка 4061 · function

```
int32 UDistributionVectorUniformCurve::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 4061–4070

```
4063 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
4064 Объявляет — int32 NewPointIndex = ConstantCurve.MovePoint(KeyIndex, NewInVal);
4065 Вызывает ConstantCurve.AutoSetTangents(0.f)
4067 Записывает в bIsDirty значение true
4069 Возвращает NewPointIndex
```

<a id="sym-1325770"></a>

## UDistributionVectorUniformCurve::SetKeyOut

Source/Runtime/Engine/Private/Distributions.cpp, строка 4072 · function

```
void UDistributionVectorUniformCurve::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 4072–4121

```
4074 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
4075 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
4077 Объявляет — float Value;
4079 Объявляет — FInterpCurvePoint<FTwoVectors>* Point = &(ConstantCurve.Points[KeyIndex]);
4080 Вызывает check(Point)
4082 Если (SubIndex == 0)
4084   Записывает в Value значение FMath::Max<float>(NewOutVal, Point->OutVal.v2.X)
4085   Записывает в Point->OutVal.v1.X значение Value
4087 Иначе
4088   Если (SubIndex == 1)
4090     Записывает в Value значение FMath::Min<float>(NewOutVal, Point->OutVal.v1.X)
4091     Записывает в Point->OutVal.v2.X значение Value
4093   Иначе
4094     Если (SubIndex == 2)
4096       Записывает в Value значение FMath::Max<float>(NewOutVal, Point->OutVal.v2.Y)
4097       Записывает в Point->OutVal.v1.Y значение Value
4099     Иначе
4100       Если (SubIndex == 3)
4102         Записывает в Value значение FMath::Min<float>(NewOutVal, Point->OutVal.v1.Y)
4103         Записывает в Point->OutVal.v2.Y значение Value
4105       Иначе
4106         Если (SubIndex == 4)
4108           Записывает в Value значение FMath::Max<float>(NewOutVal, Point->OutVal.v2.Z)
4109           Записывает в Point->OutVal.v1.Z значение Value
4111         Иначе
4112           Если (SubIndex == 5)
4114             Записывает в Value значение FMath::Min<float>(NewOutVal, Point->OutVal.v1.Z)
4115             Записывает в Point->OutVal.v2.Z значение Value
4118 Вызывает ConstantCurve.AutoSetTangents(0.f)
4120 Записывает в bIsDirty значение true
```

<a id="sym-1325771"></a>

## UDistributionVectorUniformCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Distributions.cpp, строка 4123 · function

```
void UDistributionVectorUniformCurve::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

AST · строки 4123–4131

```
4125 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
4127 Записывает в ConstantCurve.Points[KeyIndex].InterpMode значение NewMode
4128 Вызывает ConstantCurve.AutoSetTangents(0.f)
4130 Записывает в bIsDirty значение true
```

<a id="sym-1325772"></a>

## UDistributionVectorUniformCurve::SetTangents

Source/Runtime/Engine/Private/Distributions.cpp, строка 4133 · function

```
void UDistributionVectorUniformCurve::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 4133–4175

```
4135 Вызывает check((SubIndex >= 0) && (SubIndex < 6))
4136 Вызывает check((KeyIndex >= 0) && (KeyIndex < ConstantCurve.Points.Num()))
4138 Если (SubIndex == 0)
4140   Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v1.X значение ArriveTangent
4141   Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v1.X значение LeaveTangent
4143 Иначе
4144   Если (SubIndex == 1)
4146     Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v2.X значение ArriveTangent
4147     Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v2.X значение LeaveTangent
4149   Иначе
4150     Если (SubIndex == 2)
4152       Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v1.Y значение ArriveTangent
4153       Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v1.Y значение LeaveTangent
4155     Иначе
4156       Если (SubIndex == 3)
4158         Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v2.Y значение ArriveTangent
4159         Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v2.Y значение LeaveTangent
4161       Иначе
4162         Если (SubIndex == 4)
4164           Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v1.Z значение ArriveTangent
4165           Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v1.Z значение LeaveTangent
4167         Иначе
4168           Если (SubIndex == 5)
4170             Записывает в ConstantCurve.Points[KeyIndex].ArriveTangent.v2.Z значение ArriveTangent
4171             Записывает в ConstantCurve.Points[KeyIndex].LeaveTangent.v2.Z значение LeaveTangent
4174 Записывает в bIsDirty значение true
```

<a id="sym-1325773"></a>

## UDistributionVectorUniformCurve::LockAndMirror

Source/Runtime/Engine/Private/Distributions.cpp, строка 4179 · function

```
void UDistributionVectorUniformCurve::LockAndMirror(FTwoVectors & Val) const
```

AST · строки 4179–4225

```
4182 Цикл — for (int32 i = 0; i < 3; i++)
4184   Выбор ветви — switch (MirrorFlags[i])
4186     Ветка EDVMF_Same
4186       Записывает в Val.v2[i] значение Val.v1[i]
4186       Выходит из ближайшего цикла или switch — break;
4187     Ветка EDVMF_Mirror
4187       Записывает в Val.v2[i] значение -Val.v1[i]
4187       Выходит из ближайшего цикла или switch — break;
4192 Выбор ветви — switch (LockedAxes[0])
4194   Ветка EDVLF_XY
4195     Записывает в Val.v1.Y значение Val.v1.X
4196     Выходит из ближайшего цикла или switch — break;
4197   Ветка EDVLF_XZ
4198     Записывает в Val.v1.Z значение Val.v1.X
4199     Выходит из ближайшего цикла или switch — break;
4200   Ветка EDVLF_YZ
4201     Записывает в Val.v1.Z значение Val.v1.Y
4202     Выходит из ближайшего цикла или switch — break;
4203   Ветка EDVLF_XYZ
4204     Записывает в Val.v1.Y значение Val.v1.X
4205     Записывает в Val.v1.Z значение Val.v1.X
4206     Выходит из ближайшего цикла или switch — break;
4209 Выбор ветви — switch (LockedAxes[0])
4211   Ветка EDVLF_XY
4212     Записывает в Val.v2.Y значение Val.v2.X
4213     Выходит из ближайшего цикла или switch — break;
4214   Ветка EDVLF_XZ
4215     Записывает в Val.v2.Z значение Val.v2.X
4216     Выходит из ближайшего цикла или switch — break;
4217   Ветка EDVLF_YZ
4218     Записывает в Val.v2.Z значение Val.v2.Y
4219     Выходит из ближайшего цикла или switch — break;
4220   Ветка EDVLF_XYZ
4221     Записывает в Val.v2.Y значение Val.v2.X
4222     Записывает в Val.v2.Z значение Val.v2.X
4223     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1325774"></a>

## UDistributionVectorUniformCurve::GetRange

Source/Runtime/Engine/Private/Distributions.cpp, строка 4228 · function

```
void UDistributionVectorUniformCurve::GetRange(FVector & OutMin,FVector & OutMax) const
```

AST · строки 4228–4249

```
4230 Объявляет — FTwoVectors MinVec, MaxVec;
4232 Вызывает ConstantCurve.CalcBounds(MinVec, MaxVec, FTwoVectors())
4233 Вызывает LockAndMirror(MinVec)
4234 Вызывает LockAndMirror(MaxVec)
4236 Если (MinVec.v1.X < MaxVec.v1.X)
4236   Записывает в OutMin.X значение MinVec.v1.X
4237 Иначе
4237   Записывает в OutMin.X значение MaxVec.v1.X
4238 Если (MinVec.v1.Y < MaxVec.v1.Y)
4238   Записывает в OutMin.Y значение MinVec.v1.Y
4239 Иначе
4239   Записывает в OutMin.Y значение MaxVec.v1.Y
4240 Если (MinVec.v1.Z < MaxVec.v1.Z)
4240   Записывает в OutMin.Z значение MinVec.v1.Z
4241 Иначе
4241   Записывает в OutMin.Z значение MaxVec.v1.Z
4243 Если (MinVec.v2.X > MaxVec.v2.X)
4243   Записывает в OutMax.X значение MinVec.v2.X
4244 Иначе
4244   Записывает в OutMax.X значение MaxVec.v2.X
4245 Если (MinVec.v2.Y > MaxVec.v2.Y)
4245   Записывает в OutMax.Y значение MinVec.v2.Y
4246 Иначе
4246   Записывает в OutMax.Y значение MaxVec.v2.Y
4247 Если (MinVec.v2.Z > MaxVec.v2.Z)
4247   Записывает в OutMax.Z значение MinVec.v2.Z
4248 Иначе
4248   Записывает в OutMax.Z значение MaxVec.v2.Z
```

<a id="sym-1325775"></a>

## UDistributionFloatParameterBase::UDistributionFloatParameterBase

Source/Runtime/Engine/Private/Distributions.cpp, строка 4252 · function

```
UDistributionFloatParameterBase::UDistributionFloatParameterBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4252–4257

```
4253 Инициализирует — : Super(ObjectInitializer)
4255 Записывает в MaxInput значение 1.0f
4256 Записывает в MaxOutput значение 1.0f
```

<a id="sym-1325776"></a>

## UDistributionFloatParameterBase::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 4259 · function

```
float UDistributionFloatParameterBase::GetValue(float F,UObject * Data,struct FRandomStream * InRandomStream) const
```

AST · строки 4259–4287

```
4261 Объявляет — float ParamFloat = 0.f;
4262 Объявляет — bool bFoundParam = GetParamValue(Data, ParameterName, ParamFloat);
4263 Если (!bFoundParam)
4265   Записывает в ParamFloat значение Constant
4268 Если (ParamMode == DPM_Direct)
4270   Возвращает ParamFloat
4272 Иначе
4272   Если (ParamMode == DPM_Abs)
4274     Записывает в ParamFloat значение FMath::Abs(ParamFloat)
4277 Объявляет — float Gradient;
4278 Если (MaxInput <= MinInput)
4279   Записывает в Gradient значение 0.f
4280 Иначе
4281   Записывает в Gradient значение (MaxOutput - MinOutput)/(MaxInput - MinInput)
4283 Объявляет — float ClampedParam = FMath::Clamp(ParamFloat, MinInput, MaxInput);
4284 Объявляет — float Output = MinOutput + ((ClampedParam - MinInput) * Gradient);
4286 Возвращает Output
```

<a id="sym-1325777"></a>

## UDistributionVectorParameterBase::UDistributionVectorParameterBase

Source/Runtime/Engine/Private/Distributions.cpp, строка 4290 · function

```
UDistributionVectorParameterBase::UDistributionVectorParameterBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4290–4296

```
4291 Инициализирует — : Super(ObjectInitializer)
4293 Записывает в MaxInput значение FVector(1.0f,1.0f,1.0f)
4294 Записывает в MaxOutput значение FVector(1.0f,1.0f,1.0f)
```

<a id="sym-1325778"></a>

## UDistributionVectorParameterBase::GetValue

Source/Runtime/Engine/Private/Distributions.cpp, строка 4298 · function

```
FVector UDistributionVectorParameterBase::GetValue(float F,UObject * Data,int32 Extreme,struct FRandomStream * InRandomStream) const
```

AST · строки 4298–4361

```
4300 Объявляет — FVector ParamVector(0.f);
4301 Объявляет — bool bFoundParam = GetParamValue(Data, ParameterName, ParamVector);
4302 Если (!bFoundParam)
4304   Записывает в ParamVector значение Constant
4307 Если (ParamModes[0] == DPM_Abs)
4309   Записывает в ParamVector.X значение FMath::Abs(ParamVector.X)
4312 Если (ParamModes[1] == DPM_Abs)
4314   Записывает в ParamVector.Y значение FMath::Abs(ParamVector.Y)
4317 Если (ParamModes[2] == DPM_Abs)
4319   Записывает в ParamVector.Z значение FMath::Abs(ParamVector.Z)
4322 Объявляет — FVector Gradient;
4323 Если (MaxInput.X <= MinInput.X)
4324   Записывает в Gradient.X значение 0.f
4325 Иначе
4326   Записывает в Gradient.X значение (MaxOutput.X - MinOutput.X)/(MaxInput.X - MinInput.X)
4328 Если (MaxInput.Y <= MinInput.Y)
4329   Записывает в Gradient.Y значение 0.f
4330 Иначе
4331   Записывает в Gradient.Y значение (MaxOutput.Y - MinOutput.Y)/(MaxInput.Y - MinInput.Y)
4333 Если (MaxInput.Z <= MinInput.Z)
4334   Записывает в Gradient.Z значение 0.f
4335 Иначе
4336   Записывает в Gradient.Z значение (MaxOutput.Z - MinOutput.Z)/(MaxInput.Z - MinInput.Z)
4338 Объявляет — FVector ClampedParam;
4339 Записывает в ClampedParam.X значение FMath::Clamp(ParamVector.X, MinInput.X, MaxInput.X)
4340 Записывает в ClampedParam.Y значение FMath::Clamp(ParamVector.Y, MinInput.Y, MaxInput.Y)
4341 Записывает в ClampedParam.Z значение FMath::Clamp(ParamVector.Z, MinInput.Z, MaxInput.Z)
4343 Объявляет — FVector Output = MinOutput + ((ClampedParam - MinInput) * Gradient);
4345 Если (ParamModes[0] == DPM_Direct)
4347   Записывает в Output.X значение ParamVector.X
4350 Если (ParamModes[1] == DPM_Direct)
4352   Записывает в Output.Y значение ParamVector.Y
4355 Если (ParamModes[2] == DPM_Direct)
4357   Записывает в Output.Z значение ParamVector.Z
4360 Возвращает Output
```

<a id="sym-1325779"></a>

## ADocumentationActor::ADocumentationActor

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 14 · function

```
ADocumentationActor::ADocumentationActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–30

```
15 Инициализирует — : Super(ObjectInitializer)
17 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
18 Записывает в RootComponent значение SceneComponent
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Записывает в Billboard значение CreateDefaultSubobject<UMaterialBillboardComponent>(TEXT("BillboardComponent"))
23   Если (!IsRunningCommandlet() && (Billboard != NULL))
25     Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MaterialAsset(TEXT("/Engine/EditorMaterials/HelpActorMaterial"));
26     Вызывает Billboard->AddElement(MaterialAsset.Object, nullptr, false, 32.0f, 32.0f, nullptr)
27     Вызывает Billboard->SetupAttachment(RootComponent)
```

<a id="sym-1325780"></a>

## ADocumentationActor::OpenDocumentLink

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 32 · function

```
bool ADocumentationActor::OpenDocumentLink() const
```

AST · строки 32–41

```
34 Объявляет — bool bOpened = false;
36 Ветка препроцессора — #if WITH_EDITOR
37   Записывает в bOpened значение IDocumentation::Get()->Open(DocumentLink, FDocumentationSourceInfo(TEXT("doc_actors")))
40 Возвращает bOpened
```

<a id="sym-1325781"></a>

## ADocumentationActor::HasValidDocumentLink

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 43 · function

```
bool ADocumentationActor::HasValidDocumentLink() const
```

AST · строки 43–52

```
45 Объявляет — bool bDocumentValid = false;
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Записывает в bDocumentValid значение DocumentLink.IsEmpty() == false
51 Возвращает bDocumentValid
```

<a id="sym-1325782"></a>

## ADocumentationActor::GetLinkType

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 54 · function

```
EDocumentationActorType::Type ADocumentationActor::GetLinkType() const
```

AST · строки 54–57

```
56 Возвращает LinkType
```

<a id="sym-1325783"></a>

## ADocumentationActor::PostLoad

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 60 · function

```
void ADocumentationActor::PostLoad()
```

AST · строки 60–65

```
62 Вызывает Super::PostLoad()
64 Вызывает UpdateLinkType()
```

<a id="sym-1325784"></a>

## ADocumentationActor::PostEditChangeProperty

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 68 · function

```
void ADocumentationActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 68–73

```
70 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
72 Вызывает UpdateLinkType()
```

<a id="sym-1325785"></a>

## ADocumentationActor::UpdateLinkType

Source/Runtime/Engine/Private/DocumentationActor.cpp, строка 76 · function

```
void ADocumentationActor::UpdateLinkType()
```

AST · строки 76–96

```
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
79   Записывает в DocumentLink значение DocumentLink.Replace(TEXT("\\"), TEXT("/"))
80   Если (DocumentLink.IsEmpty() == true)
82     Записывает в LinkType значение EDocumentationActorType::None
84   Иначе
84     Если ((DocumentLink.StartsWith(TEXT("HTTP://")) == true) || (DocumentLink.StartsWith(TEXT("HTTPS://")) == true))
86       Записывает в LinkType значение EDocumentationActorType::URLLink
88     Иначе
90       Записывает в LinkType значение EDocumentationActorType::UDNLink
92   Ветка препроцессора — #else
93     Записывает в LinkType значение EDocumentationActorType::None
```

<a id="sym-1325786"></a>

## UE::Private::OnEnableDrawDebugHelpersChanged

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 25 · function

```
void UE::Private::OnEnableDrawDebugHelpersChanged(IConsoleVariable * EnableDrawDebugHelpersVar)
```

AST · строки 25–36

```
28 Если (!EnableDrawDebugHelpersVar->GetBool())
30   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
32     Вызывает FlushPersistentDebugLines(WorldContext.World())
33     Вызывает FlushDebugStrings(WorldContext.World())
```

<a id="sym-1325787"></a>

## AdjustColorForServer

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 51 · function

```
FColor AdjustColorForServer(const FColor InColor)
```

AST · строки 51–61

```
53 Если (GServerDrawDebugColorTintStrength > 0.0f)
55   Возвращает FMath::Lerp(FLinearColor::FromSRGBColor(InColor), GServerDrawDebugColorTint, GServerDrawDebugColorTintStrength).ToFColor(/*bSRGB=*/ true)
57 Иначе
59   Возвращает InColor
```

<a id="sym-1325788"></a>

## CanDrawServerDebugInContext

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 63 · function

```
bool CanDrawServerDebugInContext(const FWorldContext & WorldContext)
```

AST · строки 63–71

```
65 Возвращает (WorldContext.WorldType == EWorldType::PIE) && (WorldContext.World() != nullptr) && (WorldContext.World()->GetNetMode() == NM_Client) && (WorldContext.GameViewport != nullptr) && (WorldContext.GameViewport->EngineShowFlags.ServerDrawDebug)
```

<a id="sym-1325789"></a>

## FlushPersistentDebugLines

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 92 · function

```
void FlushPersistentDebugLines(const UWorld * InWorld)
```

AST с фрагментами · строки 92–123

```
94 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
96   Если (InWorld)
98     Если (ULineBatchComponent* WorldPersistentLineBatcher = InWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent))
100       Вызывает WorldPersistentLineBatcher->Flush()
102     Если (ULineBatchComponent* ForegroundPersistentLineBatcher = InWorld->GetLineBatcher(UWorld::ELineBatcherType::ForegroundPersistent))
104       Вызывает ForegroundPersistentLineBatcher->Flush()
108 Ветка препроцессора — #if WITH_EDITOR
109   Операция — else { if (GIsEditor) { for (const FWorldContext& WorldContext : GEngine->GetWorldContexts()) { if (CanDrawServerDebugInContext(WorldContext)) { FlushPersistentDebugLines(WorldContext.World()); } } } }
```

<a id="sym-1325790"></a>

## GetDebugLineBatcher

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 125 · function

```
ULineBatchComponent * GetDebugLineBatcher(const UWorld * InWorld,bool bPersistentLines,float LifeTime,bool bDepthIsForeground)
```

AST · строки 125–140

```
127 Если (InWorld)
129   Если (bPersistentLines || LifeTime > 0.f)
131     Возвращает bDepthIsForeground ? InWorld->GetLineBatcher(UWorld::ELineBatcherType::ForegroundPersistent) : InWorld->GetLineBatcher(UWorld::ELineBatcherType::WorldPersistent)
133   Иначе
135     Возвращает bDepthIsForeground ? InWorld->GetLineBatcher(UWorld::ELineBatcherType::Foreground) : InWorld->GetLineBatcher(UWorld::ELineBatcherType::World)
139 Возвращает nullptr
```

<a id="sym-1325791"></a>

## GetDebugLineLifeTime

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 142 · function

```
float GetDebugLineLifeTime(ULineBatchComponent * LineBatcher,float LifeTime,bool bPersistent)
```

AST · строки 142–145

```
144 Возвращает bPersistent ? -1.0f : ((LifeTime > 0.f) ? LifeTime : LineBatcher->DefaultLifeTime)
```

<a id="sym-1325792"></a>

## DrawDebugLine

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 147 · function

```
void DrawDebugLine(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 147–164

```
149 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
151 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
154   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
156     Объявляет — float const LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
157     Вызывает LineBatcher->DrawLine(LineStart, LineEnd, Color, DepthPriority, Thickness, LineLifeTime)
160 Иначе
162   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugLine, LineStart, LineEnd, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325793"></a>

## DrawDebugPoint

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 166 · function

```
void DrawDebugPoint(const UWorld * InWorld,FVector const & Position,float Size,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority)
```

AST · строки 166–183

```
168 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
170 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
173   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
175     Объявляет — const float PointLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
176     Вызывает LineBatcher->DrawPoint(Position, Color.ReinterpretAsLinear(), Size, DepthPriority, PointLifeTime)
179 Иначе
181   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugPoint, Position, Size, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1325794"></a>

## DrawDebugDirectionalArrow

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 185 · function

```
void DrawDebugDirectionalArrow(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,float ArrowSize,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 185–207

```
187 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
190 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
192   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
194     Объявляет — float const LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
195     Если (ArrowSize <= 0)
197       Записывает в ArrowSize значение 10.f
200     Вызывает LineBatcher->DrawDirectionalArrow(LineStart, LineEnd, ArrowSize, Color, LineLifeTime, DepthPriority, Thickness)
203 Иначе
205   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugDirectionalArrow, LineStart, LineEnd, ArrowSize, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325795"></a>

## DrawDebugBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 209 · function

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Box,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 209–227

```
211 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
214 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
217   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
219     Объявляет — const float BoxLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
220     Вызывает LineBatcher->DrawBox(Center, Box, Color, BoxLifeTime, DepthPriority, Thickness)
223 Иначе
225   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugBox, Center, Box, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325796"></a>

## DrawDebugBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 229 · function

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Box,const FQuat & Rotation,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 229–247

```
231 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
234 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
237   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
239     Объявляет — float const BoxLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
240     Вызывает LineBatcher->DrawBox(Center, Box, Rotation, Color, BoxLifeTime, DepthPriority, Thickness)
243 Иначе
245   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugBox, Center, Box, Rotation, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325797"></a>

## DrawDebugMesh

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 250 · function

```
void DrawDebugMesh(const UWorld * InWorld,TArray<FVector> const & Verts,TArray<int32> const & Indices,FColor const & Color,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 250–267

```
252 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
255 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
257   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistent, LifeTime, false))
259     Объявляет — float const ActualLifetime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistent);
260     Вызывает LineBatcher->DrawMesh(Verts, Indices, Color, DepthPriority, ActualLifetime)
263 Иначе
265   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugMesh, Verts, Indices, AdjustColorForServer(Color), bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325798"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 269 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FBox const & Box,FColor const & Color,const FTransform & Transform,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 269–286

```
271 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
274 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
276   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistent, LifeTime, false))
278     Объявляет — float const ActualLifetime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistent);
279     Вызывает LineBatcher->DrawSolidBox(Box, Transform, Color, DepthPriority, ActualLifetime)
282 Иначе
284   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugSolidBox, Box, AdjustColorForServer(Color), Transform, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325799"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 288 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FColor const & Color,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 288–296

```
290 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
293 Объявляет — FBox Box = FBox::BuildAABB(Center, Extent);
295 Вызывает DrawDebugSolidBox(InWorld, Box, Color, FTransform::Identity, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325800"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 298 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FQuat const & Rotation,FColor const & Color,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 298–306

```
300 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
302 Объявляет — FTransform Transform(Rotation, Center, FVector(1.0f, 1.0f, 1.0f));
303 Объявляет — FBox Box = FBox::BuildAABB(FVector::ZeroVector, Extent);
305 Вызывает DrawDebugSolidBox(InWorld, Box, Color, Transform, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325801"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 309 · function

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,float Size,FColor const & Color,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 309–314

```
311 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
313 Вызывает DrawDebugSolidPlane(InWorld, P, Loc, FVector2D(Size, Size), Color, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325802"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 316 · function

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,FVector2D const & Extents,FColor const & Color,bool bPersistent,float LifeTime,uint8 DepthPriority)
```

AST · строки 316–352

```
318 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
321 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
323   Объявляет — FVector const ClosestPtOnPlane = Loc - P.PlaneDot(Loc) * P;
325   Объявляет — FVector U, V;
326   Вызывает P.FindBestAxisVectors(U, V)
327   Обновляет U операцией *= с Extents.Y
328   Обновляет V операцией *= с Extents.X
330   Объявляет — TArray<FVector> Verts;
331   Вызывает Verts.AddUninitialized(4)
332   Записывает в Verts[0] значение ClosestPtOnPlane + U + V
333   Записывает в Verts[1] значение ClosestPtOnPlane - U + V
334   Записывает в Verts[2] значение ClosestPtOnPlane + U - V
335   Записывает в Verts[3] значение ClosestPtOnPlane - U - V
337   Объявляет — TArray<int32> Indices;
338   Вызывает Indices.AddUninitialized(6)
339   Записывает в Indices[0] значение 0
339   Записывает в Indices[1] значение 2
339   Записывает в Indices[2] значение 1
340   Записывает в Indices[3] значение 1
340   Записывает в Indices[4] значение 2
340   Записывает в Indices[5] значение 3
343   Вызывает DrawDebugMesh(InWorld, Verts, Indices, Color, bPersistent, LifeTime, DepthPriority)
346   Вызывает DrawDebugDirectionalArrow(InWorld, ClosestPtOnPlane, ClosestPtOnPlane + P * 16.f, 8.f, FColor::White, bPersistent, LifeTime, DepthPriority)
348 Иначе
350   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugSolidPlane, P, Loc, Extents, AdjustColorForServer(Color), bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325803"></a>

## DrawDebugCoordinateSystem

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 354 · function

```
void DrawDebugCoordinateSystem(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 354–379

```
356 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
359 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
361   Объявляет — FRotationMatrix R(AxisRot);
362   Объявляет — FVector const X = R.GetScaledAxis( EAxis::X );
363   Объявляет — FVector const Y = R.GetScaledAxis( EAxis::Y );
364   Объявляет — FVector const Z = R.GetScaledAxis( EAxis::Z );
367   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
369     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
370     Вызывает LineBatcher->DrawLine(AxisLoc, AxisLoc + X*Scale, FColor::Red, DepthPriority, Thickness, LineLifeTime )
371     Вызывает LineBatcher->DrawLine(AxisLoc, AxisLoc + Y*Scale, FColor::Green, DepthPriority, Thickness, LineLifeTime )
372     Вызывает LineBatcher->DrawLine(AxisLoc, AxisLoc + Z*Scale, FColor::Blue, DepthPriority, Thickness, LineLifeTime )
375 Иначе
377   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCoordinateSystem, AxisLoc, AxisRot, Scale, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325804"></a>

## DrawDebugCrosshairs

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 381 · function

```
void DrawDebugCrosshairs(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority)
```

AST · строки 381–406

```
383 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
386 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
388   Объявляет — FRotationMatrix R(AxisRot);
389   Объявляет — FVector const X = 0.5f * R.GetScaledAxis(EAxis::X);
390   Объявляет — FVector const Y = 0.5f * R.GetScaledAxis(EAxis::Y);
391   Объявляет — FVector const Z = 0.5f * R.GetScaledAxis(EAxis::Z);
394   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
396     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
397     Вызывает LineBatcher->DrawLine(AxisLoc - X*Scale, AxisLoc + X*Scale, Color, DepthPriority, 0.f, LineLifeTime)
398     Вызывает LineBatcher->DrawLine(AxisLoc - Y*Scale, AxisLoc + Y*Scale, Color, DepthPriority, 0.f, LineLifeTime)
399     Вызывает LineBatcher->DrawLine(AxisLoc - Z*Scale, AxisLoc + Z*Scale, Color, DepthPriority, 0.f, LineLifeTime)
402 Иначе
404   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCrosshairs, AxisLoc, AxisRot, Scale, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1325805"></a>

## InternalDrawDebugCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 409 · function

```
void InternalDrawDebugCircle(const UWorld * InWorld,const FMatrix & TransformMatrix,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness=0.f)
```

AST · строки 409–438

```
411 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
413 Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
415   Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
418   Записывает в Segments значение FMath::Max(Segments, 4)
419   Объявляет — const float AngleStep = 2.f * UE_PI / float(Segments);
421   Объявляет — const FVector Center = TransformMatrix.GetOrigin();
422   Объявляет — const FVector AxisY = TransformMatrix.GetScaledAxis(EAxis::Y);
423   Объявляет — const FVector AxisZ = TransformMatrix.GetScaledAxis(EAxis::Z);
425   Объявляет — TArray<FBatchedLine> Lines;
426   Вызывает Lines.Empty(Segments)
428   Объявляет — float Angle = 0.f;
429   Цикл с условием — while (Segments--)
431     Объявляет — const FVector Vertex1 = Center + Radius * (AxisY * FMath::Cos(Angle) + AxisZ * FMath::Sin(Angle));
432     Обновляет Angle операцией += с AngleStep
433     Объявляет — const FVector Vertex2 = Center + Radius * (AxisY * FMath::Cos(Angle) + AxisZ * FMath::Sin(Angle));
434     Вызывает Lines.Add(FBatchedLine(Vertex1, Vertex2, Color, LineLifeTime, Thickness, DepthPriority))
436   Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-1325806"></a>

## DrawDebugCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 440 · function

```
void DrawDebugCircle(const UWorld * InWorld,const FMatrix & TransformMatrix,double Radius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness,bool bDrawAxis)
```

AST · строки 440–471

```
442 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
445 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
447   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
449     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
451     Вызывает InternalDrawDebugCircle(InWorld, TransformMatrix, Radius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
453     Если (bDrawAxis)
455       Объявляет — const FVector Center = TransformMatrix.GetOrigin();
456       Объявляет — const FVector AxisY = TransformMatrix.GetScaledAxis( EAxis::Y );
457       Объявляет — const FVector AxisZ = TransformMatrix.GetScaledAxis( EAxis::Z );
459       Объявляет — TArray<FBatchedLine> Lines;
460       Вызывает Lines.Empty(2)
461       Вызывает Lines.Add(FBatchedLine(Center - Radius * AxisY, Center + Radius * AxisY, Color, LineLifeTime, Thickness, DepthPriority))
462       Вызывает Lines.Add(FBatchedLine(Center - Radius * AxisZ, Center + Radius * AxisZ, Color, LineLifeTime, Thickness, DepthPriority))
463       Вызывает LineBatcher->DrawLines(Lines)
467 Иначе
469   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCircle, TransformMatrix, Radius, Segments, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness, bDrawAxis)
```

<a id="sym-1325807"></a>

## DrawDebugCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 473 · function

```
void DrawDebugCircle(const UWorld * InWorld,FVector Center,double Radius,int32 Segments,const FColor & Color,bool PersistentLines,float LifeTime,uint8 DepthPriority,float Thickness,FVector YAxis,FVector ZAxis,bool bDrawAxis)
```

AST · строки 473–495

```
475 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
477 Объявляет — FMatrix TM;
478 Вызывает TM.SetOrigin(Center)
479 Вызывает TM.SetAxis(0, FVector(1,0,0))
480 Вызывает TM.SetAxis(1, YAxis)
481 Вызывает TM.SetAxis(2, ZAxis)
483 Вызывает DrawDebugCircle( InWorld, TM, Radius, Segments, Color, PersistentLines, LifeTime, DepthPriority, Thickness, bDrawAxis )
```

<a id="sym-1325808"></a>

## DrawDebugCircleArc

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 497 · function

```
void DrawDebugCircleArc(const UWorld * InWorld,const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,int32 Segments,const FColor & Color,bool PersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 497–535

```
499 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
501 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
503   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, PersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
505     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, PersistentLines);
508     Записывает в Segments значение FMath::Max(Segments, 4)
509     Объявляет — const float AngleStep = AngleWidth / float(Segments) * 2.f;
511     Объявляет — FVector AxisY, AxisZ;
512     Объявляет — FVector DirectionNorm = Direction.GetSafeNormal();
513     Вызывает DirectionNorm.FindBestAxisVectors(AxisZ, AxisY)
515     Объявляет — TArray<FBatchedLine> Lines;
516     Вызывает Lines.Empty(Segments)
517     Объявляет — float Angle = -AngleWidth;
518     Объявляет — FVector PrevVertex = Center + Radius * (AxisY * -FMath::Sin(Angle) + DirectionNorm * FMath::Cos(Angle));
519     Цикл с условием — while (Segments--)
521       Обновляет Angle операцией += с AngleStep
522       Объявляет — FVector NextVertex = Center + Radius * (AxisY * -FMath::Sin(Angle) + DirectionNorm * FMath::Cos(Angle));
523       Вызывает Lines.Emplace(FBatchedLine(PrevVertex, NextVertex, Color, LineLifeTime, Thickness, DepthPriority))
524       Записывает в PrevVertex значение NextVertex
527     Вызывает LineBatcher->DrawLines(Lines)
530 Иначе
532   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCircleArc, Center, Radius, Direction, AngleWidth, Segments, AdjustColorForServer(Color), PersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325809"></a>

## DrawDebugCircleArc

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 537 · function

```
void DrawDebugCircleArc(const UWorld * InWorld,const FVector & Center,float Radius,const FQuat & Rotation,float AngleWidth,int32 Segments,const FColor & Color,bool PersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 537–575

```
539 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
541 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
543   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, PersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
545     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, PersistentLines);
548     Записывает в Segments значение FMath::Max(Segments, 4)
549     Объявляет — const float AngleStep = AngleWidth / static_cast<float>(Segments) * 2.f;
551     Объявляет — const FVector AxisX = Rotation.Vector();
552     Объявляет — const FVector AxisY = Rotation.GetAxisY();
554     Объявляет — TArray<FBatchedLine> Lines;
555     Вызывает Lines.Reserve(Segments)
556     Объявляет — float Angle = -AngleWidth;
558     Объявляет — FVector PrevVertex = Center + Radius * (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
560     Цикл с условием — while (Segments--)
562       Обновляет Angle операцией += с AngleStep
563       Объявляет — const FVector NextVertex = Center + Radius * (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
564       Вызывает Lines.Emplace(FBatchedLine(PrevVertex, NextVertex, Color, LineLifeTime, Thickness, DepthPriority))
565       Записывает в PrevVertex значение NextVertex
568     Вызывает LineBatcher->DrawLines(Lines)
571 Иначе
573   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCircleArc, Center, Radius, Rotation, AngleWidth, Segments, AdjustColorForServer(Color), PersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325810"></a>

## DrawDebug2DDonut

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 577 · function

```
void DrawDebug2DDonut(const UWorld * InWorld,const FMatrix & TransformMatrix,float InnerRadius,float OuterRadius,int32 Segments,const FColor & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 577–610

```
579 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
582 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
584   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
586     Объявляет — const float LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
589     Записывает в Segments значение FMath::Max((Segments - 4) / 2, 4)
590     Вызывает InternalDrawDebugCircle(InWorld, TransformMatrix, InnerRadius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
591     Вызывает InternalDrawDebugCircle(InWorld, TransformMatrix, OuterRadius, Segments, Color, bPersistentLines, LifeTime, DepthPriority, Thickness )
593     Объявляет — const FVector Center = TransformMatrix.GetOrigin();
594     Объявляет — const FVector AxisY = TransformMatrix.GetScaledAxis( EAxis::Y );
595     Объявляет — const FVector AxisZ = TransformMatrix.GetScaledAxis( EAxis::Z );
597     Объявляет — TArray<FBatchedLine> Lines;
598     Вызывает Lines.Empty(4)
599     Вызывает Lines.Add(FBatchedLine(Center - OuterRadius * AxisY, Center - InnerRadius * AxisY, Color, LineLifeTime, Thickness, DepthPriority))
600     Вызывает Lines.Add(FBatchedLine(Center + OuterRadius * AxisY, Center + InnerRadius * AxisY, Color, LineLifeTime, Thickness, DepthPriority))
601     Вызывает Lines.Add(FBatchedLine(Center - OuterRadius * AxisZ, Center - InnerRadius * AxisZ, Color, LineLifeTime, Thickness, DepthPriority))
602     Вызывает Lines.Add(FBatchedLine(Center + OuterRadius * AxisZ, Center + InnerRadius * AxisZ, Color, LineLifeTime, Thickness, DepthPriority))
603     Вызывает LineBatcher->DrawLines(Lines)
606 Иначе
608   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebug2DDonut, TransformMatrix, InnerRadius, OuterRadius, Segments, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325811"></a>

## DrawDebugSphere

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 612 · function

```
void DrawDebugSphere(const UWorld * InWorld,FVector const & Center,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 612–630

```
614 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
617 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
620   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
622     Объявляет — const float SphereLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
623     Вызывает LineBatcher->DrawSphere(Center, Radius, Segments, Color, SphereLifeTime, DepthPriority, Thickness)
626 Иначе
628   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugSphere, Center, Radius, Segments, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325812"></a>

## DrawDebugCylinder

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 632 · function

```
void DrawDebugCylinder(const UWorld * InWorld,FVector const & Start,FVector const & End,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 632–650

```
634 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
637 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
640   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
642     Объявляет — const float CylinderLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
643     Вызывает LineBatcher->DrawCylinder(Start, End, Radius, Segments, Color, CylinderLifeTime, DepthPriority, Thickness)
646 Иначе
648   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCylinder, Start, End, Radius, Segments, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325813"></a>

## DrawDebugAltCone

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 653 · function

```
void DrawDebugAltCone(const UWorld * InWorld,FVector const & Origin,FRotator const & Rotation,float Length,float AngleWidth,float AngleHeight,FColor const & DrawColor,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 653–721

```
655 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
657 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
660   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
662     Объявляет — FRotationMatrix const RM(Rotation);
663     Объявляет — FVector const AxisX = RM.GetScaledAxis(EAxis::X);
664     Объявляет — FVector const AxisY = RM.GetScaledAxis(EAxis::Y);
665     Объявляет — FVector const AxisZ = RM.GetScaledAxis(EAxis::Z);
667     Объявляет — float const LineLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
669     Объявляет — FVector const EndPoint = Origin + AxisX * Length;
670     Объявляет — FVector const Up = FMath::Tan(AngleHeight * 0.5f) * AxisZ * Length;
671     Объявляет — FVector const Right = FMath::Tan(AngleWidth * 0.5f) * AxisY * Length;
672     Объявляет — FVector const HalfUp = Up * 0.5f;
673     Объявляет — FVector const HalfRight = Right * 0.5f;
675     Объявляет — TArray<FBatchedLine> Lines;
676     Вызывает Lines.Empty()
678     Объявляет — FVector A = EndPoint + Up - Right;
679     Объявляет — FVector B = EndPoint + Up + Right;
680     Объявляет — FVector C = EndPoint - Up + Right;
681     Объявляет — FVector D = EndPoint - Up - Right;
684     Вызывает Lines.Add(FBatchedLine(Origin, A, DrawColor, LineLifeTime, Thickness, DepthPriority))
685     Вызывает Lines.Add(FBatchedLine(Origin, B, DrawColor, LineLifeTime, Thickness, DepthPriority))
686     Вызывает Lines.Add(FBatchedLine(Origin, C, DrawColor, LineLifeTime, Thickness, DepthPriority))
687     Вызывает Lines.Add(FBatchedLine(Origin, D, DrawColor, LineLifeTime, Thickness, DepthPriority))
690     Вызывает Lines.Add(FBatchedLine(A, B, DrawColor, LineLifeTime, Thickness, DepthPriority))
691     Вызывает Lines.Add(FBatchedLine(B, C, DrawColor, LineLifeTime, Thickness, DepthPriority))
692     Вызывает Lines.Add(FBatchedLine(C, D, DrawColor, LineLifeTime, Thickness, DepthPriority))
693     Вызывает Lines.Add(FBatchedLine(D, A, DrawColor, LineLifeTime, Thickness, DepthPriority))
696     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Up, DrawColor, LineLifeTime, Thickness, DepthPriority))
697     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Up, DrawColor, LineLifeTime, Thickness, DepthPriority))
698     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Right, DrawColor, LineLifeTime, Thickness, DepthPriority))
699     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Right, DrawColor, LineLifeTime, Thickness, DepthPriority))
702     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Up - HalfRight, DrawColor, LineLifeTime, Thickness, DepthPriority))
703     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Up + HalfRight, DrawColor, LineLifeTime, Thickness, DepthPriority))
705     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Up - HalfRight, DrawColor, LineLifeTime, Thickness, DepthPriority))
706     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Up + HalfRight, DrawColor, LineLifeTime, Thickness, DepthPriority))
708     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Right - HalfUp, DrawColor, LineLifeTime, Thickness, DepthPriority))
709     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint + Right + HalfUp, DrawColor, LineLifeTime, Thickness, DepthPriority))
711     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Right - HalfUp, DrawColor, LineLifeTime, Thickness, DepthPriority))
712     Вызывает Lines.Add(FBatchedLine(Origin, EndPoint - Right + HalfUp, DrawColor, LineLifeTime, Thickness, DepthPriority))
714     Вызывает LineBatcher->DrawLines(Lines)
717 Иначе
719   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugAltCone, Origin, Rotation, Length, AngleWidth, AngleHeight, AdjustColorForServer(DrawColor), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325814"></a>

## DrawDebugCone

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 723 · function

```
void DrawDebugCone(const UWorld * InWorld,FVector const & Origin,FVector const & Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FColor const & DrawColor,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 723–741

```
725 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
728 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
731   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
733     Объявляет — float const ConeLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
734     Вызывает LineBatcher->DrawCone(Origin, Direction, Length, AngleWidth, AngleHeight, NumSides, DrawColor, ConeLifeTime, DepthPriority, Thickness)
737 Иначе
739   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCone, Origin, Direction, Length, AngleWidth, AngleHeight, NumSides, AdjustColorForServer(DrawColor), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325815"></a>

## DrawDebugString

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 743 · function

```
void DrawDebugString(const UWorld * InWorld,FVector const & TextLocation,const FString & Text,class AActor * TestBaseActor,FColor const & TextColor,float Duration,bool bDrawShadow,float FontScale)
```

AST · строки 743–769

```
745 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
748 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
750   Вызывает check((TestBaseActor == nullptr) || (TestBaseActor->GetWorld() == InWorld))
751   Объявляет — AActor* BaseAct = (TestBaseActor != nullptr) ? TestBaseActor : InWorld->GetWorldSettings();
754   Цикл — for( FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
756     Объявляет — APlayerController* PlayerController = Iterator->Get();
757     Если (PlayerController && PlayerController->MyHUD && PlayerController->Player)
759       Вызывает PlayerController->MyHUD->AddDebugText(Text, BaseAct, Duration, TextLocation, TextLocation, TextColor, /*bSkipOverwriteCheck=*/ true, /*bAbsoluteLocation=*/ (TestBaseActor==nullptr), /*bKeepAttachedToActor=*/ false, nullptr, FontScale, bDrawShadow)
763 Иначе
767   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugString, (TestBaseActor != nullptr) ? (TextLocation + TestBaseActor->GetActorLocation()) : TextLocation, Text, /*TestBaseActor=*/ nullptr, AdjustColorForServer(TextColor), Duration, bDrawShadow, FontScale)
```

<a id="sym-1325816"></a>

## FlushDebugStrings

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 771 · function

```
void FlushDebugStrings(const UWorld * InWorld)
```

AST · строки 771–783

```
774 Цикл — for( FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
777   Объявляет — APlayerController* PlayerController = Iterator->Get();
778   Если (PlayerController && PlayerController->MyHUD)
780     Вызывает PlayerController->MyHUD->RemoveAllDebugStrings()
```

<a id="sym-1325817"></a>

## DrawDebugFrustum

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 785 · function

```
void DrawDebugFrustum(const UWorld * InWorld,const FMatrix & FrustumToWorld,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 785–831

```
787 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
790 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
792   Объявляет — FVector Vertices[2][2][2];
793   Цикл — for(uint32 Z = 0;Z < 2;Z++)
795     Цикл — for(uint32 Y = 0;Y < 2;Y++)
797       Цикл — for(uint32 X = 0;X < 2;X++)
799         Объявляет — FVector4 UnprojectedVertex = FrustumToWorld.TransformFVector4( FVector4( (X ? -1.0f : 1.0f), (Y ? -1.0f : 1.0f), (Z ? 0.0f : 1.0f), 1.0f ) );
807         Записывает в Vertices[X][Y][Z] значение FVector(UnprojectedVertex) / UnprojectedVertex.W
812   Вызывает DrawDebugLine(InWorld, Vertices[0][0][0], Vertices[0][0][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
813   Вызывает DrawDebugLine(InWorld, Vertices[1][0][0], Vertices[1][0][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
814   Вызывает DrawDebugLine(InWorld, Vertices[0][1][0], Vertices[0][1][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
815   Вызывает DrawDebugLine(InWorld, Vertices[1][1][0], Vertices[1][1][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
817   Вызывает DrawDebugLine(InWorld, Vertices[0][0][0], Vertices[0][1][0],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
818   Вызывает DrawDebugLine(InWorld, Vertices[1][0][0], Vertices[1][1][0],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
819   Вызывает DrawDebugLine(InWorld, Vertices[0][0][1], Vertices[0][1][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
820   Вызывает DrawDebugLine(InWorld, Vertices[1][0][1], Vertices[1][1][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
822   Вызывает DrawDebugLine(InWorld, Vertices[0][0][0], Vertices[1][0][0],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
823   Вызывает DrawDebugLine(InWorld, Vertices[0][1][0], Vertices[1][1][0],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
824   Вызывает DrawDebugLine(InWorld, Vertices[0][0][1], Vertices[1][0][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
825   Вызывает DrawDebugLine(InWorld, Vertices[0][1][1], Vertices[1][1][1],Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
827 Иначе
829   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugFrustum, FrustumToWorld, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325818"></a>

## DrawCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 833 · function

```
void DrawCircle(const UWorld * InWorld,const FVector & Base,const FVector & X,const FVector & Y,const FColor & Color,double Radius,int32 NumSides,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 833–846

```
835 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
837 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
838 Объявляет — FVector LastVertex = Base + X * Radius;
840 Цикл — for(int32 SideIndex = 0;SideIndex < NumSides;SideIndex++)
842   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
843   Вызывает DrawDebugLine(InWorld, LastVertex, Vertex, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
844   Записывает в LastVertex значение Vertex
```

<a id="sym-1325819"></a>

## DrawDebugCapsule

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 848 · function

```
void DrawDebugCapsule(const UWorld * InWorld,FVector const & Center,float HalfHeight,float Radius,const FQuat & Rotation,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 848–865

```
850 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
853 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
855   Если (ULineBatchComponent* const LineBatcher = GetDebugLineBatcher(InWorld, bPersistentLines, LifeTime, (DepthPriority == SDPG_Foreground)))
857     Объявляет — float const CapsuleLifeTime = GetDebugLineLifeTime(LineBatcher, LifeTime, bPersistentLines);
858     Вызывает LineBatcher->DrawCapsule(Center, HalfHeight, Radius, Rotation, Color, CapsuleLifeTime, DepthPriority, Thickness)
861 Иначе
863   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCapsule, Center, HalfHeight, Radius, Rotation, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325820"></a>

## DrawDebugCamera

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 868 · function

```
void DrawDebugCamera(const UWorld * InWorld,FVector const & Location,FRotator const & Rotation,float FOVDeg,float Scale,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority)
```

AST · строки 868–913

```
870 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
872 Объявляет — static float BaseScale = 4.f;
873 Объявляет — static FVector BaseProportions(2.f, 1.f, 1.5f);
876 Если (GEngine->GetNetMode(InWorld) != NM_DedicatedServer)
878   Вызывает DrawDebugCoordinateSystem(InWorld, Location, Rotation, BaseScale*Scale, bPersistentLines, LifeTime, DepthPriority)
879   Объявляет — FVector Extents = BaseProportions * BaseScale * Scale;
880   Вызывает DrawDebugBox(InWorld, Location, Extents, Rotation.Quaternion(), Color, bPersistentLines, LifeTime, DepthPriority)
883   Объявляет — FRotationTranslationMatrix Axes(Rotation, Location);
884   Объявляет — FVector XAxis = Axes.GetScaledAxis( EAxis::X );
885   Объявляет — FVector YAxis = Axes.GetScaledAxis( EAxis::Y );
886   Объявляет — FVector ZAxis = Axes.GetScaledAxis( EAxis::Z );
888   Объявляет — FVector LensPoint = Location + XAxis * Extents.X;
889   Объявляет — float LensSize = BaseProportions.Z * Scale * BaseScale;
890   Объявляет — float HalfLensSize = LensSize * FMath::Tan(FMath::DegreesToRadians(FOVDeg*0.5f));
891   Объявляет — FVector Corners[4] = { LensPoint + XAxis * LensSize + (YAxis * HalfLensSize) + (ZAxis * HalfLensSize), LensPoint + XAxis * LensSize + (YAxis * HalfLensSize) - (ZAxis * HalfLensSize), LensPoint + XAxis * LensSize - (YAxis * HalfLensSize) - (ZAxis * HalfLensSize), LensPoint + XAxis * LensSize - (YAxis * HalfLensSize) + (ZAxis * HalfLensSize), };
899   Вызывает DrawDebugLine(InWorld, LensPoint, Corners[0], Color, bPersistentLines, LifeTime, DepthPriority)
900   Вызывает DrawDebugLine(InWorld, LensPoint, Corners[1], Color, bPersistentLines, LifeTime, DepthPriority)
901   Вызывает DrawDebugLine(InWorld, LensPoint, Corners[2], Color, bPersistentLines, LifeTime, DepthPriority)
902   Вызывает DrawDebugLine(InWorld, LensPoint, Corners[3], Color, bPersistentLines, LifeTime, DepthPriority)
904   Вызывает DrawDebugLine(InWorld, Corners[0], Corners[1], Color, bPersistentLines, LifeTime, DepthPriority)
905   Вызывает DrawDebugLine(InWorld, Corners[1], Corners[2], Color, bPersistentLines, LifeTime, DepthPriority)
906   Вызывает DrawDebugLine(InWorld, Corners[2], Corners[3], Color, bPersistentLines, LifeTime, DepthPriority)
907   Вызывает DrawDebugLine(InWorld, Corners[3], Corners[0], Color, bPersistentLines, LifeTime, DepthPriority)
909 Иначе
911   Вызывает UE_DRAW_SERVER_DEBUG_ON_EACH_CLIENT(DrawDebugCamera, Location, Rotation, FOVDeg, Scale, AdjustColorForServer(Color), bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1325821"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 916 · function

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,FColor const & Color,float Alpha,int32 NumSamplesPerSegment,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 916–922

```
918 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
920 Объявляет — TConstArrayView<FColor> Colors(&Color, 1);
921 Вызывает DrawCentripetalCatmullRomSpline(InWorld, Points, Colors, Alpha, NumSamplesPerSegment, bPersistentLines, LifeTime, DepthPriority, Thickness)
```

<a id="sym-1325822"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 924 · function

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,TConstArrayView<FColor> Colors,float Alpha,int32 NumSamplesPerSegment,bool bPersistentLines,float LifeTime,uint8 DepthPriority,float Thickness)
```

AST · строки 924–996

```
926 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
928 Объявляет — const int32 NumPoints = Points.Num();
929 Объявляет — const int32 NumColors = Colors.Num();
930 Если (NumPoints > 1 && NumColors > 0)
932   Объявляет — auto GetT = [](float T, float Alpha, const FVector& P0, const FVector& P1) { const FVector P1P0 = P1 - P0; const float Dot = P1P0 | P1P0; const float Pow = FMath::Pow(Dot, Alpha * .5f); return Pow + T; };
940   Объявляет — auto LerpColor = [](FColor A, FColor B, float T) -> FColor { return FColor( FMath::RoundToInt(float(A.R) * (1.f - T) + float(B.R) * T), FMath::RoundToInt(float(A.G) * (1.f - T) + float(B.G) * T), FMath::RoundToInt(float(A.B) * (1.f - T) + float(B.B) * T), FMath::RoundToInt(float(A.A) * (1.f - T) + float(B.A) * T)); };
949   Объявляет — FVector PrevPoint = Points[0];
950   Цикл — for (int i = 0; i < NumPoints - 1; ++i)
952     Объявляет — const FVector& P0 = Points[FMath::Max(i - 1, 0)];
953     Объявляет — const FVector& P1 = Points[i];
954     Объявляет — const FVector& P2 = Points[i + 1];
955     Объявляет — const FVector& P3 = Points[FMath::Min(i + 2, NumPoints - 1)];
957     Объявляет — const float T0 = 0.0f;
958     Объявляет — const float T1 = GetT(T0, Alpha, P0, P1);
959     Объявляет — const float T2 = GetT(T1, Alpha, P1, P2);
960     Объявляет — const float T3 = GetT(T2, Alpha, P2, P3);
962     Объявляет — const float T1T0 = T1 - T0;
963     Объявляет — const float T2T1 = T2 - T1;
964     Объявляет — const float T3T2 = T3 - T2;
965     Объявляет — const float T2T0 = T2 - T0;
966     Объявляет — const float T3T1 = T3 - T1;
968     Объявляет — const bool bIsNearlyZeroT1T0 = FMath::IsNearlyZero(T1T0, UE_KINDA_SMALL_NUMBER);
969     Объявляет — const bool bIsNearlyZeroT2T1 = FMath::IsNearlyZero(T2T1, UE_KINDA_SMALL_NUMBER);
970     Объявляет — const bool bIsNearlyZeroT3T2 = FMath::IsNearlyZero(T3T2, UE_KINDA_SMALL_NUMBER);
971     Объявляет — const bool bIsNearlyZeroT2T0 = FMath::IsNearlyZero(T2T0, UE_KINDA_SMALL_NUMBER);
972     Объявляет — const bool bIsNearlyZeroT3T1 = FMath::IsNearlyZero(T3T1, UE_KINDA_SMALL_NUMBER);
974     Объявляет — const FColor Color1 = Colors[FMath::Min(i, NumColors - 1)];
975     Объявляет — const FColor Color2 = Colors[FMath::Min(i + 1, NumColors - 1)];
977     Цикл — for (int SampleIndex = 1; SampleIndex < NumSamplesPerSegment; ++SampleIndex)
979       Объявляет — const float ParametricDistance = float(SampleIndex) / float(NumSamplesPerSegment - 1);
981       Объявляет — const float T = FMath::Lerp(T1, T2, ParametricDistance);
983       Объявляет — const FVector A1 = bIsNearlyZeroT1T0 ? P0 : (T1 - T) / T1T0 * P0 + (T - T0) / T1T0 * P1;
984       Объявляет — const FVector A2 = bIsNearlyZeroT2T1 ? P1 : (T2 - T) / T2T1 * P1 + (T - T1) / T2T1 * P2;
985       Объявляет — const FVector A3 = bIsNearlyZeroT3T2 ? P2 : (T3 - T) / T3T2 * P2 + (T - T2) / T3T2 * P3;
986       Объявляет — const FVector B1 = bIsNearlyZeroT2T0 ? A1 : (T2 - T) / T2T0 * A1 + (T - T0) / T2T0 * A2;
987       Объявляет — const FVector B2 = bIsNearlyZeroT3T1 ? A2 : (T3 - T) / T3T1 * A2 + (T - T1) / T3T1 * A3;
988       Объявляет — const FVector Point = bIsNearlyZeroT2T1 ? B1 : (T2 - T) / T2T1 * B1 + (T - T1) / T2T1 * B2;
990       Вызывает DrawDebugLine(InWorld, PrevPoint, Point, LerpColor(Color1, Color2, ParametricDistance), bPersistentLines, LifeTime, DepthPriority, Thickness)
992       Записывает в PrevPoint значение Point
```

<a id="sym-1325823"></a>

## DrawCentripetalCatmullRomSpline::__anon197477200102

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 933 · function

```
DrawCentripetalCatmullRomSpline::__anon197477200102(float T, float Alpha, const FVector& P0, const FVector& P1)
```

Лямбда AST · строки 933–938

```
932 Захват лямбды — []
934 Объявляет — const FVector P1P0 = P1 - P0;
935 Объявляет — const float Dot = P1P0 | P1P0;
936 Объявляет — const float Pow = FMath::Pow(Dot, Alpha * .5f);
937 Возвращает Pow + T
```

<a id="sym-1325824"></a>

## DrawCentripetalCatmullRomSpline::__anon197477200202

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 941 · function

```
FColor DrawCentripetalCatmullRomSpline::__anon197477200202(FColor A, FColor B, float T)
```

Лямбда AST · строки 941–947

```
940 Захват лямбды — []
942 Возвращает FColor( FMath::RoundToInt(float(A.R) * (1.f - T) + float(B.R) * T), FMath::RoundToInt(float(A.G) * (1.f - T) + float(B.G) * T), FMath::RoundToInt(float(A.B) * (1.f - T) + float(B.B) * T), FMath::RoundToInt(float(A.A) * (1.f - T) + float(B.A) * T))
```

<a id="sym-1325825"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 998 · function

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FTransform const & DrawTransform,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent,float const & LifeTime,uint8 const & DepthPriority)
```

AST · строки 998–1043

```
1000 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1002 Объявляет — int const NumSamples = FloatHistory.GetNumSamples();
1003 Если (NumSamples >= 2)
1005   Объявляет — FVector DrawLocation = DrawTransform.GetLocation();
1006   Объявляет — FVector const AxisX = DrawTransform.GetUnitAxis(EAxis::Y);
1007   Объявляет — FVector const AxisY = DrawTransform.GetUnitAxis(EAxis::Z);
1008   Объявляет — FVector const AxisXStep = AxisX * DrawSize.X / float(NumSamples);
1009   Объявляет — FVector const AxisYStep = AxisY * DrawSize.Y / FMath::Max(FloatHistory.GetMinMaxRange(), UE_KINDA_SMALL_NUMBER);
1012   Вызывает DrawDebugLine(&WorldRef, DrawLocation, DrawLocation + AxisX * DrawSize.X, DrawColor, bPersistent, LifeTime, DepthPriority)
1013   Вызывает DrawDebugLine(&WorldRef, DrawLocation, DrawLocation + AxisY * DrawSize.Y, DrawColor, bPersistent, LifeTime, DepthPriority)
1014   Вызывает DrawDebugLine(&WorldRef, DrawLocation + AxisY * DrawSize.Y, DrawLocation + AxisX * DrawSize.X + AxisY * DrawSize.Y, DrawColor, bPersistent, LifeTime, DepthPriority)
1015   Вызывает DrawDebugLine(&WorldRef, DrawLocation + AxisX * DrawSize.X, DrawLocation + AxisX * DrawSize.X + AxisY * DrawSize.Y, DrawColor, bPersistent, LifeTime, DepthPriority)
1017   Объявляет — TArray<float> const & Samples = FloatHistory.GetSamples();
1019   Объявляет — TArray<FVector> Verts;
1020   Вызывает Verts.AddUninitialized(NumSamples * 2)
1022   Объявляет — TArray<int32> Indices;
1023   Вызывает Indices.AddUninitialized((NumSamples - 1) * 6)
1025   Записывает в Verts[0] значение DrawLocation
1026   Записывает в Verts[1] значение DrawLocation + AxisYStep * Samples[0]
1028   Цикл — for (int HistoryIndex = 1; HistoryIndex < NumSamples; HistoryIndex++)
1030     Обновляет DrawLocation операцией += с AxisXStep
1032     Объявляет — int const VertIndex = (HistoryIndex - 1) * 2;
1033     Записывает в Verts[VertIndex + 2] значение DrawLocation
1034     Записывает в Verts[VertIndex + 3] значение DrawLocation + AxisYStep * FMath::Clamp(Samples[HistoryIndex], FloatHistory.GetMinValue(), FloatHistory.GetMaxValue())
1036     Объявляет — int const StartIndex = (HistoryIndex - 1) * 6;
1037     Записывает в Indices[StartIndex + 0] значение VertIndex + 0
1037     Записывает в Indices[StartIndex + 1] значение VertIndex + 1
1037     Записывает в Indices[StartIndex + 2] значение VertIndex + 3
1038     Записывает в Indices[StartIndex + 3] значение VertIndex + 0
1038     Записывает в Indices[StartIndex + 4] значение VertIndex + 3
1038     Записывает в Indices[StartIndex + 5] значение VertIndex + 2
1041   Вызывает DrawDebugMesh(&WorldRef, Verts, Indices, DrawColor, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325826"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1045 · function

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FVector const & DrawLocation,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent,float const & LifeTime,uint8 const & DepthPriority)
```

AST · строки 1045–1054

```
1047 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1049 Объявляет — APlayerController * PlayerController = WorldRef.GetGameInstance() != nullptr ? WorldRef.GetGameInstance()->GetFirstLocalPlayerController() : nullptr;
1050 Объявляет — FRotator const DrawRotation = (PlayerController && PlayerController->PlayerCameraManager) ? PlayerController->PlayerCameraManager->GetCameraRotation() : FRotator(0, 0, 0);
1052 Объявляет — FTransform const DrawTransform(DrawRotation, DrawLocation);
1053 Вызывает DrawDebugFloatHistory(WorldRef, FloatHistory, DrawTransform, DrawSize, DrawColor, bPersistent, LifeTime, DepthPriority)
```

<a id="sym-1325827"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1059 · function

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

AST · строки 1059–1069

```
1061 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1063 Объявляет — FCanvasLineItem LineItem;
1064 Записывает в LineItem.Origin значение Start
1065 Записывает в LineItem.EndPos значение End
1066 Вызывает LineItem.SetColor(LineColor)
1068 Вызывает LineItem.Draw(Canvas->Canvas)
```

<a id="sym-1325828"></a>

## DrawDebugCanvasLine

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1071 · function

```
void DrawDebugCanvasLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

AST · строки 1071–1076

```
1073 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1075 Вызывает DrawDebugCanvas2DLine(Canvas, Canvas->Project(Start), Canvas->Project(End), LineColor)
```

<a id="sym-1325829"></a>

## DrawDebugCanvasCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1078 · function

```
void DrawDebugCanvasCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

AST · строки 1078–1091

```
1080 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1082 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1083 Объявляет — FVector LastVertex = Base + X * Radius;
1085 Цикл — for(int32 SideIndex = 0;SideIndex < NumSides;SideIndex++)
1087   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1088   Вызывает DrawDebugCanvasLine(Canvas, LastVertex, Vertex, Color)
1089   Записывает в LastVertex значение Vertex
```

<a id="sym-1325830"></a>

## DrawDebugCanvasHalfCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1093 · function

```
void DrawDebugCanvasHalfCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

AST · строки 1093–1106

```
1095 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1097 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1098 Объявляет — FVector LastVertex = Base + X * Radius;
1100 Цикл — for (int32 SideIndex = 0;SideIndex < NumSides / 2;SideIndex++)
1102   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1103   Вызывает DrawDebugCanvasLine(Canvas, LastVertex, Vertex, Color)
1104   Записывает в LastVertex значение Vertex
```

<a id="sym-1325831"></a>

## DrawDebugCanvasWireSphere

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1108 · function

```
void DrawDebugCanvasWireSphere(UCanvas * Canvas,const FVector & Base,FColor Color,float Radius,int32 NumSides)
```

AST · строки 1108–1115

```
1110 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1112 Вызывает DrawDebugCanvasCircle(Canvas, Base, FVector(1,0,0), FVector(0,1,0), Color, Radius, NumSides)
1113 Вызывает DrawDebugCanvasCircle(Canvas, Base, FVector(1,0,0), FVector(0,0,1), Color, Radius, NumSides)
1114 Вызывает DrawDebugCanvasCircle(Canvas, Base, FVector(0,1,0), FVector(0,0,1), Color, Radius, NumSides)
```

<a id="sym-1325832"></a>

## DrawDebugCanvasWireCone

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1117 · function

```
void DrawDebugCanvasWireCone(UCanvas * Canvas,const FTransform & Transform,float ConeRadius,float ConeAngle,int32 ConeSides,FColor Color)
```

AST · строки 1117–1160

```
1119 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1121 Объявляет — static const float TwoPI = 2.0f * UE_PI;
1122 Объявляет — static const float ToRads = UE_PI / 180.0f;
1123 Объявляет — static const float MaxAngle = 89.0f * ToRads + 0.001f;
1124 Объявляет — const float ClampedConeAngle = FMath::Clamp(ConeAngle * ToRads, 0.001f, MaxAngle);
1125 Объявляет — const float SinClampedConeAngle = FMath::Sin( ClampedConeAngle );
1126 Объявляет — const float CosClampedConeAngle = FMath::Cos( ClampedConeAngle );
1127 Объявляет — const FVector ConeDirection(1,0,0);
1128 Объявляет — const FVector ConeUpVector(0,1,0);
1129 Объявляет — const FVector ConeLeftVector(0,0,1);
1131 Объявляет — TArray<FVector> Verts;
1132 Вызывает Verts.AddUninitialized( ConeSides )
1134 Цикл — for ( int32 i = 0 ; i < Verts.Num() ; ++i )
1136   Объявляет — const float Theta = static_cast<float>( (TwoPI * i) / Verts.Num() );
1137   Записывает в Verts[i] значение (ConeDirection * (ConeRadius * CosClampedConeAngle)) + ((SinClampedConeAngle * ConeRadius * FMath::Cos( Theta )) * ConeUpVector) + ((SinClampedConeAngle * ConeRadius * FMath::Sin( Theta )) * ConeLeftVector)
1143 Цикл — for ( int32 i = 0 ; i < Verts.Num() ; ++i )
1145   Записывает в Verts[i] значение Transform.TransformPosition( Verts[i] )
1149 Цикл — for ( int32 i = 0 ; i < Verts.Num(); ++i )
1151   Вызывает DrawDebugCanvasLine( Canvas, Transform.GetLocation(), Verts[i], Color )
1155 Цикл — for ( int32 i = 0 ; i < Verts.Num()-1 ; ++i )
1157   Вызывает DrawDebugCanvasLine( Canvas, Verts[i], Verts[i+1], Color )
1159 Вызывает DrawDebugCanvasLine( Canvas, Verts[Verts.Num()-1], Verts[0], Color )
```

<a id="sym-1325833"></a>

## DrawDebugCanvasWireBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1162 · function

```
void DrawDebugCanvasWireBox(UCanvas * Canvas,const FMatrix & Transform,const FBox & Box,FColor Color)
```

AST · строки 1162–1189

```
1164 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1166 Объявляет — const FVector Vertices[] = { Transform.TransformPosition(FVector(Box.Min.X, Box.Min.Y, Box.Min.Z)), Transform.TransformPosition(FVector(Box.Min.X, Box.Min.Y, Box.Max.Z)), Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Min.Z)), Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Max.Z)), Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Min.Z)), Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Max.Z)), Transform.TransformPosition(FVector(Box.Max.X, Box.Max.Y, Box.Min.Z)), Transform.TransformPosition(FVector(Box.Max.X, Box.Max.Y, Box.Max.Z)) };
1178 Объявляет — const FIntVector2 Edges[] = { { 0, 1 }, { 2, 3 }, { 4, 5 }, { 6, 7 }, { 0, 4 }, { 4, 6 }, { 6, 2 }, { 2, 0 }, { 1, 5 }, { 5, 7 }, { 7, 3 }, { 3, 1 } };
1185 Перебор — for (const FIntVector2& Edge : Edges)
1187   Вызывает DrawDebugCanvasLine(Canvas, Vertices[Edge.X], Vertices[Edge.Y], Color)
```

<a id="sym-1325834"></a>

## DrawDebugCanvasCapsule

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1191 · function

```
void DrawDebugCanvasCapsule(UCanvas * Canvas,const FMatrix & Transform,float HalfLength,float Radius,const FColor & LineColor)
```

AST · строки 1191–1224

```
1193 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1195 Объявляет — constexpr int32 DrawCollisionSides = 16;
1197 Объявляет — FVector Origin = Transform.GetOrigin();
1198 Объявляет — FVector XAxis = Transform.GetScaledAxis(EAxis::X);
1199 Объявляет — FVector YAxis = Transform.GetScaledAxis(EAxis::Y);
1200 Объявляет — FVector ZAxis = Transform.GetScaledAxis(EAxis::Z);
1203 Объявляет — float HalfAxis = FMath::Max<float>(HalfLength - Radius, 1.f);
1204 Объявляет — FVector TopEnd = Origin + HalfAxis * ZAxis;
1205 Объявляет — FVector BottomEnd = Origin - HalfAxis * ZAxis;
1207 Вызывает DrawDebugCanvasCircle(Canvas, TopEnd, XAxis, YAxis, LineColor, Radius, DrawCollisionSides)
1208 Вызывает DrawDebugCanvasCircle(Canvas, BottomEnd, XAxis, YAxis, LineColor, Radius, DrawCollisionSides)
1211 Вызывает DrawDebugCanvasHalfCircle(Canvas, TopEnd, YAxis, ZAxis, LineColor, Radius, DrawCollisionSides)
1212 Вызывает DrawDebugCanvasHalfCircle(Canvas, TopEnd, XAxis, ZAxis, LineColor, Radius, DrawCollisionSides)
1214 Объявляет — FVector NegZAxis = -ZAxis;
1216 Вызывает DrawDebugCanvasHalfCircle(Canvas, BottomEnd, YAxis, NegZAxis, LineColor, Radius, DrawCollisionSides)
1217 Вызывает DrawDebugCanvasHalfCircle(Canvas, BottomEnd, XAxis, NegZAxis, LineColor, Radius, DrawCollisionSides)
1220 Вызывает DrawDebugCanvasLine(Canvas, TopEnd + Radius * XAxis, BottomEnd + Radius * XAxis, LineColor)
1221 Вызывает DrawDebugCanvasLine(Canvas, TopEnd - Radius * XAxis, BottomEnd - Radius * XAxis, LineColor)
1222 Вызывает DrawDebugCanvasLine(Canvas, TopEnd + Radius * YAxis, BottomEnd + Radius * YAxis, LineColor)
1223 Вызывает DrawDebugCanvasLine(Canvas, TopEnd - Radius * YAxis, BottomEnd - Radius * YAxis, LineColor)
```

<a id="sym-1325835"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1230 · function

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector2D & StartPosition,const FVector2D & EndPosition,const FLinearColor & LineColor,const float & LineThickness)
```

AST · строки 1230–1241

```
1232 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1234 Если (Canvas)
1236   Объявляет — FCanvasLineItem LineItem(StartPosition, EndPosition);
1237   Записывает в LineItem.LineThickness значение LineThickness
1238   Вызывает LineItem.SetColor(LineColor)
1239   Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-1325836"></a>

## DrawDebugCanvas2DCircle

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1243 · function

```
void DrawDebugCanvas2DCircle(UCanvas * Canvas,const FVector2D & Center,float Radius,int32 NumSides,const FLinearColor & LineColor,const float & LineThickness)
```

AST · строки 1243–1258

```
1245 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1247 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1248 Объявляет — FVector2D AxisX(1.f, 0.f);
1249 Объявляет — FVector2D AxisY(0.f, -1.f);
1250 Объявляет — FVector2D LastVertex = Center + AxisX * Radius;
1252 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
1254   Объявляет — const FVector2D Vertex = Center + (AxisX * FMath::Cos(AngleDelta * (SideIndex + 1)) + AxisY * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1255   Вызывает DrawDebugCanvas2DLine(Canvas, LastVertex, Vertex, LineColor, LineThickness)
1256   Записывает в LastVertex значение Vertex
```

<a id="sym-1325837"></a>

## DrawDebugCanvas2DBox

Source/Runtime/Engine/Private/DrawDebugHelpers.cpp, строка 1260 · function

```
void DrawDebugCanvas2DBox(UCanvas * Canvas,const FBox2D & Box,const FLinearColor & LineColor,const float & LineThickness)
```

AST · строки 1260–1272

```
1262 Операция — RETURN_IF_DEBUG_DRAW_DISABLED
1264 Если (Canvas)
1266   Объявляет — FCanvasBoxItem BoxItem(Box.Min, Box.GetSize());
1267   Записывает в BoxItem.LineThickness значение LineThickness
1268   Вызывает BoxItem.SetColor(LineColor)
1270   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-1325838"></a>

## UDynamicBlueprintBinding::UDynamicBlueprintBinding

Source/Runtime/Engine/Private/DynamicBlueprintBinding.cpp, строка 8 · function

```
UDynamicBlueprintBinding::UDynamicBlueprintBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1325839"></a>

## FGlobalDynamicMeshPoolPolicy::GetPoolBucketIndex

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 33 · function

```
uint32 FGlobalDynamicMeshPoolPolicy::GetPoolBucketIndex(uint32 Size)
```

AST · строки 33–57

```
35 Объявляет — unsigned long Lower = 0;
36 Объявляет — unsigned long Upper = NumPoolBucketSizes;
37 Объявляет — unsigned long Middle;
39 Тело цикла — do
41   Записывает в Middle значение ( Upper + Lower ) >> 1
42   Если ( Size <= BucketSizes[Middle-1] )
44     Записывает в Upper значение Middle
46   Иначе
48     Записывает в Lower значение Middle
39 Условие продолжения — ( Upper - Lower > 1 )
53 Вызывает check( Size <= BucketSizes[Lower] )
54 Вызывает check( (Lower == 0 ) || ( Size > BucketSizes[Lower-1] ) )
56 Возвращает Lower
```

<a id="sym-1325840"></a>

## FGlobalDynamicMeshPoolPolicy::GetPoolBucketSize

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 63 · function

```
uint32 FGlobalDynamicMeshPoolPolicy::GetPoolBucketSize(uint32 Bucket)
```

AST · строки 63–67

```
65 Вызывает check(Bucket < NumPoolBucketSizes)
66 Возвращает BucketSizes[Bucket]
```

<a id="sym-1325841"></a>

## FGlobalDynamicMeshIndexPolicy::CreateResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 101 · function

```
FBufferRHIRef FGlobalDynamicMeshIndexPolicy::CreateResource(FRHICommandListBase & RHICmdList,FGlobalDynamicMeshPoolPolicy::CreationArguments Args)
```

AST · строки 101–112

```
103 Объявляет — FGlobalDynamicMeshPoolPolicy::CreationArguments BufferSize = GetPoolBucketSize(GetPoolBucketIndex(Args));
104 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex(TEXT("FGlobalDynamicMeshIndexPolicy"), BufferSize, sizeof(DynamicMeshIndexType)) // The use of BUF_Static is deliberate - on OS X the buffer backing-store orphaning & reallocation will dominate execution time // so to avoid this we don't reuse a buffer for several frames, thereby avoiding the pipeline stall and the reallocation cost. .AddUsage(EBufferUsageFlags::Static) .DetermineInitialState();
111 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1325842"></a>

## FGlobalDynamicMeshIndexPolicy::GetCreationArguments

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 118 · function

```
FGlobalDynamicMeshPoolPolicy::CreationArguments FGlobalDynamicMeshIndexPolicy::GetCreationArguments(FBufferRHIRef Resource)
```

AST · строки 118–121

```
120 Возвращает (Resource->GetSize())
```

<a id="sym-1325843"></a>

## FGlobalDynamicMeshIndexPolicy::FreeResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 126 · function

```
void FGlobalDynamicMeshIndexPolicy::FreeResource(FBufferRHIRef Resource)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1325844"></a>

## FGlobalDynamicMeshIndexPool::~FGlobalDynamicMeshIndexPool

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 135 · function

```
FGlobalDynamicMeshIndexPool::~FGlobalDynamicMeshIndexPool()
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-1325845"></a>

## FGlobalDynamicMeshIndexPool::GetStatId

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 140 · function

```
TStatId FGlobalDynamicMeshIndexPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGlobalDynamicMeshIndexPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGlobalDynamicMeshIndexPool, STATGROUP_Tickables)
```

<a id="sym-1325846"></a>

## FGlobalDynamicMeshVertexPolicy::CreateResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 162 · function

```
FBufferRHIRef FGlobalDynamicMeshVertexPolicy::CreateResource(FRHICommandListBase & RHICmdList,FGlobalDynamicMeshPoolPolicy::CreationArguments Args)
```

AST · строки 162–172

```
164 Объявляет — FGlobalDynamicMeshPoolPolicy::CreationArguments BufferSize = GetPoolBucketSize(GetPoolBucketIndex(Args));
166 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FGlobalDynamicMeshVertexPolicy"), BufferSize) .AddUsage(EBufferUsageFlags::Volatile | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
171 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1325847"></a>

## FGlobalDynamicMeshVertexPolicy::GetCreationArguments

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 178 · function

```
FGlobalDynamicMeshPoolPolicy::CreationArguments FGlobalDynamicMeshVertexPolicy::GetCreationArguments(FBufferRHIRef Resource)
```

AST · строки 178–181

```
180 Возвращает (Resource->GetSize())
```

<a id="sym-1325848"></a>

## FGlobalDynamicMeshVertexPolicy::FreeResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 186 · function

```
void FGlobalDynamicMeshVertexPolicy::FreeResource(FBufferRHIRef Resource)
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-1325849"></a>

## FGlobalDynamicMeshVertexPool::~FGlobalDynamicMeshVertexPool

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 195 · function

```
FGlobalDynamicMeshVertexPool::~FGlobalDynamicMeshVertexPool()
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-1325850"></a>

## FGlobalDynamicMeshVertexPool::GetStatId

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 200 · function

```
TStatId FGlobalDynamicMeshVertexPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGlobalDynamicMeshVertexPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGlobalDynamicMeshVertexPool, STATGROUP_Tickables)
```

<a id="sym-1325851"></a>

## FDynamicMeshIndexBuffer32::FDynamicMeshIndexBuffer32

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 207 · prototype

```
FDynamicMeshIndexBuffer32::FDynamicMeshIndexBuffer32()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1325852"></a>

## FDynamicMeshIndexBuffer32::~FDynamicMeshIndexBuffer32

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 208 · prototype

```
FDynamicMeshIndexBuffer32::~FDynamicMeshIndexBuffer32()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1325853"></a>

## FDynamicMeshIndexBuffer32::InitRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 210 · function

```
void FDynamicMeshIndexBuffer32::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 210–213

```
212 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FDynamicMeshIndexBuffer32"), UsageFlags, MakeConstArrayView(Indices))
```

<a id="sym-1325854"></a>

## FDynamicMeshIndexBuffer16::FDynamicMeshIndexBuffer16

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 215 · prototype

```
FDynamicMeshIndexBuffer16::FDynamicMeshIndexBuffer16()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1325855"></a>

## FDynamicMeshIndexBuffer16::~FDynamicMeshIndexBuffer16

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 216 · prototype

```
FDynamicMeshIndexBuffer16::~FDynamicMeshIndexBuffer16()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1325856"></a>

## FDynamicMeshIndexBuffer16::InitRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 218 · function

```
void FDynamicMeshIndexBuffer16::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 218–221

```
220 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FDynamicMeshIndexBuffer16"), UsageFlags, MakeConstArrayView(Indices))
```

<a id="sym-1325857"></a>

## FDynamicMeshBufferAllocator::~FDynamicMeshBufferAllocator

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 224 · function

```
FDynamicMeshBufferAllocator::~FDynamicMeshBufferAllocator()
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-1325858"></a>

## FDynamicMeshBufferAllocator::GetIndexBufferSize

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 228 · function

```
int32 FDynamicMeshBufferAllocator::GetIndexBufferSize(uint32 NumElements) const
```

AST · строки 228–231

```
230 Возвращает NumElements * sizeof(DynamicMeshIndexType)
```

<a id="sym-1325859"></a>

## FDynamicMeshBufferAllocator::GetVertexBufferSize

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 233 · function

```
int32 FDynamicMeshBufferAllocator::GetVertexBufferSize(uint32 Stride,uint32 NumElements) const
```

AST · строки 233–236

```
235 Возвращает NumElements * Stride
```

<a id="sym-1325860"></a>

## FDynamicMeshBufferAllocator::AllocIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 238 · function

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocIndexBuffer(uint32 NumElements)
```

AST · строки 238–241

```
240 Возвращает AllocIndexBuffer(FRHICommandListImmediate::Get(), NumElements)
```

<a id="sym-1325861"></a>

## FDynamicMeshBufferAllocator::AllocIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 243 · function

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocIndexBuffer(FRHICommandListBase & RHICmdList,uint32 NumElements)
```

AST · строки 243–253

```
245 Объявляет — uint32 SizeInBytes = GetIndexBufferSize(NumElements);
247 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex(TEXT("FDynamicMeshBufferAllocator"), SizeInBytes, sizeof(DynamicMeshIndexType)) .AddUsage(EBufferUsageFlags::Volatile) .DetermineInitialState();
252 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1325862"></a>

## FDynamicMeshBufferAllocator::ReleaseIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 255 · function

```
void FDynamicMeshBufferAllocator::ReleaseIndexBuffer(FBufferRHIRef & IndexBufferRHI)
```

Выполняет присваивание IndexBufferRHI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в IndexBufferRHI значение nullptr
```

<a id="sym-1325863"></a>

## FDynamicMeshBufferAllocator::AllocVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 260 · function

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocVertexBuffer(uint32 Stride,uint32 NumElements)
```

AST · строки 260–263

```
262 Возвращает AllocVertexBuffer(FRHICommandListImmediate::Get(), Stride, NumElements)
```

<a id="sym-1325864"></a>

## FDynamicMeshBufferAllocator::AllocVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 265 · function

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocVertexBuffer(FRHICommandListBase & RHICmdList,uint32 Stride,uint32 NumElements)
```

AST · строки 265–275

```
267 Объявляет — uint32 SizeInBytes = GetVertexBufferSize(Stride, NumElements);
269 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FDynamicMeshBufferAllocator"), SizeInBytes) .AddUsage(EBufferUsageFlags::Volatile | EBufferUsageFlags::ShaderResource) .DetermineInitialState();
274 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1325865"></a>

## FDynamicMeshBufferAllocator::ReleaseVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 277 · function

```
void FDynamicMeshBufferAllocator::ReleaseVertexBuffer(FBufferRHIRef & VertexBufferRHI)
```

Выполняет присваивание VertexBufferRHI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в VertexBufferRHI значение nullptr
```

<a id="sym-1325866"></a>

## FPooledDynamicMeshBufferAllocator::AllocIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 285 · function

```
FBufferRHIRef FPooledDynamicMeshBufferAllocator::AllocIndexBuffer(FRHICommandListBase & RHICmdList,uint32 NumElements)
```

AST · строки 285–294

```
287 Объявляет — uint32 SizeInBytes = NumElements * sizeof(DynamicMeshIndexType);
288 Если (SizeInBytes <= FGlobalDynamicMeshIndexPolicy().GetPoolBucketSize(FGlobalDynamicMeshIndexPolicy::NumPoolBuckets - 1))
290   Возвращает GDynamicMeshIndexPool.CreatePooledResource(RHICmdList, SizeInBytes)
293 Возвращает FDynamicMeshBufferAllocator::AllocIndexBuffer(RHICmdList, NumElements)
```

<a id="sym-1325867"></a>

## FPooledDynamicMeshBufferAllocator::ReleaseIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 296 · function

```
void FPooledDynamicMeshBufferAllocator::ReleaseIndexBuffer(FBufferRHIRef & IndexBufferRHI)
```

AST · строки 296–307

```
298 Если (IsValidRef(IndexBufferRHI))
300   Если (IndexBufferRHI->GetSize() <= FGlobalDynamicMeshIndexPolicy().GetPoolBucketSize(FGlobalDynamicMeshIndexPolicy::NumPoolBuckets - 1))
302     Вызывает GDynamicMeshIndexPool.ReleasePooledResource(MoveTemp(IndexBufferRHI))
305   Записывает в IndexBufferRHI значение nullptr
```

<a id="sym-1325868"></a>

## FPooledDynamicMeshBufferAllocator::AllocVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 309 · function

```
FBufferRHIRef FPooledDynamicMeshBufferAllocator::AllocVertexBuffer(FRHICommandListBase & RHICmdList,uint32 Stride,uint32 NumElements)
```

AST · строки 309–318

```
311 Объявляет — uint32 SizeInBytes = NumElements * Stride;
312 Если (SizeInBytes <= FGlobalDynamicMeshVertexPolicy().GetPoolBucketSize(FGlobalDynamicMeshVertexPolicy::NumPoolBuckets - 1))
314   Возвращает GDynamicMeshVertexPool.CreatePooledResource(RHICmdList, SizeInBytes)
317 Возвращает FDynamicMeshBufferAllocator::AllocVertexBuffer(RHICmdList, Stride, NumElements)
```

<a id="sym-1325869"></a>

## FPooledDynamicMeshBufferAllocator::ReleaseVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 320 · function

```
void FPooledDynamicMeshBufferAllocator::ReleaseVertexBuffer(FBufferRHIRef & VertexBufferRHI)
```

AST · строки 320–331

```
322 Если (IsValidRef(VertexBufferRHI))
324   Если (VertexBufferRHI->GetSize() <= FGlobalDynamicMeshVertexPolicy().GetPoolBucketSize(FGlobalDynamicMeshVertexPolicy::NumPoolBuckets - 1))
326     Вызывает GDynamicMeshVertexPool.ReleasePooledResource(MoveTemp(VertexBufferRHI))
329   Записывает в VertexBufferRHI значение nullptr
```

<a id="sym-1325870"></a>

## FPooledDynamicMeshIndexBuffer::FPooledDynamicMeshIndexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 342 · function

```
FPooledDynamicMeshIndexBuffer::FPooledDynamicMeshIndexBuffer(FDynamicMeshBufferAllocator & InDynamicMeshBufferAllocator)
```

AST · строки 342–345

```
343 Инициализирует — : DynamicMeshBufferAllocator(InDynamicMeshBufferAllocator)
344 Пустое тело функции.
```

<a id="sym-1325871"></a>

## FPooledDynamicMeshIndexBuffer::InitRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 348 · function

```
void FPooledDynamicMeshIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 348–368

```
350 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPooledDynamicMeshIndexBuffer::InitRHI)
352 Записывает в IndexBufferRHI значение DynamicMeshBufferAllocator.AllocIndexBuffer(RHICmdList, Indices.Num())
355 Объявляет — void* Buffer;
357 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHILockBuffer)
358 Записывает в Buffer значение RHICmdList.LockBuffer(IndexBufferRHI,0,Indices.Num() * sizeof(DynamicMeshIndexType),RLM_WriteOnly)
361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Memcpy)
362 Вызывает FMemory::Memcpy(Buffer, Indices.GetData(),Indices.Num() * sizeof(DynamicMeshIndexType))
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIUnlockBuffer)
366 Вызывает RHICmdList.UnlockBuffer(IndexBufferRHI)
```

<a id="sym-1325872"></a>

## FPooledDynamicMeshIndexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 370 · function

```
void FPooledDynamicMeshIndexBuffer::ReleaseRHI()
```

AST с фрагментами · строки 370–376

```
372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPooledDynamicMeshIndexBuffer::ReleaseRHI)
374 Вызывает DynamicMeshBufferAllocator.ReleaseIndexBuffer(IndexBufferRHI)
375 Вызывает FIndexBuffer::ReleaseRHI()
```

<a id="sym-1325873"></a>

## FPooledDynamicMeshIndexBuffer::InitPrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 379 · function

```
void FPooledDynamicMeshIndexBuffer::InitPrimitiveResource(FRHICommandListBase & RHICmdList)
```

Передаёт управление InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает InitResource(RHICmdList)
```

<a id="sym-1325874"></a>

## FPooledDynamicMeshIndexBuffer::ReleasePrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 383 · function

```
void FPooledDynamicMeshIndexBuffer::ReleasePrimitiveResource()
```

AST · строки 383–387

```
385 Вызывает ReleaseResource()
386 Операция — delete this
```

<a id="sym-1325875"></a>

## FPooledDynamicMeshVertexBuffer::FPooledDynamicMeshVertexBuffer

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 409 · function

```
FPooledDynamicMeshVertexBuffer::FPooledDynamicMeshVertexBuffer(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumTexCoords,uint32 InLightmapCoordinateIndex,bool InUse16bitTexCoord,FDynamicMeshBufferAllocator & InDynamicMeshBufferAllocator)
```

AST · строки 409–418

```
410 Инициализирует — : NumTexCoords(InNumTexCoords) , LightmapCoordinateIndex(InLightmapCoordinateIndex) , Use16bitTexCoord(InUse16bitTexCoord) , FeatureLevel(InFeatureLevel) , DynamicMeshBufferAllocator(InDynamicMeshBufferAllocator)
416 Вызывает check(NumTexCoords > 0 && NumTexCoords <= MAX_STATIC_TEXCOORDS)
417 Вызывает check(LightmapCoordinateIndex < NumTexCoords)
```

<a id="sym-1325876"></a>

## FPooledDynamicMeshVertexBuffer::InitRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 421 · function

```
void FPooledDynamicMeshVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 421–503

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPooledDynamicMeshVertexBuffer::InitRHI)
425 Объявляет — uint32 TextureStride = sizeof(FVector2f);
426 Объявляет — EPixelFormat TextureFormat = PF_G32R32F;
428 Если (Use16bitTexCoord)
430   Записывает в TextureStride значение sizeof(FVector2DHalf)
431   Записывает в TextureFormat значение PF_G16R16F
434 Записывает в PositionBuffer.VertexBufferRHI значение DynamicMeshBufferAllocator.AllocVertexBuffer(RHICmdList, sizeof(FVector3f), Vertices.Num())
435 Записывает в TangentBuffer.VertexBufferRHI значение DynamicMeshBufferAllocator.AllocVertexBuffer(RHICmdList, sizeof(FPackedNormal), 2 * Vertices.Num())
436 Записывает в TexCoordBuffer.VertexBufferRHI значение DynamicMeshBufferAllocator.AllocVertexBuffer(RHICmdList, TextureStride, NumTexCoords * Vertices.Num())
437 Записывает в ColorBuffer.VertexBufferRHI значение DynamicMeshBufferAllocator.AllocVertexBuffer(RHICmdList, sizeof(FColor), Vertices.Num())
439 Объявляет — void* TexCoordBufferData = RHICmdList.LockBuffer(TexCoordBuffer.VertexBufferRHI, 0, NumTexCoords * TextureStride * Vertices.Num(), RLM_WriteOnly);
440 Объявляет — FVector2f* TexCoordBufferData32 = !Use16bitTexCoord ? static_cast<FVector2f*>(TexCoordBufferData) : nullptr;
441 Объявляет — FVector2DHalf* TexCoordBufferData16 = Use16bitTexCoord ? static_cast<FVector2DHalf*>(TexCoordBufferData) : nullptr;
444 Объявляет — FVector3f* PositionBufferData = static_cast<FVector3f*>(RHICmdList.LockBuffer(PositionBuffer.VertexBufferRHI, 0, sizeof(FVector3f) * Vertices.Num(), RLM_WriteOnly));
445 Объявляет — FPackedNormal* TangentBufferData = static_cast<FPackedNormal*>(RHICmdList.LockBuffer(TangentBuffer.VertexBufferRHI, 0, 2 * sizeof(FPackedNormal) * Vertices.Num(), RLM_WriteOnly));
446 Объявляет — FColor* ColorBufferData = static_cast<FColor*>(RHICmdList.LockBuffer(ColorBuffer.VertexBufferRHI, 0, sizeof(FColor) * Vertices.Num(), RLM_WriteOnly));
451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyDataToVertexBuffers)
453 Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
455   Записывает в PositionBufferData[i] значение Vertices[i].Position
456   Записывает в TangentBufferData[2 * i + 0] значение Vertices[i].TangentX
457   Записывает в TangentBufferData[2 * i + 1] значение Vertices[i].TangentZ
458   Записывает в ColorBufferData[i] значение Vertices[i].Color
460   Цикл — for (uint32 j = 0; j < NumTexCoords; j++)
462     Если (Use16bitTexCoord)
464       Записывает в TexCoordBufferData16[NumTexCoords * i + j] значение FVector2DHalf(Vertices[i].TextureCoordinate[j])
466     Иначе
468       Записывает в TexCoordBufferData32[NumTexCoords * i + j] значение Vertices[i].TextureCoordinate[j]
474 Вызывает RHICmdList.UnlockBuffer(PositionBuffer.VertexBufferRHI)
475 Вызывает RHICmdList.UnlockBuffer(TangentBuffer.VertexBufferRHI)
476 Вызывает RHICmdList.UnlockBuffer(TexCoordBuffer.VertexBufferRHI)
477 Вызывает RHICmdList.UnlockBuffer(ColorBuffer.VertexBufferRHI)
479 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
481   Записывает в TangentBufferSRV значение RHICmdList.CreateShaderResourceView( TangentBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8_SNORM))
486   Записывает в TexCoordBufferSRV значение RHICmdList.CreateShaderResourceView( TexCoordBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(TextureFormat))
491   Записывает в ColorBufferSRV значение RHICmdList.CreateShaderResourceView( ColorBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
497   Записывает в PositionBufferSRV значение RHICmdList.CreateShaderResourceView( PositionBuffer.VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-1325877"></a>

## FPooledDynamicMeshVertexBuffer::InitResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 505 · function

```
void FPooledDynamicMeshVertexBuffer::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 505–512

```
507 Вызывает FRenderResource::InitResource(RHICmdList)
508 Вызывает PositionBuffer.InitResource(RHICmdList)
509 Вызывает TangentBuffer.InitResource(RHICmdList)
510 Вызывает TexCoordBuffer.InitResource(RHICmdList)
511 Вызывает ColorBuffer.InitResource(RHICmdList)
```

<a id="sym-1325878"></a>

## FPooledDynamicMeshVertexBuffer::ReleaseResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 514 · function

```
void FPooledDynamicMeshVertexBuffer::ReleaseResource()
```

AST · строки 514–521

```
516 Вызывает FRenderResource::ReleaseResource()
517 Вызывает PositionBuffer.ReleaseResource()
518 Вызывает TangentBuffer.ReleaseResource()
519 Вызывает TexCoordBuffer.ReleaseResource()
520 Вызывает ColorBuffer.ReleaseResource()
```

<a id="sym-1325879"></a>

## FPooledDynamicMeshVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 523 · function

```
void FPooledDynamicMeshVertexBuffer::ReleaseRHI()
```

AST · строки 523–529

```
525 Вызывает DynamicMeshBufferAllocator.ReleaseVertexBuffer(PositionBuffer.VertexBufferRHI)
526 Вызывает DynamicMeshBufferAllocator.ReleaseVertexBuffer(TangentBuffer.VertexBufferRHI)
527 Вызывает DynamicMeshBufferAllocator.ReleaseVertexBuffer(TexCoordBuffer.VertexBufferRHI)
528 Вызывает DynamicMeshBufferAllocator.ReleaseVertexBuffer(ColorBuffer.VertexBufferRHI)
```

<a id="sym-1325880"></a>

## FPooledDynamicMeshVertexBuffer::InitPrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 532 · function

```
void FPooledDynamicMeshVertexBuffer::InitPrimitiveResource(FRHICommandListBase & RHICmdList)
```

Передаёт управление InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает InitResource(RHICmdList)
```

<a id="sym-1325881"></a>

## FPooledDynamicMeshVertexBuffer::ReleasePrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 537 · function

```
void FPooledDynamicMeshVertexBuffer::ReleasePrimitiveResource()
```

AST · строки 537–541

```
539 Вызывает ReleaseResource()
540 Операция — delete this
```

<a id="sym-1325882"></a>

## FPooledDynamicMeshVertexBuffer::GetNumTexCoords

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 543 · function

```
const uint32 FPooledDynamicMeshVertexBuffer::GetNumTexCoords() const
```

AST · строки 543–546

```
545 Возвращает NumTexCoords
```

<a id="sym-1325883"></a>

## FPooledDynamicMeshVertexBuffer::GetLightmapCoordinateIndex

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 548 · function

```
const uint32 FPooledDynamicMeshVertexBuffer::GetLightmapCoordinateIndex() const
```

AST · строки 548–551

```
550 Возвращает LightmapCoordinateIndex
```

<a id="sym-1325884"></a>

## FPooledDynamicMeshVertexBuffer::GetUse16bitTexCoords

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 553 · function

```
const bool FPooledDynamicMeshVertexBuffer::GetUse16bitTexCoords() const
```

AST · строки 553–556

```
555 Возвращает Use16bitTexCoord
```

<a id="sym-1325885"></a>

## FPooledDynamicMeshVertexFactory::FPooledDynamicMeshVertexFactory

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 571 · function

```
FPooledDynamicMeshVertexFactory::FPooledDynamicMeshVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,const FPooledDynamicMeshVertexBuffer * InVertexBuffer)
```

AST · строки 571–571

```
571 Инициализирует — : FLocalVertexFactory(InFeatureLevel, "FPooledDynamicMeshVertexFactory"), VertexBuffer(InVertexBuffer)
571 Пустое тело функции.
```

<a id="sym-1325886"></a>

## FPooledDynamicMeshVertexFactory::InitResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 573 · function

```
void FPooledDynamicMeshVertexFactory::InitResource(FRHICommandListBase & RHICmdList)
```

AST · строки 573–647

```
575 Объявляет — FLocalVertexFactory* VertexFactory = this;
576 Объявляет — const FPooledDynamicMeshVertexBuffer* PooledVertexBuffer = VertexBuffer;
578 Объявляет — FDataType LocalData;
579 Записывает в LocalData.PositionComponent значение FVertexStreamComponent( &PooledVertexBuffer->PositionBuffer, 0, sizeof(FVector3f), VET_Float3 )
586 Записывает в LocalData.NumTexCoords значение PooledVertexBuffer->GetNumTexCoords()
588 Записывает в LocalData.LightMapCoordinateIndex значение PooledVertexBuffer->GetLightmapCoordinateIndex()
589 Записывает в LocalData.TangentsSRV значение PooledVertexBuffer->TangentBufferSRV
590 Записывает в LocalData.TextureCoordinatesSRV значение PooledVertexBuffer->TexCoordBufferSRV
591 Записывает в LocalData.ColorComponentsSRV значение PooledVertexBuffer->ColorBufferSRV
592 Записывает в LocalData.PositionComponentSRV значение PooledVertexBuffer->PositionBufferSRV
596 Объявляет — EVertexElementType UVDoubleWideVertexElementType = VET_None;
597 Объявляет — EVertexElementType UVVertexElementType = VET_None;
598 Объявляет — uint32 UVSizeInBytes = 0;
599 Если (PooledVertexBuffer->GetUse16bitTexCoords())
601   Записывает в UVSizeInBytes значение sizeof(FVector2DHalf)
602   Записывает в UVDoubleWideVertexElementType значение VET_Half4
603   Записывает в UVVertexElementType значение VET_Half2
605 Иначе
607   Записывает в UVSizeInBytes значение sizeof(FVector2f)
608   Записывает в UVDoubleWideVertexElementType значение VET_Float4
609   Записывает в UVVertexElementType значение VET_Float2
612 Объявляет — int32 UVIndex;
613 Объявляет — uint32 UvStride = UVSizeInBytes * PooledVertexBuffer->GetNumTexCoords();
614 Цикл — for (UVIndex = 0; UVIndex < (int32)PooledVertexBuffer->GetNumTexCoords() - 1; UVIndex += 2)
616   Вызывает LocalData.TextureCoordinates.Add ( FVertexStreamComponent( &PooledVertexBuffer->TexCoordBuffer, UVSizeInBytes * UVIndex, UvStride, UVDoubleWideVertexElementType, EVertexStreamUsage::ManualFetch ) )
629 Если (UVIndex < (int32)PooledVertexBuffer->GetNumTexCoords())
631   Вызывает LocalData.TextureCoordinates.Add(FVertexStreamComponent( &PooledVertexBuffer->TexCoordBuffer, UVSizeInBytes * UVIndex, UvStride, UVVertexElementType, EVertexStreamUsage::ManualFetch ))
640 Записывает в LocalData.TangentBasisComponents[0] значение FVertexStreamComponent(&PooledVertexBuffer->TangentBuffer, 0, 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
641 Записывает в LocalData.TangentBasisComponents[1] значение FVertexStreamComponent(&PooledVertexBuffer->TangentBuffer, sizeof(FPackedNormal), 2 * sizeof(FPackedNormal), VET_PackedNormal, EVertexStreamUsage::ManualFetch)
642 Записывает в LocalData.ColorComponent значение FVertexStreamComponent(&PooledVertexBuffer->ColorBuffer, 0, sizeof(FColor), VET_Color, EVertexStreamUsage::ManualFetch)
644 Вызывает VertexFactory->SetData(RHICmdList, LocalData)
646 Вызывает FLocalVertexFactory::InitResource(RHICmdList)
```

<a id="sym-1325887"></a>

## FPooledDynamicMeshVertexFactory::InitPrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 650 · function

```
void FPooledDynamicMeshVertexFactory::InitPrimitiveResource(FRHICommandListBase & RHICmdList)
```

Передаёт управление InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает InitResource(RHICmdList)
```

<a id="sym-1325888"></a>

## FPooledDynamicMeshVertexFactory::ReleasePrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 655 · function

```
void FPooledDynamicMeshVertexFactory::ReleasePrimitiveResource()
```

AST · строки 655–659

```
657 Вызывает ReleaseResource()
658 Операция — delete this
```

<a id="sym-1325889"></a>

## FDynamicMeshPrimitiveUniformBuffer::InitPrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 672 · function

```
void FDynamicMeshPrimitiveUniformBuffer::InitPrimitiveResource(FRHICommandListBase & RHICmdList)
```

Передаёт управление InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает InitResource(RHICmdList)
```

<a id="sym-1325890"></a>

## FDynamicMeshPrimitiveUniformBuffer::ReleasePrimitiveResource

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 676 · function

```
void FDynamicMeshPrimitiveUniformBuffer::ReleasePrimitiveResource()
```

AST · строки 676–680

```
678 Вызывает ReleaseResource()
679 Операция — delete this
```

<a id="sym-1325891"></a>

## FDynamicMeshBuilder::FDynamicMeshBuilder

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 683 · function

```
FDynamicMeshBuilder::FDynamicMeshBuilder(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumTexCoords,uint32 InLightmapCoordinateIndex,bool InUse16bitTexCoord,FDynamicMeshBufferAllocator * InDynamicMeshBufferAllocator)
```

AST · строки 683–695

```
684 Инициализирует — : FeatureLevel(InFeatureLevel)
686 Записывает в OneFrameResources значение nullptr
688 Если (InDynamicMeshBufferAllocator == nullptr)
690   Записывает в InDynamicMeshBufferAllocator значение &DefaultDynamicMeshBufferAllocator
693 Записывает в VertexBuffer значение new FPooledDynamicMeshVertexBuffer(InFeatureLevel, InNumTexCoords, InLightmapCoordinateIndex, InUse16bitTexCoord, *InDynamicMeshBufferAllocator)
694 Записывает в IndexBuffer значение new FPooledDynamicMeshIndexBuffer(*InDynamicMeshBufferAllocator)
```

<a id="sym-1325892"></a>

## FDynamicMeshBuilder::~FDynamicMeshBuilder

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 697 · function

```
FDynamicMeshBuilder::~FDynamicMeshBuilder()
```

AST · строки 697–704

```
702 Операция — delete VertexBuffer
703 Операция — delete IndexBuffer
```

<a id="sym-1325893"></a>

## FDynamicMeshBuilder::AddVertex

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 706 · function

```
int32 FDynamicMeshBuilder::AddVertex(const FVector3f & InPosition,const FVector2f & InTextureCoordinate,const FVector3f & InTangentX,const FVector3f & InTangentY,const FVector3f & InTangentZ,const FColor & InColor)
```

AST · строки 706–725

```
715 Объявляет — int32 VertexIndex = VertexBuffer->Vertices.Num();
716 Объявляет — FDynamicMeshVertex* Vertex = new(VertexBuffer->Vertices) FDynamicMeshVertex;
717 Записывает в Vertex->Position значение InPosition
718 Записывает в Vertex->TextureCoordinate[0] значение InTextureCoordinate
719 Записывает в Vertex->TangentX значение InTangentX
720 Записывает в Vertex->TangentZ значение InTangentZ
721 Записывает в Vertex->TangentZ.Vector.W значение GetBasisDeterminantSignByte( InTangentX, InTangentY, InTangentZ )
722 Записывает в Vertex->Color значение InColor
724 Возвращает VertexIndex
```

<a id="sym-1325894"></a>

## FDynamicMeshBuilder::AddVertex

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 728 · function

```
int32 FDynamicMeshBuilder::AddVertex(const FDynamicMeshVertex & InVertex)
```

AST · строки 728–734

```
730 Объявляет — int32 VertexIndex = VertexBuffer->Vertices.Num();
731 Объявляет — FDynamicMeshVertex* Vertex = new(VertexBuffer->Vertices) FDynamicMeshVertex(InVertex);
733 Возвращает VertexIndex
```

<a id="sym-1325895"></a>

## FDynamicMeshBuilder::AddTriangle

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 737 · function

```
void FDynamicMeshBuilder::AddTriangle(int32 V0,int32 V1,int32 V2)
```

AST · строки 737–742

```
739 Вызывает IndexBuffer->Indices.Add(static_cast<DynamicMeshIndexType>(V0))
740 Вызывает IndexBuffer->Indices.Add(static_cast<DynamicMeshIndexType>(V1))
741 Вызывает IndexBuffer->Indices.Add(static_cast<DynamicMeshIndexType>(V2))
```

<a id="sym-1325896"></a>

## FDynamicMeshBuilder::AddVertices

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 745 · function

```
int32 FDynamicMeshBuilder::AddVertices(const TArray<FDynamicMeshVertex> & InVertices)
```

AST · строки 745–750

```
747 Объявляет — int32 StartIndex = VertexBuffer->Vertices.Num();
748 Вызывает VertexBuffer->Vertices.Append(InVertices)
749 Возвращает StartIndex
```

<a id="sym-1325897"></a>

## FDynamicMeshBuilder::AddTriangles

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 753 · function

```
void FDynamicMeshBuilder::AddTriangles(const TArray<uint32> & InIndices)
```

AST · строки 753–767

```
755 Если (IndexBuffer->Indices.GetTypeSize() == InIndices.GetTypeSize())
757   Вызывает IndexBuffer->Indices.Append(InIndices)
759 Иначе
761   Вызывает IndexBuffer->Indices.Reserve(IndexBuffer->Indices.Num() + InIndices.Num())
762   Перебор — for (int32 Index : InIndices)
764     Вызывает IndexBuffer->Indices.Add(static_cast<DynamicMeshIndexType>(Index))
```

<a id="sym-1325898"></a>

## FDynamicMeshBuilder::ReserveVertices

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 770 · function

```
void FDynamicMeshBuilder::ReserveVertices(int32 InNumVertices)
```

Передаёт управление VertexBuffer->Vertices.Reserve с аргументами InNumVertices. Сам вызов записан как отдельная инструкция.

AST · строки 770–773

```
772 Вызывает VertexBuffer->Vertices.Reserve(InNumVertices)
```

<a id="sym-1325899"></a>

## FDynamicMeshBuilder::ReserveTriangles

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 776 · function

```
void FDynamicMeshBuilder::ReserveTriangles(int32 InNumTriangles)
```

Передаёт управление IndexBuffer->Indices.Reserve с аргументами 3 * InNumTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает IndexBuffer->Indices.Reserve(3 * InNumTriangles)
```

<a id="sym-1325900"></a>

## FMeshBuilderOneFrameResources::~FMeshBuilderOneFrameResources

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 781 · function

```
FMeshBuilderOneFrameResources::~FMeshBuilderOneFrameResources()
```

AST · строки 781–809

```
783 Если (VertexBuffer)
785   Вызывает VertexBuffer->ReleaseResource()
786   Операция — delete VertexBuffer
789 Если (IndexBuffer)
791   Если (IndexBuffer->Indices.Num())
793     Вызывает IndexBuffer->ReleaseResource()
795   Операция — delete IndexBuffer
798 Если (VertexFactory)
800   Вызывает VertexFactory->ReleaseResource()
801   Операция — delete VertexFactory
804 Если (PrimitiveUniformBuffer)
806   Вызывает PrimitiveUniformBuffer->ReleaseResource()
807   Операция — delete PrimitiveUniformBuffer
```

<a id="sym-1325901"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 811 · function

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,int32 ViewIndex,FMeshElementCollector & Collector)
```

Передаёт управление GetMesh с аргументами LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, bDisableBackfaceCulling, bReceivesDecals, true, ViewIndex, Collector, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает GetMesh(LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, bDisableBackfaceCulling, bReceivesDecals, true, ViewIndex, Collector, NULL)
```

<a id="sym-1325902"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 816 · function

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,bool bUseSelectionOutline,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 816–819

```
818 Вызывает GetMesh(LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, bDisableBackfaceCulling, bReceivesDecals, true, ViewIndex, Collector, HitProxy != nullptr ? HitProxy->Id : FHitProxyId())
```

<a id="sym-1325903"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 821 · function

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,bool bUseSelectionOutline,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId)
```

AST · строки 821–828

```
823 Объявляет — FDynamicMeshBuilderSettings Settings;
824 Записывает в Settings.bDisableBackfaceCulling значение bDisableBackfaceCulling
825 Записывает в Settings.bReceivesDecals значение bReceivesDecals
826 Записывает в Settings.bUseSelectionOutline значение bUseSelectionOutline
827 Вызывает GetMesh(LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, Settings, nullptr, ViewIndex, Collector, HitProxyId)
```

<a id="sym-1325904"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 830 · function

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,const FDynamicMeshBuilderSettings & Settings,FDynamicMeshDrawOffset const * const DrawOffset,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId)
```

Передаёт управление GetMesh с аргументами LocalToWorld, LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, Settings, DrawOffset, ViewIndex, Collector, HitProxyId. Сам вызов записан как отдельная инструкция.

AST · строки 830–841

```
840 Вызывает GetMesh(LocalToWorld, LocalToWorld, MaterialRenderProxy, DepthPriorityGroup, Settings, DrawOffset, ViewIndex, Collector, HitProxyId)
```

<a id="sym-1325905"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 843 · function

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,const FDynamicMeshBuilderSettings & Settings,FDynamicMeshDrawOffset const * const DrawOffset,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId)
```

AST с фрагментами · строки 843–934

```
854 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicMeshBuilder::GetMesh)
856 Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
859 Если ((VertexBuffer && VertexBuffer->Vertices.Num() > 0) || (DrawOffset != nullptr))
861   Если (VertexBuffer || IndexBuffer)
863     Вызывает check(VertexBuffer || IndexBuffer)
865     Записывает в OneFrameResources значение &Collector.AllocateOneFrameResource<FMeshBuilderOneFrameResources>()
867     Записывает в OneFrameResources->VertexBuffer значение VertexBuffer
868     Записывает в OneFrameResources->IndexBuffer значение IndexBuffer
870     Если (OneFrameResources->VertexBuffer)
872       Вызывает OneFrameResources->VertexBuffer->InitResource(RHICmdList)
874     Если (OneFrameResources->IndexBuffer && IndexBuffer->Indices.Num())
876       Вызывает OneFrameResources->IndexBuffer->InitResource(RHICmdList)
878     Записывает в OneFrameResources->VertexFactory значение new FPooledDynamicMeshVertexFactory(FeatureLevel, VertexBuffer)
879     Вызывает OneFrameResources->VertexFactory->InitResource(RHICmdList)
882     Записывает в OneFrameResources->PrimitiveUniformBuffer значение new FDynamicMeshPrimitiveUniformBuffer()
883     Объявляет — FPrimitiveUniformShaderParameters PrimitiveParams = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(LocalToWorld) .PreviousLocalToWorld(PreviousLocalToWorld) .ActorWorldPosition(LocalToWorld.GetOrigin()) .WorldBounds(FBoxSphereBounds(EForceInit::ForceInit)) .LocalBounds(FBoxSphereBounds(EForceInit::ForceInit)) .ReceivesDecals(Settings.bReceivesDecals) .OutputVelocity(true) .IsFirstPerson(Settings.bIsFirstPerson) .Build();
896     Вызывает OneFrameResources->PrimitiveUniformBuffer->SetContents(RHICmdList, PrimitiveParams)
898     Вызывает OneFrameResources->PrimitiveUniformBuffer->InitResource(RHICmdList)
902     Записывает в VertexBuffer значение nullptr
903     Записывает в IndexBuffer значение nullptr
906   Объявляет — const bool bHasValidIndexBuffer = OneFrameResources->IndexBuffer && OneFrameResources->IndexBuffer->Indices.Num();
907   Объявляет — const bool bHasValidVertexBuffer = OneFrameResources->VertexBuffer && OneFrameResources->VertexBuffer->Vertices.Num();
909   Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
910   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
911   Записывает в BatchElement.IndexBuffer значение bHasValidIndexBuffer ? OneFrameResources->IndexBuffer : nullptr
912   Записывает в Mesh.VertexFactory значение OneFrameResources->VertexFactory
913   Записывает в Mesh.MaterialRenderProxy значение MaterialRenderProxy
914   Записывает в BatchElement.PrimitiveUniformBufferResource значение OneFrameResources->PrimitiveUniformBuffer
916   Записывает в Mesh.CastShadow значение Settings.CastShadow
917   Записывает в Mesh.bWireframe значение Settings.bWireframe
918   Записывает в Mesh.bCanApplyViewModeOverrides значение Settings.bCanApplyViewModeOverrides
919   Записывает в Mesh.bUseWireframeSelectionColoring значение Settings.bUseWireframeSelectionColoring
920   Записывает в Mesh.ReverseCulling значение LocalToWorld.Determinant() < 0.0f ? true : false
921   Записывает в Mesh.bDisableBackfaceCulling значение Settings.bDisableBackfaceCulling
922   Записывает в Mesh.Type значение PT_TriangleList
923   Записывает в Mesh.DepthPriorityGroup значение DepthPriorityGroup
924   Записывает в Mesh.bUseSelectionOutline значение Settings.bUseSelectionOutline
925   Записывает в Mesh.BatchHitProxyId значение HitProxyId
927   Записывает в BatchElement.FirstIndex значение DrawOffset ? DrawOffset->FirstIndex : 0
928   Записывает в BatchElement.NumPrimitives значение DrawOffset ? DrawOffset->NumPrimitives : (bHasValidIndexBuffer ? (OneFrameResources->IndexBuffer->Indices.Num() / 3) : (bHasValidVertexBuffer ? OneFrameResources->VertexBuffer->Vertices.Num() / 3 : 0))
929   Записывает в BatchElement.MinVertexIndex значение DrawOffset ? DrawOffset->MinVertexIndex : 0
930   Записывает в BatchElement.MaxVertexIndex значение DrawOffset ? DrawOffset->MaxVertexIndex : (bHasValidVertexBuffer ? OneFrameResources->VertexBuffer->Vertices.Num() - 1 : 0)
932   Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-1325906"></a>

## FDynamicMeshBuilder::GetMeshElement

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 936 · function

```
void FDynamicMeshBuilder::GetMeshElement(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,int32 ViewIndex,FMeshBuilderOneFrameResources & OneFrameResource,FMeshBatch & Mesh)
```

AST · строки 936–949

```
938 Объявляет — FPrimitiveUniformShaderParameters PrimitiveParams = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(LocalToWorld) .ActorWorldPosition(LocalToWorld.GetOrigin()) .WorldBounds(FBoxSphereBounds(EForceInit::ForceInit)) .LocalBounds(FBoxSphereBounds(EForceInit::ForceInit)) .ReceivesDecals(bReceivesDecals) .OutputVelocity(true) .Build();
948 Вызывает GetMeshElement(PrimitiveParams, MaterialRenderProxy, DepthPriorityGroup, bDisableBackfaceCulling, ViewIndex, OneFrameResource, Mesh)
```

<a id="sym-1325907"></a>

## FDynamicMeshBuilder::GetMeshElement

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 951 · function

```
void FDynamicMeshBuilder::GetMeshElement(const FPrimitiveUniformShaderParameters & PrimitiveParams,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshBuilderOneFrameResources & OneFrameResource,FMeshBatch & Mesh)
```

AST с фрагментами · строки 951–1010

```
953 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicMeshBuilder::GetMeshElement)
955 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
958 Если (VertexBuffer->Vertices.Num() > 0)
960   Если (VertexBuffer || IndexBuffer)
962     Записывает в OneFrameResource.VertexBuffer значение VertexBuffer
963     Записывает в OneFrameResource.IndexBuffer значение IndexBuffer
965     Если (OneFrameResource.VertexBuffer)
967       Вызывает OneFrameResource.VertexBuffer->InitResource(RHICmdList)
969     Если (OneFrameResource.IndexBuffer && IndexBuffer->Indices.Num())
971       Вызывает OneFrameResource.IndexBuffer->InitResource(RHICmdList)
974     Записывает в OneFrameResource.VertexFactory значение new FPooledDynamicMeshVertexFactory(FeatureLevel, VertexBuffer)
975     Вызывает OneFrameResource.VertexFactory->InitResource(RHICmdList)
978     Записывает в OneFrameResource.PrimitiveUniformBuffer значение new FDynamicMeshPrimitiveUniformBuffer()
980     Вызывает OneFrameResource.PrimitiveUniformBuffer->SetContents(RHICmdList, PrimitiveParams)
982     Вызывает OneFrameResource.PrimitiveUniformBuffer->InitResource(RHICmdList)
986     Записывает в VertexBuffer значение nullptr
987     Записывает в IndexBuffer значение nullptr
990   Объявляет — const bool bHasValidIndexBuffer = OneFrameResource.IndexBuffer && OneFrameResource.IndexBuffer->Indices.Num();
991   Объявляет — const bool bHasValidVertexBuffer = OneFrameResource.VertexBuffer && OneFrameResource.VertexBuffer->Vertices.Num();
993   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
994   Записывает в BatchElement.IndexBuffer значение bHasValidIndexBuffer ? OneFrameResource.IndexBuffer : nullptr
995   Записывает в Mesh.VertexFactory значение OneFrameResource.VertexFactory
996   Записывает в Mesh.MaterialRenderProxy значение MaterialRenderProxy
997   Записывает в BatchElement.PrimitiveUniformBufferResource значение OneFrameResource.PrimitiveUniformBuffer
999   Записывает в BatchElement.FirstIndex значение 0
1000   Записывает в BatchElement.NumPrimitives значение bHasValidIndexBuffer ? (OneFrameResource.IndexBuffer->Indices.Num() / 3) : (bHasValidVertexBuffer ? OneFrameResource.VertexBuffer->Vertices.Num() / 3 : 0)
1001   Записывает в BatchElement.MinVertexIndex значение 0
1002   Записывает в BatchElement.MaxVertexIndex значение bHasValidVertexBuffer ? OneFrameResource.VertexBuffer->Vertices.Num() - 1 : 0
1003   Записывает в Mesh.ReverseCulling значение PrimitiveParams.LocalToRelativeWorld.Determinant() < 0.0f ? true : false
1004   Записывает в Mesh.bDisableBackfaceCulling значение bDisableBackfaceCulling
1005   Записывает в Mesh.Type значение PT_TriangleList
1006   Записывает в Mesh.DepthPriorityGroup значение DepthPriorityGroup
1007   Записывает в Mesh.bUseSelectionOutline значение false
1008   Записывает в Mesh.BatchHitProxyId значение FHitProxyId()
```

<a id="sym-1325908"></a>

## FDynamicMeshBuilder::Draw

Source/Runtime/Engine/Private/DynamicMeshBuilder.cpp, строка 1012 · function

```
void FDynamicMeshBuilder::Draw(FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,const FHitProxyId HitProxyId)
```

AST с фрагментами · строки 1012–1078

```
1014 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicMeshBuilder::Draw)
1017 Если (VertexBuffer->Vertices.Num() > 0 && IndexBuffer->Indices.Num() > 0)
1020   Вызывает PDI->RegisterDynamicResource(VertexBuffer)
1022   Если (IndexBuffer && IndexBuffer->Indices.Num())
1024     Вызывает PDI->RegisterDynamicResource(IndexBuffer)
1028   Объявляет — FPooledDynamicMeshVertexFactory* VertexFactory = new FPooledDynamicMeshVertexFactory(FeatureLevel, VertexBuffer);
1029   Вызывает PDI->RegisterDynamicResource(VertexFactory)
1032   Объявляет — FDynamicMeshPrimitiveUniformBuffer* PrimitiveUniformBuffer = new FDynamicMeshPrimitiveUniformBuffer();
1033   Объявляет — FPrimitiveUniformShaderParameters PrimitiveParams = FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(LocalToWorld) .ActorWorldPosition(LocalToWorld.GetOrigin()) .WorldBounds(FBoxSphereBounds(EForceInit::ForceInit)) .LocalBounds(FBoxSphereBounds(EForceInit::ForceInit)) .ReceivesDecals(bReceivesDecals) .OutputVelocity(true) .Build();
1043   Если (IsInGameThread())
1045     Вызывает BeginSetUniformBufferContents(*PrimitiveUniformBuffer, PrimitiveParams)
1047   Иначе
1049     Вызывает PrimitiveUniformBuffer->SetContents(FRHICommandListImmediate::Get(), PrimitiveParams)
1051   Вызывает PDI->RegisterDynamicResource(PrimitiveUniformBuffer)
1053   Объявляет — const bool HasValidIndexBuffer = IndexBuffer && IndexBuffer->Indices.Num();
1055   Объявляет — FMeshBatch Mesh;
1056   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
1057   Записывает в BatchElement.IndexBuffer значение HasValidIndexBuffer ? IndexBuffer : nullptr
1058   Записывает в Mesh.VertexFactory значение VertexFactory
1059   Записывает в Mesh.MaterialRenderProxy значение MaterialRenderProxy
1060   Записывает в BatchElement.PrimitiveUniformBufferResource значение PrimitiveUniformBuffer
1062   Записывает в BatchElement.FirstIndex значение 0
1063   Записывает в BatchElement.NumPrimitives значение HasValidIndexBuffer ? (IndexBuffer->Indices.Num() / 3) : (VertexBuffer->Vertices.Num() / 3)
1064   Записывает в BatchElement.MinVertexIndex значение 0
1065   Записывает в BatchElement.MaxVertexIndex значение VertexBuffer->Vertices.Num() - 1
1066   Записывает в Mesh.ReverseCulling значение LocalToWorld.Determinant() < 0.0f ? true : false
1067   Записывает в Mesh.bDisableBackfaceCulling значение bDisableBackfaceCulling
1068   Записывает в Mesh.Type значение PT_TriangleList
1069   Записывает в Mesh.DepthPriorityGroup значение DepthPriorityGroup
1070   Записывает в Mesh.BatchHitProxyId значение HitProxyId
1071   Вызывает PDI->DrawMesh(Mesh)
1075   Записывает в VertexBuffer значение nullptr
1076   Записывает в IndexBuffer значение nullptr
```

<a id="sym-1325909"></a>

## GetPrimaryDynamicResolutionSettings

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 117 · function

```
DynamicRenderScaling::FHeuristicSettings GetPrimaryDynamicResolutionSettings()
```

AST · строки 117–130

```
119 Объявляет — DynamicRenderScaling::FHeuristicSettings BudgetSetting;
120 Записывает в BudgetSetting.Model значение DynamicRenderScaling::EHeuristicModel::Quadratic
121 Записывает в BudgetSetting.MinResolutionFraction значение DynamicRenderScaling::GetPercentageCVarToFraction(CVarDynamicResMinSP)
122 Записывает в BudgetSetting.MaxResolutionFraction значение DynamicRenderScaling::GetPercentageCVarToFraction(CVarDynamicResMaxSP)
123 Записывает в BudgetSetting.ThrottlingMaxResolutionFraction значение DynamicRenderScaling::GetPercentageCVarToFraction(CVarDynamicResThrottlingMaxSP)
124 Записывает в BudgetSetting.UpperBoundQuantization значение CVarUpperBoundQuantization.GetValueOnAnyThread()
125 Записывает в BudgetSetting.BudgetMs значение CVarFrameTimeBudget.GetValueOnAnyThread() * (1.0f - DynamicRenderScaling::GetPercentageCVarToFraction(CVarOverBudgetGPUHeadRoomPercentage))
126 Записывает в BudgetSetting.ChangeThreshold значение DynamicRenderScaling::GetPercentageCVarToFraction(CVarChangeThreshold)
127 Записывает в BudgetSetting.TargetedHeadRoom значение DynamicRenderScaling::GetPercentageCVarToFraction(CVarTargetedGPUHeadRoomPercentage)
128 Записывает в BudgetSetting.IncreaseAmortizationFactor значение CVarIncreaseAmortizationFactor.GetValueOnAnyThread()
129 Возвращает BudgetSetting
```

<a id="sym-1325910"></a>

## TimeStampQueryResultToMilliSeconds

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 135 · function

```
float TimeStampQueryResultToMilliSeconds(uint64 TimestampResult)
```

AST · строки 135–138

```
137 Возвращает float(TimestampResult) / 1000.0f
```

<a id="sym-1325911"></a>

## FDynamicResolutionHeuristicProxy::FDynamicResolutionHeuristicProxy

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 141 · function

```
FDynamicResolutionHeuristicProxy::FDynamicResolutionHeuristicProxy()
```

AST · строки 141–145

```
143 Вызывает check(IsInGameThread())
144 Вызывает ResetInternal()
```

<a id="sym-1325912"></a>

## FDynamicResolutionHeuristicProxy::~FDynamicResolutionHeuristicProxy

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 147 · function

```
FDynamicResolutionHeuristicProxy::~FDynamicResolutionHeuristicProxy()
```

AST · строки 147–150

```
149 Вызывает check(IsInRenderingThread())
```

<a id="sym-1325913"></a>

## FDynamicResolutionHeuristicProxy::Reset_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 152 · function

```
void FDynamicResolutionHeuristicProxy::Reset_RenderThread()
```

AST · строки 152–156

```
154 Вызывает check(IsInRenderingThread())
155 Вызывает ResetInternal()
```

<a id="sym-1325914"></a>

## FDynamicResolutionHeuristicProxy::ResetInternal

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 158 · function

```
void FDynamicResolutionHeuristicProxy::ResetInternal()
```

AST · строки 158–174

```
160 Записывает в PreviousFrameIndex значение -1
161 Записывает в HistorySize значение 0
162 Вызывает BudgetHistorySizes.SetAll(0)
163 Вызывает History.Reset()
165 Записывает в NumberOfFramesSinceScreenPercentageChange значение 0
166 Вызывает CurrentFrameResolutionFractions.SetAll(1.0f)
167 Вызывает CurrentFrameMaxResolutionFractions.SetAll(1.0f)
169 Записывает в TemporalUpscalerMinResolutionFraction значение ISceneViewFamilyScreenPercentage::kMinResolutionFraction
170 Записывает в TemporalUpscalerMaxResolutionFraction значение ISceneViewFamilyScreenPercentage::kMaxResolutionFraction
173 Записывает в IgnoreFrameRemainingCount значение 1
```

<a id="sym-1325915"></a>

## FDynamicResolutionHeuristicProxy::CreateNewPreviousFrameTimings_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 176 · function

```
void FDynamicResolutionHeuristicProxy::CreateNewPreviousFrameTimings_RenderThread(float GameThreadTimeMs,float RenderThreadTimeMs,float TotalFrameGPUBusyTimeMs)
```

AST · строки 176–212

```
178 Вызывает check(IsInRenderingThread())
179 Вызывает check(TotalFrameGPUBusyTimeMs >= 0.0f)
182 Если (IgnoreFrameRemainingCount > 0)
184   Операция — IgnoreFrameRemainingCount--
185   Завершает вызов без значения
188 Вызывает ResizeHistoryIfNeeded()
191 Объявляет — int32 NewHistoryEntryIndex = (PreviousFrameIndex + 1) % History.Num();
192 Объявляет — FrameHistoryEntry& Entry = History[NewHistoryEntryIndex];
193 Записывает в PreviousFrameIndex значение NewHistoryEntryIndex
195 Записывает в Entry значение FrameHistoryEntry()
196 Записывает в Entry.ResolutionFractions значение CurrentFrameResolutionFractions
197 Записывает в Entry.GameThreadTimeMs значение GameThreadTimeMs
198 Записывает в Entry.RenderThreadTimeMs значение RenderThreadTimeMs
199 Записывает в Entry.TotalFrameGPUBusyTimeMs значение TotalFrameGPUBusyTimeMs
201 Записывает в HistorySize значение FMath::Min(HistorySize + 1, History.Num())
203 Объявляет — const DynamicRenderScaling::TMap<uint64>& LatestTimings = DynamicRenderScaling::GetLatestTimings();
205 Записывает в Entry.BudgetTimingMs[GDynamicPrimaryResolutionFraction] значение TotalFrameGPUBusyTimeMs
207 Перебор — for (const DynamicRenderScaling::FBudget* Budget : *DynamicRenderScaling::FBudget::GetGlobalList())
209   Записывает в Entry.BudgetTimingMs[*Budget] значение TimeStampQueryResultToMilliSeconds(LatestTimings[*Budget])
210   Записывает в BudgetHistorySizes[*Budget] значение FMath::Min(BudgetHistorySizes[*Budget] + 1, History.Num())
```

<a id="sym-1325916"></a>

## FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFraction_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 215 · function

```
void FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFraction_RenderThread()
```

AST · строки 215–419

```
218 Объявляет — const float FrameWeightExponent = CVarFrameWeightExponent.GetValueOnRenderThread();
219 Объявляет — const int32 MaxConsecutiveOverBudgetGPUFrameCount = FMath::Max(CVarMaxConsecutiveOverBudgetGPUFrameCount.GetValueOnRenderThread(), 2);
221 Объявляет — const bool bCanChangeResolution = NumberOfFramesSinceScreenPercentageChange >= CVarFrameChangePeriod.GetValueOnRenderThread();
222 Объявляет — const bool bUseCPUTimeLogic = CVarUseCPUTimeLogic.GetValueOnRenderThread();
225 Объявляет — DynamicRenderScaling::TMap<float> NewFrameResolutionFractions = CurrentFrameResolutionFractions;
228 Объявляет — bool bGlobalGPUOverBudgetPanic = false;
230 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
232   Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
233   Объявляет — const DynamicRenderScaling::FHeuristicSettings& BudgetSettings = Budget.GetSettings();
235   Объявляет — const int32 BudgetHistorySize = FMath::Min(HistorySize, BudgetHistorySizes[Budget]);
238   Если (BudgetHistorySize == 0 || (Budget != GDynamicPrimaryResolutionFraction && !BudgetSettings.IsEnabled()))
240     Переходит к следующей итерации — continue;
243   Объявляет — float BudgetBudgetMs = BudgetSettings.BudgetMs;
244   Объявляет — const float BudgetTargetMs = BudgetSettings.GetTargetedMs(BudgetBudgetMs);
246   Объявляет — float NewFrameResolutionFraction = 0.0f;
249   Объявляет — float TotalWeight = 0.0f;
252   Объявляет — float Weight = 1.0f;
255   Объявляет — int32 ConsecutiveOverBudgetGPUFrameCount = 0;
258   Объявляет — bool bCarryOnBrowsingFrameHistory = true;
261   Объявляет — int32 FrameCount = 0;
262   Цикл — for (int32 BrowsingFrameId = 0; BrowsingFrameId < BudgetHistorySize && bCarryOnBrowsingFrameHistory; BrowsingFrameId++)
264     Объявляет — const FrameHistoryEntry& FrameEntry = GetPreviousFrameEntry(BrowsingFrameId);
266     Объявляет — const float TotalFrameGPUBusyTimeMs = Budget == GDynamicPrimaryResolutionFraction ? FrameEntry.TotalFrameGPUBusyTimeMs : FrameEntry.BudgetTimingMs[Budget];
271     Если (TotalFrameGPUBusyTimeMs < 0)
273       Переходит к следующей итерации — continue;
276     Ветка препроцессора — #if STATS
277       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MeasuredMs().GetName(), TotalFrameGPUBusyTimeMs)
281     Объявляет — const bool bIsGameThreadBound = FrameEntry.GameThreadTimeMs > GDynamicPrimaryResolutionFraction.GetSettings().BudgetMs;
284     Объявляет — const bool bIsRenderThreadBound = FrameEntry.RenderThreadTimeMs > GDynamicPrimaryResolutionFraction.GetSettings().GetTargetedMs(GDynamicPrimaryResolutionFraction.GetSettings().BudgetMs);
287     Объявляет — const bool bIsCPUBound = bUseCPUTimeLogic && (bIsGameThreadBound || bIsRenderThreadBound);
290     Объявляет — const bool bHasOverBudgetGPU = !bIsCPUBound && TotalFrameGPUBusyTimeMs > BudgetBudgetMs;
293     Если (bHasOverBudgetGPU)
295       Операция — ConsecutiveOverBudgetGPUFrameCount++
296       Вызывает check(ConsecutiveOverBudgetGPUFrameCount <= MaxConsecutiveOverBudgetGPUFrameCount)
299       Если (ConsecutiveOverBudgetGPUFrameCount == MaxConsecutiveOverBudgetGPUFrameCount)
302         Записывает в bCarryOnBrowsingFrameHistory значение false
305     Иначе
307       Записывает в ConsecutiveOverBudgetGPUFrameCount значение 0
310     Объявляет — float SuggestedResolutionFraction = 1.0f;
324     Записывает в SuggestedResolutionFraction значение BudgetSettings.EstimateResolutionFactor(BudgetTargetMs, TotalFrameGPUBusyTimeMs) * FrameEntry.ResolutionFractions[Budget]
327     Обновляет NewFrameResolutionFraction операцией += с SuggestedResolutionFraction * Weight
328     Обновляет TotalWeight операцией += с Weight
329     Операция — FrameCount++
331     Обновляет Weight операцией *= с FrameWeightExponent
334   Обновляет NewFrameResolutionFraction операцией /= с TotalWeight
337   Объявляет — bool bGPUOverBudgetPanic = FrameCount > 0 && ConsecutiveOverBudgetGPUFrameCount == FrameCount;
340   Если (bGPUOverBudgetPanic)
342     Записывает в BudgetHistorySizes[Budget] значение 0
344     Если (Budget == GDynamicPrimaryResolutionFraction)
346       Записывает в HistorySize значение 0
347       Записывает в bGlobalGPUOverBudgetPanic значение true
351   Иначе
354     Если (!BudgetSettings.DoesResolutionChangeEnough(CurrentFrameResolutionFractions[Budget], NewFrameResolutionFraction, bCanChangeResolution))
356       Записывает в NewFrameResolutionFraction значение CurrentFrameResolutionFractions[Budget]
360     Если (NewFrameResolutionFraction > CurrentFrameResolutionFractions[Budget])
362       Записывает в NewFrameResolutionFraction значение FMath::Lerp( CurrentFrameResolutionFractions[Budget], NewFrameResolutionFraction, BudgetSettings.IncreaseAmortizationFactor)
369   Объявляет — float FinalMaxResolutionFraction = BudgetSettings.MaxResolutionFraction;
370   Если (BudgetSettings.ThrottlingMaxResolutionFraction > 0.0f)
373     Записывает в FinalMaxResolutionFraction значение FMath::Clamp( BudgetSettings.ThrottlingMaxResolutionFraction, BudgetSettings.MinResolutionFraction, BudgetSettings.MaxResolutionFraction)
380   Записывает в NewFrameResolutionFraction значение FMath::Clamp( NewFrameResolutionFraction, BudgetSettings.MinResolutionFraction, FinalMaxResolutionFraction)
386   Записывает в NewFrameResolutionFraction значение FMath::Clamp( NewFrameResolutionFraction, TemporalUpscalerMinResolutionFraction, TemporalUpscalerMaxResolutionFraction)
391   Записывает в NewFrameResolutionFractions[Budget] значение NewFrameResolutionFraction
396 Объявляет — bool bWouldBeWorthChangingRes = false;
397 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
399   Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
402   Записывает в bWouldBeWorthChangingRes значение bWouldBeWorthChangingRes || CurrentFrameResolutionFractions[Budget] != NewFrameResolutionFractions[Budget]
406 Если ((bWouldBeWorthChangingRes && bCanChangeResolution) || bGlobalGPUOverBudgetPanic)
408   Записывает в NumberOfFramesSinceScreenPercentageChange значение 0
409   Записывает в CurrentFrameResolutionFractions значение NewFrameResolutionFractions
411 Иначе
413   Операция — NumberOfFramesSinceScreenPercentageChange++
417 Вызывает RefreshCurrentFrameResolutionFractionUpperBound_RenderThread()
418 Вызывает RefreshHeuristicStats_RenderThread()
```

<a id="sym-1325917"></a>

## FDynamicResolutionHeuristicProxy::SetTemporalUpscaler

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 421 · function

```
void FDynamicResolutionHeuristicProxy::SetTemporalUpscaler(const UE::Renderer::Private::ITemporalUpscaler * InTemporalUpscaler)
```

AST · строки 421–437

```
423 Вызывает check(IsInParallelRenderingThread())
425 Объявляет — float NewMinResolutionFraction = InTemporalUpscaler ? InTemporalUpscaler->GetMinUpsampleResolutionFraction() : ISceneViewFamilyScreenPercentage::kMinResolutionFraction;
426 Объявляет — float NewMaxResolutionFraction = InTemporalUpscaler ? InTemporalUpscaler->GetMaxUpsampleResolutionFraction() : ISceneViewFamilyScreenPercentage::kMaxResolutionFraction;
428 Если (NewMinResolutionFraction != TemporalUpscalerMinResolutionFraction || NewMaxResolutionFraction != TemporalUpscalerMaxResolutionFraction)
431   Записывает в TemporalUpscalerMinResolutionFraction значение NewMinResolutionFraction
432   Записывает в TemporalUpscalerMaxResolutionFraction значение NewMaxResolutionFraction
435   Вызывает RefreshCurrentFrameResolutionFraction_RenderThread()
```

<a id="sym-1325918"></a>

## FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFractionUpperBound_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 439 · function

```
void FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFractionUpperBound_RenderThread()
```

AST · строки 439–468

```
442 Объявляет — DynamicRenderScaling::TMap<float> NewMaxResolutionFractions;
443 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
445   Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
446   Объявляет — DynamicRenderScaling::FHeuristicSettings BudgetSettings = Budget.GetSettings();
448   Если (BudgetSettings.IsEnabled() || Budget == GDynamicPrimaryResolutionFraction)
450     Объявляет — float NewMaxResolutionFraction = BudgetSettings.MaxResolutionFraction;
451     Если (BudgetSettings.UpperBoundQuantization > 0)
453       Объявляет — float CurrentResolutionFraction = CurrentFrameResolutionFractions[Budget];
454       Объявляет — float AvailableRange = BudgetSettings.MaxResolutionFraction - BudgetSettings.MinResolutionFraction;
455       Объявляет — float QuantizationStepSize = AvailableRange / float(BudgetSettings.UpperBoundQuantization);
456       Записывает в NewMaxResolutionFraction значение FMath::CeilToFloat(CurrentResolutionFraction / QuantizationStepSize) * QuantizationStepSize
457       Записывает в NewMaxResolutionFraction значение FMath::Min(NewMaxResolutionFraction, BudgetSettings.MaxResolutionFraction)
459     Записывает в NewMaxResolutionFractions[Budget] значение NewMaxResolutionFraction
461   Иначе
463     Записывает в NewMaxResolutionFractions[Budget] значение 1.0f
467 Записывает в CurrentFrameMaxResolutionFractions значение NewMaxResolutionFractions
```

<a id="sym-1325919"></a>

## FDynamicResolutionHeuristicProxy::RefreshHeuristicStats_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 470 · function

```
void FDynamicResolutionHeuristicProxy::RefreshHeuristicStats_RenderThread()
```

AST · строки 470–497

```
472 Ветка препроцессора — #if STATS
473   Вызывает check(IsInParallelRenderingThread())
474   Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
476     Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
477     Объявляет — const DynamicRenderScaling::FHeuristicSettings& HeuristicSettings = Budget.GetSettings();
479     Если (HeuristicSettings.IsEnabled())
481       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_TargetMs().GetName(), HeuristicSettings.GetTargetedMs(HeuristicSettings.BudgetMs))
483       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MinScaling().GetName(), HeuristicSettings.MinResolutionFraction)
484       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MaxScaling().GetName(), HeuristicSettings.MaxResolutionFraction)
485       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_CurrentScaling().GetName(), CurrentFrameResolutionFractions[Budget])
487     Иначе
489       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_TargetMs().GetName(), 0.0f)
490       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MeasuredMs().GetName(), 0.0f)
491       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MinScaling().GetName(), 0.0f)
492       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_MaxScaling().GetName(), 0.0f)
493       Вызывает SET_FLOAT_STAT_FName(Budget.GetStatId_CurrentScaling().GetName(), 0.0f)
```

<a id="sym-1325920"></a>

## FDynamicResolutionHeuristicProxy::GetResolutionFractionUpperBounds

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 500 · function

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::GetResolutionFractionUpperBounds() const
```

AST · строки 500–504

```
502 Вызывает check(IsInGameThread() || IsInParallelRenderingThread())
503 Возвращает CurrentFrameMaxResolutionFractions
```

<a id="sym-1325921"></a>

## FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions_Internal

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 508 · function

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions_Internal() const
```

AST · строки 508–518

```
510 Объявляет — DynamicRenderScaling::TMap<float> MaxResolutionFractions = GetResolutionFractionUpperBounds();
511 Объявляет — DynamicRenderScaling::TMap<float> ResolutionFractions = CurrentFrameResolutionFractions;
512 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
514   Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
515   Записывает в ResolutionFractions[Budget] значение FMath::Min(ResolutionFractions[Budget], MaxResolutionFractions[Budget])
517 Возвращает ResolutionFractions
```

<a id="sym-1325922"></a>

## FDynamicResolutionHeuristicProxy::ResizeHistoryIfNeeded

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 520 · function

```
void FDynamicResolutionHeuristicProxy::ResizeHistoryIfNeeded()
```

AST · строки 520–543

```
522 Объявляет — uint32 DesiredHistorySize = FMath::Max(1, CVarHistorySize.GetValueOnRenderThread());
524 Если (History.Num() == DesiredHistorySize)
526   Завершает вызов без значения
529 Объявляет — TArray<FrameHistoryEntry> NewHistory;
530 Вызывает NewHistory.SetNum(DesiredHistorySize)
532 Объявляет — int32 NewHistorySize = FMath::Min(HistorySize, NewHistory.Num());
533 Объявляет — int32 NewPreviousFrameIndex = NewHistorySize - 1;
535 Цикл — for (int32 i = 0; i < NewHistorySize; i++)
537   Записывает в NewHistory[NewPreviousFrameIndex - i] значение History[(PreviousFrameIndex - i) % History.Num()]
540 Записывает в History значение NewHistory
541 Записывает в HistorySize значение NewHistorySize
542 Записывает в PreviousFrameIndex значение NewPreviousFrameIndex
```

<a id="sym-1325923"></a>

## FDefaultDynamicResolutionStateProxy::FDefaultDynamicResolutionStateProxy

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 552 · function

```
FDefaultDynamicResolutionStateProxy::FDefaultDynamicResolutionStateProxy()
```

AST · строки 552–555

```
554 Вызывает check(IsInGameThread())
```

<a id="sym-1325924"></a>

## FDefaultDynamicResolutionStateProxy::~FDefaultDynamicResolutionStateProxy

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 557 · function

```
FDefaultDynamicResolutionStateProxy::~FDefaultDynamicResolutionStateProxy()
```

AST · строки 557–560

```
559 Вызывает check(IsInRenderingThread())
```

<a id="sym-1325925"></a>

## FDefaultDynamicResolutionStateProxy::Reset

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 562 · function

```
void FDefaultDynamicResolutionStateProxy::Reset()
```

AST · строки 562–568

```
564 Вызывает check(IsInRenderingThread())
567 Вызывает Heuristic.Reset_RenderThread()
```

<a id="sym-1325926"></a>

## FDefaultDynamicResolutionStateProxy::BeginFrame

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 570 · function

```
void FDefaultDynamicResolutionStateProxy::BeginFrame(float PrevGameThreadTimeMs)
```

AST · строки 570–600

```
572 Вызывает check(IsInRenderingThread())
573 Вызывает ensure(GRHISupportsFrameCyclesBubblesRemoval)
575 Если (DynamicRenderScaling::IsSupported())
577   Вызывает DynamicRenderScaling::UpdateHeuristicsSettings()
579   Объявляет — DynamicRenderScaling::TMap<bool> bIsBudgetEnabled;
580   Вызывает bIsBudgetEnabled.SetAll(false)
582   Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
584     Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
585     Записывает в bIsBudgetEnabled[Budget] значение Budget.GetSettings().IsEnabled()
588   Вызывает DynamicRenderScaling::BeginFrame(bIsBudgetEnabled)
591 Объявляет — float PrevRenderThreadTimeMs = FPlatformTime::ToMilliseconds(GRenderThreadTime);
593 Объявляет — uint64 GPUFrameTimeCycles64;
594 Цикл с условием — while (GPUFrameTimeState.PopFrameCycles(GPUFrameTimeCycles64) != FRHIGPUFrameTimeHistory::EResult::Empty)
596   Объявляет — float PrevFrameGPUTimeMs = FPlatformTime::ToMilliseconds64(GPUFrameTimeCycles64);
597   Вызывает Heuristic.CreateNewPreviousFrameTimings_RenderThread(PrevGameThreadTimeMs, PrevRenderThreadTimeMs, PrevFrameGPUTimeMs)
598   Вызывает Heuristic.RefreshCurrentFrameResolutionFraction_RenderThread()
```

<a id="sym-1325927"></a>

## FDefaultDynamicResolutionStateProxy::ProcessEvent

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 602 · function

```
void FDefaultDynamicResolutionStateProxy::ProcessEvent(EDynamicResolutionStateEvent Event)
```

AST · строки 602–610

```
604 Вызывает check(IsInRenderingThread())
606 Если (Event == EDynamicResolutionStateEvent::EndFrame)
608   Вызывает DynamicRenderScaling::EndFrame()
```

<a id="sym-1325928"></a>

## FDefaultDynamicResolutionStateProxy::Finalize

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 613 · function

```
void FDefaultDynamicResolutionStateProxy::Finalize()
```

AST · строки 613–616

```
615 Вызывает check(IsInRenderingThread())
```

<a id="sym-1325929"></a>

## FDefaultDynamicResolutionDriver::FDefaultDynamicResolutionDriver

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 632 · function

```
FDefaultDynamicResolutionDriver::FDefaultDynamicResolutionDriver(FDefaultDynamicResolutionStateProxy * InProxy,const FSceneViewFamily & InViewFamily)
```

AST · строки 632–637

```
633 Инициализирует — : Proxy(InProxy) , ViewFamily(InViewFamily)
636 Вызывает check(IsInGameThread())
```

<a id="sym-1325930"></a>

## FDefaultDynamicResolutionDriver::GetResolutionFractionsUpperBound

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 639 · function

```
DynamicRenderScaling::TMap<float> FDefaultDynamicResolutionDriver::GetResolutionFractionsUpperBound() const
```

AST · строки 639–648

```
641 Объявляет — DynamicRenderScaling::TMap<float> UpperBounds = Proxy->Heuristic.GetResolutionFractionUpperBounds();
642 Если (!ViewFamily.EngineShowFlags.ScreenPercentage)
644   Записывает в UpperBounds[GDynamicPrimaryResolutionFraction] значение 1.0f
647 Возвращает UpperBounds
```

<a id="sym-1325931"></a>

## FDefaultDynamicResolutionDriver::Fork_GameThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 650 · function

```
ISceneViewFamilyScreenPercentage * FDefaultDynamicResolutionDriver::Fork_GameThread(const class FSceneViewFamily & ForkedViewFamily) const
```

AST · строки 650–655

```
652 Вызывает check(IsInGameThread())
654 Возвращает new FDefaultDynamicResolutionDriver(Proxy, ForkedViewFamily)
```

<a id="sym-1325932"></a>

## FDefaultDynamicResolutionDriver::GetResolutionFractions_RenderThread

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 657 · function

```
DynamicRenderScaling::TMap<float> FDefaultDynamicResolutionDriver::GetResolutionFractions_RenderThread() const
```

AST · строки 657–668

```
659 Вызывает check(IsInParallelRenderingThread())
661 Объявляет — DynamicRenderScaling::TMap<float> ResolutionFractions = Proxy->Heuristic.QueryCurrentFrameResolutionFractions();
662 Если (!ViewFamily.EngineShowFlags.ScreenPercentage)
664   Записывает в ResolutionFractions[GDynamicPrimaryResolutionFraction] значение 1.0f
667 Возвращает ResolutionFractions
```

<a id="sym-1325933"></a>

## FDefaultDynamicResolutionState::FDefaultDynamicResolutionState

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 686 · function

```
FDefaultDynamicResolutionState::FDefaultDynamicResolutionState()
```

AST · строки 686–692

```
687 Инициализирует — : Proxy(new FDefaultDynamicResolutionStateProxy())
689 Вызывает check(IsInGameThread())
690 Записывает в bIsEnabled значение false
691 Записывает в bRecordThisFrame значение false
```

<a id="sym-1325934"></a>

## FDefaultDynamicResolutionState::~FDefaultDynamicResolutionState

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 694 · function

```
FDefaultDynamicResolutionState::~FDefaultDynamicResolutionState()
```

AST · строки 694–705

```
696 Вызывает check(IsInGameThread())
699 Вызывает ENQUEUE_RENDER_COMMAND(DeleteDynamicResolutionProxy)( [P = Proxy](class FRHICommandList&) { P->Finalize(); delete P; })
```

<a id="sym-1325935"></a>

## FDefaultDynamicResolutionState::~FDefaultDynamicResolutionState::__anond5d2abb10102

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 701 · function

```
FDefaultDynamicResolutionState::~FDefaultDynamicResolutionState::__anond5d2abb10102(class FRHICommandList&)
```

Лямбда AST · строки 701–704

```
700 Захват лямбды — [P = Proxy]
702 Вызывает P->Finalize()
703 Операция — delete P
```

<a id="sym-1325936"></a>

## FDefaultDynamicResolutionState::IsSupported

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 710 · function

```
bool FDefaultDynamicResolutionState::IsSupported() const
```

AST · строки 710–719

```
713 Объявляет — const bool bIsStereo = GEngine->StereoRenderingDevice.IsValid() ? GEngine->StereoRenderingDevice->IsStereoEnabled() : false;
714 Если (bIsStereo)
716   Возвращает false
718 Возвращает GRHISupportsDynamicResolution
```

<a id="sym-1325937"></a>

## FDefaultDynamicResolutionState::ResetHistory

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 721 · function

```
void FDefaultDynamicResolutionState::ResetHistory()
```

AST · строки 721–731

```
723 Вызывает check(IsInGameThread())
725 Вызывает ENQUEUE_RENDER_COMMAND(DynamicResolutionResetHistory)( [P = Proxy](class FRHICommandList&) { P->Reset(); })
```

<a id="sym-1325938"></a>

## FDefaultDynamicResolutionState::ResetHistory::__anond5d2abb10202

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 727 · function

```
FDefaultDynamicResolutionState::ResetHistory::__anond5d2abb10202(class FRHICommandList&)
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — [P = Proxy]
728 Вызывает P->Reset()
```

<a id="sym-1325939"></a>

## FDefaultDynamicResolutionState::SetEnabled

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 733 · function

```
void FDefaultDynamicResolutionState::SetEnabled(bool bEnable)
```

AST · строки 733–737

```
735 Вызывает check(IsInGameThread())
736 Записывает в bIsEnabled значение bEnable
```

<a id="sym-1325940"></a>

## FDefaultDynamicResolutionState::IsEnabled

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 739 · function

```
bool FDefaultDynamicResolutionState::IsEnabled() const
```

AST · строки 739–743

```
741 Вызывает check(IsInGameThread())
742 Возвращает bIsEnabled
```

<a id="sym-1325941"></a>

## FDefaultDynamicResolutionState::GetResolutionFractionsApproximation

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 745 · function

```
DynamicRenderScaling::TMap<float> FDefaultDynamicResolutionState::GetResolutionFractionsApproximation() const
```

AST · строки 745–749

```
747 Вызывает check(IsInGameThread())
748 Возвращает Proxy->Heuristic.GetResolutionFractionsApproximation_GameThread()
```

<a id="sym-1325942"></a>

## FDefaultDynamicResolutionState::GetResolutionFractionsUpperBound

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 751 · function

```
DynamicRenderScaling::TMap<float> FDefaultDynamicResolutionState::GetResolutionFractionsUpperBound() const
```

AST · строки 751–755

```
753 Вызывает check(IsInGameThread())
754 Возвращает Proxy->Heuristic.GetResolutionFractionUpperBounds()
```

<a id="sym-1325943"></a>

## FDefaultDynamicResolutionState::GetResolutionFractionsUpperBoundBudgetValue

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 757 · function

```
DynamicRenderScaling::TMap<float> FDefaultDynamicResolutionState::GetResolutionFractionsUpperBoundBudgetValue() const
```

AST · строки 757–766

```
759 Объявляет — DynamicRenderScaling::TMap<float> MaxResolutionFractions;
760 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
762   Объявляет — const DynamicRenderScaling::FBudget& Budget = **BudgetIt;
763   Записывает в MaxResolutionFractions[Budget] значение Budget.GetSettings().MaxResolutionFraction
765 Возвращает MaxResolutionFractions
```

<a id="sym-1325944"></a>

## FDefaultDynamicResolutionState::ProcessEvent

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 768 · function

```
void FDefaultDynamicResolutionState::ProcessEvent(EDynamicResolutionStateEvent Event)
```

AST · строки 768–814

```
770 Вызывает check(IsInGameThread())
772 Если (Event == EDynamicResolutionStateEvent::BeginFrame)
774   Вызывает check(bRecordThisFrame == false)
775   Записывает в bRecordThisFrame значение bIsEnabled && IsSupported()
779 Если (!bRecordThisFrame)
781   Завершает вызов без значения
784 Если (Event == EDynamicResolutionStateEvent::BeginFrame)
786   Объявляет — float PrevGameThreadTimeMs = FPlatformTime::ToMilliseconds(GGameThreadTime);
788   Если (CVarUseGameThreadCriticalPath.GetValueOnAnyThread())
790     Записывает в PrevGameThreadTimeMs значение FPlatformTime::ToMilliseconds(GGameThreadTimeCriticalPath)
793   Вызывает ENQUEUE_RENDER_COMMAND(DynamicResolutionBeginFrame)( [P = Proxy, PrevGameThreadTimeMs](FRHICommandList&) { P->BeginFrame(PrevGameThreadTimeMs); })
799 Иначе
802   Вызывает ENQUEUE_RENDER_COMMAND(DynamicResolutionBeginFrame)( [P = Proxy, Event](FRHICommandList&) { P->ProcessEvent(Event); })
808   Если (Event == EDynamicResolutionStateEvent::EndFrame)
811     Записывает в bRecordThisFrame значение false
```

<a id="sym-1325945"></a>

## FDefaultDynamicResolutionState::ProcessEvent::__anond5d2abb10302

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 795 · function

```
FDefaultDynamicResolutionState::ProcessEvent::__anond5d2abb10302(FRHICommandList&)
```

Лямбда AST · строки 795–797

```
794 Захват лямбды — [P = Proxy, PrevGameThreadTimeMs]
796 Вызывает P->BeginFrame(PrevGameThreadTimeMs)
```

<a id="sym-1325946"></a>

## FDefaultDynamicResolutionState::ProcessEvent::__anond5d2abb10402

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 804 · function

```
FDefaultDynamicResolutionState::ProcessEvent::__anond5d2abb10402(FRHICommandList&)
```

Лямбда AST · строки 804–806

```
803 Захват лямбды — [P = Proxy, Event]
805 Вызывает P->ProcessEvent(Event)
```

<a id="sym-1325947"></a>

## FDefaultDynamicResolutionState::SetupMainViewFamily

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 816 · function

```
void FDefaultDynamicResolutionState::SetupMainViewFamily(class FSceneViewFamily & ViewFamily)
```

AST · строки 816–824

```
818 Вызывает check(IsInGameThread())
820 Если (bIsEnabled)
822   Вызывает ViewFamily.SetScreenPercentageInterface(new FDefaultDynamicResolutionDriver(Proxy, ViewFamily))
```

<a id="sym-1325948"></a>

## FDefaultDynamicResolutionState::SetTemporalUpscaler

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 826 · function

```
void FDefaultDynamicResolutionState::SetTemporalUpscaler(const UE::Renderer::Private::ITemporalUpscaler * InTemporalUpscaler)
```

Передаёт управление Proxy->Heuristic.SetTemporalUpscaler с аргументами InTemporalUpscaler. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает Proxy->Heuristic.SetTemporalUpscaler(InTemporalUpscaler)
```

<a id="sym-1325949"></a>

## FDynamicResolutionHeuristicProxy::CreateDefaultState

Source/Runtime/Engine/Private/DynamicResolution.cpp, строка 844 · function

```
TSharedPtr<class IDynamicResolutionState> FDynamicResolutionHeuristicProxy::CreateDefaultState()
```

AST · строки 844–847

```
846 Возвращает MakeShareable(new FDefaultDynamicResolutionState())
```

<a id="sym-1325950"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEdGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1325951"></a>

## FGraphReference::PostSerialize

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 22 · function

```
void FGraphReference::PostSerialize(const FArchive & Ar)
```

AST · строки 22–36

```
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Если (Ar.UEVer() >= VER_UE4_K2NODE_REFERENCEGUIDS)
30     Если (MacroGraph)
32       Записывает в GraphGuid значение MacroGraph->GraphGuid
```

<a id="sym-1325952"></a>

## FGraphReference::SetGraph

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 39 · function

```
void FGraphReference::SetGraph(UEdGraph * InGraph)
```

AST · строки 39–52

```
41 Записывает в MacroGraph значение InGraph
42 Если (InGraph)
44   Записывает в GraphBlueprint значение InGraph->GetTypedOuter<UBlueprint>()
45   Записывает в GraphGuid значение InGraph->GraphGuid
47 Иначе
49   Записывает в GraphBlueprint значение NULL
50   Вызывает GraphGuid.Invalidate()
```

<a id="sym-1325953"></a>

## FGraphReference::GetGraph

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 54 · function

```
UEdGraph * FGraphReference::GetGraph() const
```

AST · строки 54–76

```
56 Если (MacroGraph == NULL)
58   Если (GraphBlueprint)
60     Объявляет — TArray<UObject*> ObjectsInPackage;
61     Вызывает GetObjectsWithOuter(GraphBlueprint, ObjectsInPackage)
63     Цикл — for (int32 Index = 0; Index < ObjectsInPackage.Num(); ++Index)
65       Объявляет — UEdGraph* FoundGraph = Cast<UEdGraph>(ObjectsInPackage[Index]);
66       Если (FoundGraph && FoundGraph->GraphGuid == GraphGuid)
68         Записывает в MacroGraph значение FoundGraph
69         Выходит из ближайшего цикла или switch — break;
75 Возвращает MacroGraph
```

<a id="sym-1325954"></a>

## UEdGraph::UEdGraph

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 82 · function

```
UEdGraph::UEdGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 82–87

```
83 Инициализирует — : Super(ObjectInitializer)
85 Записывает в bEditable значение true
86 Записывает в bAllowDeletion значение true
```

<a id="sym-1325955"></a>

## UEdGraph::BuildSubobjectMapping

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 90 · function

```
void UEdGraph::BuildSubobjectMapping(UObject * OtherObject,TMap<UObject *,UObject * > & ObjectMapping) const
```

AST · строки 90–140

```
92 Объявляет — UEdGraph* OtherGraph = CastChecked<UEdGraph>(OtherObject);
94 Объявляет — auto FindMatchingNode = [](UEdGraph* InGraphToSearch, UEdGraphNode* InNodeToFind) -> UEdGraphNode* { TArray<UEdGraphNode*, TInlineAllocator<8>> PotentialMatches; for (UEdGraphNode* GraphNode : InGraphToSearch->Nodes) { if (GraphNode->GetClass() == InNodeToFind->GetClass()) { // Ideally the node would match by GUID or name if (GraphNode->NodeGuid == InNodeToFind->NodeGuid || GraphNode->GetFName() == InNodeToFind->GetFName()) { return GraphNode; } // If it doesn't match by either, we may be searching an older graph without stable node IDs... consider the node title as significant in this case { const FText Title1 = GraphNode->GetNodeTitle(ENodeTitleType::FullTitle); const FText Title2 = InNodeToFind->GetNodeTitle(ENodeTitleType::FullTitle); if (Title1.ToString().Equals(Title2.ToString(), ESearchCase::CaseSensitive)) { PotentialMatches.Emplace(GraphNode); } } } } // Only use the title-based resolution if we found a single match! if (PotentialMatches.Num() == 1) { return PotentialMatches[0]; } return nullptr; };
130 Перебор — for (UEdGraphNode* GraphNode : Nodes)
132   Если (GraphNode && !ObjectMapping.Contains(GraphNode))
134     Объявляет — UEdGraphNode* OtherGraphNode = FindMatchingNode(OtherGraph, GraphNode);
135     Вызывает ObjectMapping.Emplace(GraphNode, OtherGraphNode)
139 Вызывает Super::BuildSubobjectMapping(OtherObject, ObjectMapping)
```

<a id="sym-1325956"></a>

## UEdGraph::BuildSubobjectMapping::__anonc95da49d0102

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 95 · function

```
UEdGraphNode * UEdGraph::BuildSubobjectMapping::__anonc95da49d0102(UEdGraph* InGraphToSearch, UEdGraphNode* InNodeToFind)
```

Лямбда AST · строки 95–128

```
94 Захват лямбды — []
96 Объявляет — TArray<UEdGraphNode*, TInlineAllocator<8>> PotentialMatches;
98 Перебор — for (UEdGraphNode* GraphNode : InGraphToSearch->Nodes)
100   Если (GraphNode->GetClass() == InNodeToFind->GetClass())
103     Если (GraphNode->NodeGuid == InNodeToFind->NodeGuid || GraphNode->GetFName() == InNodeToFind->GetFName())
105       Возвращает GraphNode
110     Объявляет — const FText Title1 = GraphNode->GetNodeTitle(ENodeTitleType::FullTitle);
111     Объявляет — const FText Title2 = InNodeToFind->GetNodeTitle(ENodeTitleType::FullTitle);
113     Если (Title1.ToString().Equals(Title2.ToString(), ESearchCase::CaseSensitive))
115       Вызывает PotentialMatches.Emplace(GraphNode)
122 Если (PotentialMatches.Num() == 1)
124   Возвращает PotentialMatches[0]
127 Возвращает nullptr
```

<a id="sym-1325957"></a>

## UEdGraph::PostInitProperties

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 142 · function

```
void UEdGraph::PostInitProperties()
```

AST · строки 142–150

```
144 Вызывает Super::PostInitProperties()
146 Если (!IsTemplate())
148   Записывает в GraphGuid значение FGuid::NewGuid()
```

<a id="sym-1325958"></a>

## UEdGraph::Serialize

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 152 · function

```
void UEdGraph::Serialize(FStructuredArchiveRecord Record)
```

AST · строки 152–178

```
154 Вызывает Super::Serialize(Record)
155 Объявляет — const FArchiveState& ArchiveState = Record.GetArchiveState();
158 Если (ArchiveState.IsTransacting())
160   Объявляет — bool bIsPublic = HasAnyFlags(RF_Public);
161   Если (ArchiveState.IsLoading())
163     Операция — Record << SA_VALUE(TEXT("IsPublic"), bIsPublic)
164     Если (bIsPublic)
166       Вызывает SetFlags( RF_Public )
168     Иначе
170       Вызывает ClearFlags( RF_Public )
173   Иначе
173     Если ( ArchiveState.IsSaving())
175       Операция — Record << SA_VALUE(TEXT("IsPublic"), bIsPublic)
```

<a id="sym-1325959"></a>

## UEdGraph::PostLoad

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 180 · function

```
void UEdGraph::PostLoad()
```

AST · строки 180–195

```
182 Вызывает Super::PostLoad()
185 Цикл — for (int32 i = Nodes.Num() - 1; i >= 0; i--)
187   Если (Nodes[i] == nullptr)
189     Вызывает Nodes.RemoveAt(i)
190     Вызывает UE_LOGF(LogBlueprint, Display, "Missing node found in the EdGraph. We've fixed up the issue, but couldn't determine the cause. If you are able to figure out the cause, please notify the engine team; otherwise consider resaving the asset: '%ls'", *GetOutermost()->GetName())
```

<a id="sym-1325960"></a>

## UEdGraph::GetSchema

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 198 · function

```
const UEdGraphSchema * UEdGraph::GetSchema() const
```

AST · строки 198–205

```
200 Если (Schema == NULL)
202   Возвращает NULL
204 Возвращает GetDefault<UEdGraphSchema>(Schema)
```

<a id="sym-1325961"></a>

## UEdGraph::AddOnGraphChangedHandler

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 207 · function

```
FDelegateHandle UEdGraph::AddOnGraphChangedHandler(const FOnGraphChanged::FDelegate & InHandler)
```

Возвращает результат OnGraphChanged.Add с аргументами  InHandler . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает OnGraphChanged.Add( InHandler )
```

<a id="sym-1325962"></a>

## UEdGraph::RemoveOnGraphChangedHandler

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 212 · function

```
void UEdGraph::RemoveOnGraphChangedHandler(FDelegateHandle Handle)
```

Передаёт управление OnGraphChanged.Remove с аргументами  Handle . Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает OnGraphChanged.Remove( Handle )
```

<a id="sym-1325963"></a>

## UEdGraph::CreateNode

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 217 · function

```
UEdGraphNode * UEdGraph::CreateNode(TSubclassOf<UEdGraphNode> NewNodeClass,bool bFromUI,bool bSelectNewNode)
```

AST · строки 217–228

```
219 Объявляет — UEdGraphNode* NewNode = NewObject<UEdGraphNode>(this, NewNodeClass, NAME_None, RF_Transactional);
221 Если (HasAnyFlags(RF_Transient))
223   Вызывает NewNode->SetFlags(RF_Transient)
226 Вызывает AddNode(NewNode, bFromUI, bSelectNewNode )
227 Возвращает NewNode
```

<a id="sym-1325964"></a>

## UEdGraph::AddNode

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 230 · function

```
void UEdGraph::AddNode(UEdGraphNode * NodeToAdd,bool bFromUI,bool bSelectNewNode)
```

AST · строки 230–246

```
232 Вызывает this->Nodes.Add(NodeToAdd)
233 Вызывает check(NodeToAdd->GetOuter() == this)
236 Объявляет — EEdGraphActionType AddNodeAction = GRAPHACTION_AddNode;
238 Если (bSelectNewNode)
240   Записывает в AddNodeAction значение (EEdGraphActionType)( ((int32)AddNodeAction) | GRAPHACTION_SelectNode )
243 Объявляет — FEdGraphEditAction Action(AddNodeAction, this, NodeToAdd, bFromUI);
245 Вызывает NotifyGraphChanged( Action )
```

<a id="sym-1325965"></a>

## UEdGraph::SelectNodeSet

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 248 · function

```
void UEdGraph::SelectNodeSet(TSet<const UEdGraphNode * > NodeSelection,bool bFromUI)
```

AST · строки 248–259

```
250 Объявляет — FEdGraphEditAction SelectionAction;
252 Записывает в SelectionAction.Action значение GRAPHACTION_SelectNode
254 Записывает в SelectionAction.Graph значение this
255 Записывает в SelectionAction.Nodes значение NodeSelection
256 Записывает в SelectionAction.bUserInvoked значение bFromUI
258 Вызывает NotifyGraphChanged(SelectionAction)
```

<a id="sym-1325966"></a>

## UEdGraph::RemoveNode

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 261 · function

```
bool UEdGraph::RemoveNode(UEdGraphNode * NodeToRemove,bool bBreakAllLinks,bool bAlwaysMarkDirty)
```

AST · строки 261–281

```
263 Вызывает Modify(bAlwaysMarkDirty)
265 Вызывает FLinkerLoad::InvalidateExport(NodeToRemove)
266 Объявляет — int32 NumTimesNodeRemoved = Nodes.Remove(NodeToRemove);
267 Ветка препроцессора — #if WITH_EDITOR
268   Если (bBreakAllLinks)
270     Вызывает NodeToRemove->BreakAllNodeLinks(bAlwaysMarkDirty)
274 Объявляет — FEdGraphEditAction RemovalAction;
275 Записывает в RemovalAction.Graph значение this
276 Записывает в RemovalAction.Action значение GRAPHACTION_RemoveNode
277 Вызывает RemovalAction.Nodes.Add(NodeToRemove)
278 Вызывает NotifyGraphChanged(RemovalAction)
280 Возвращает NumTimesNodeRemoved > 0
```

<a id="sym-1325967"></a>

## UEdGraph::NotifyGraphChanged

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 283 · function

```
void UEdGraph::NotifyGraphChanged()
```

AST · строки 283–287

```
285 Объявляет — FEdGraphEditAction Action;
286 Вызывает OnGraphChanged.Broadcast(Action)
```

<a id="sym-1325968"></a>

## UEdGraph::NotifyNodeChanged

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 289 · function

```
void UEdGraph::NotifyNodeChanged(const UEdGraphNode * Node)
```

AST · строки 289–296

```
291 Объявляет — FEdGraphEditAction Action;
292 Записывает в Action.Graph значение this
293 Записывает в Action.Action значение GRAPHACTION_EditNode
294 Вызывает Action.Nodes.Add(Node)
295 Вызывает NotifyGraphChanged(Action)
```

<a id="sym-1325969"></a>

## UEdGraph::NotifyGraphChanged

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 298 · function

```
void UEdGraph::NotifyGraphChanged(const FEdGraphEditAction & InAction)
```

Передаёт управление OnGraphChanged.Broadcast с аргументами InAction. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает OnGraphChanged.Broadcast(InAction)
```

<a id="sym-1325970"></a>

## UEdGraph::MoveNodesToAnotherGraph

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 303 · function

```
void UEdGraph::MoveNodesToAnotherGraph(UEdGraph * DestinationGraph,bool bIsLoading,bool bInIsCompiling)
```

AST · строки 303–321

```
306 Вызывает DestinationGraph->Nodes.Reserve(DestinationGraph->Nodes.Num() + Nodes.Num())
307 Цикл с условием — while (Nodes.Num())
309   Если (UEdGraphNode* Node = Nodes.Pop(EAllowShrinking::No))
313     Вызывает Node->Rename(/*NewName=*/ nullptr, /*NewOuter=*/ DestinationGraph, REN_DontCreateRedirectors | (bInIsCompiling ? REN_NonTransactional : 0) | (bIsLoading ? REN_AllowPackageLinkerMismatch : 0))
315     Вызывает DestinationGraph->Nodes.Add(Node)
319 Вызывает DestinationGraph->NotifyGraphChanged()
320 Вызывает NotifyGraphChanged()
```

<a id="sym-1325971"></a>

## UEdGraph::GetAllChildrenGraphs

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 323 · function

```
void UEdGraph::GetAllChildrenGraphs(TArray<UEdGraph * > & Graphs) const
```

AST · строки 323–336

```
325 Ветка препроцессора — #if WITH_EDITORONLY_DATA
326   Цикл — for (int32 i = 0; i < SubGraphs.Num(); ++i)
328     Объявляет — UEdGraph* Graph = SubGraphs[i];
329     Если (ensureMsgf(Graph, TEXT("%s has invalid SubGraph array entry at %d"), *GetFullName(), i))
331       Вызывает Graphs.Add(Graph)
332       Вызывает Graph->GetAllChildrenGraphs(Graphs)
```

<a id="sym-1325972"></a>

## UEdGraph::GetOuterGraph

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 338 · function

```
UEdGraph * UEdGraph::GetOuterGraph(UObject * Obj)
```

AST · строки 338–356

```
340 Если (Obj)
342   Объявляет — UObject* OuterObj = Obj->GetOuter();
343   Если (OuterObj)
345     Если (OuterObj->IsA(UEdGraph::StaticClass()))
347       Возвращает Cast<UEdGraph>(OuterObj)
349     Иначе
351       Возвращает GetOuterGraph(OuterObj)
355 Возвращает nullptr
```

<a id="sym-1325973"></a>

## UEdGraph::GetGoodPlaceForNewNode

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 358 · function

```
UE::Slate::FDeprecateVector2DResult UEdGraph::GetGoodPlaceForNewNode()
```

AST · строки 358–381

```
360 Объявляет — FVector2f BottomLeft(0.0f, 0.0f);
362 Если (Nodes.Num() > 0)
364   Объявляет — UEdGraphNode* Node = Nodes[0];
365   Если (Node)
367     Записывает в BottomLeft значение FVector2f(Node->NodePosX, Node->NodePosY)
368     Цикл — for (int32 i = 1; i < Nodes.Num(); i++)
370       Записывает в Node значение Nodes[i]
371       Если (Node)
373         Записывает в BottomLeft.X значение FMath::Min(BottomLeft.X, Node->NodePosX)
374         Записывает в BottomLeft.Y значение FMath::Max(BottomLeft.Y, Node->NodePosY)
380 Возвращает BottomLeft + FVector2f(0.0f, 256.0f)
```

<a id="sym-1325974"></a>

## UEdGraph::NotifyPreChange

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 385 · function

```
void UEdGraph::NotifyPreChange(const FString & PropertyName)
```

AST · строки 385–388

```
386 Пустое тело функции.
```

<a id="sym-1325975"></a>

## UEdGraph::NotifyPostChange

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 390 · function

```
void UEdGraph::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,const FString & PropertyName)
```

AST · строки 390–395

```
392 Ветка препроцессора — #if WITH_EDITORONLY_DATA
393   Вызывает PropertyChangedNotifiers.Broadcast(PropertyChangedEvent, PropertyName)
```

<a id="sym-1325976"></a>

## UEdGraph::AddPropertyChangedNotifier

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 397 · function

```
FDelegateHandle UEdGraph::AddPropertyChangedNotifier(const FOnPropertyChanged::FDelegate & InDelegate)
```

AST · строки 397–404

```
399 Ветка препроцессора — #if WITH_EDITORONLY_DATA
400   Возвращает PropertyChangedNotifiers.Add(InDelegate)
401   Ветка препроцессора — #else
402     Возвращает FDelegateHandle()
```

<a id="sym-1325977"></a>

## UEdGraph::RemovePropertyChangedNotifier

Source/Runtime/Engine/Private/EdGraph/EdGraph.cpp, строка 406 · function

```
void UEdGraph::RemovePropertyChangedNotifier(FDelegateHandle Handle)
```

AST · строки 406–411

```
408 Ветка препроцессора — #if WITH_EDITORONLY_DATA
409   Вызывает PropertyChangedNotifiers.Remove(Handle)
```

<a id="sym-1325978"></a>

## FEdGraphTerminalType::FromPinType

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 36 · function

```
FEdGraphTerminalType FEdGraphTerminalType::FromPinType(const FEdGraphPinType & PinType)
```

AST · строки 36–46

```
38 Объявляет — FEdGraphTerminalType TerminalType;
39 Записывает в TerminalType.TerminalCategory значение PinType.PinCategory
40 Записывает в TerminalType.TerminalSubCategory значение PinType.PinSubCategory
41 Записывает в TerminalType.TerminalSubCategoryObject значение PinType.PinSubCategoryObject
42 Записывает в TerminalType.bTerminalIsConst значение PinType.bIsConst
43 Записывает в TerminalType.bTerminalIsWeakPointer значение PinType.bIsWeakPointer
44 Записывает в TerminalType.bTerminalIsUObjectWrapper значение PinType.bIsUObjectWrapper
45 Возвращает TerminalType
```

<a id="sym-1325979"></a>

## operator <<

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FEdGraphTerminalType & T)
```

Границы Ctags · строки 48–118

```
50 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
51 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
52 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
54 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::PinsStoreFName)
56   Операция — Ar << T.TerminalCategory
57   Операция — Ar << T.TerminalSubCategory
59 Иначе
61   Объявляет — FString TerminalCategoryStr;
62   Операция — Ar << TerminalCategoryStr
64   Если (Ar.UEVer() < VER_UE4_ADDED_SOFT_OBJECT_PATH)
67     Если (TerminalCategoryStr == TEXT("asset"))
69       Записывает в TerminalCategoryStr значение TEXT("softobject")
71     Иначе
71       Если (TerminalCategoryStr == TEXT("assetclass"))
73         Записывает в TerminalCategoryStr значение TEXT("softclass")
77   Записывает в T.TerminalCategory значение *TerminalCategoryStr
79   Объявляет — FString TerminalSubCategoryStr;
80   Операция — Ar << TerminalSubCategoryStr
81   Записывает в T.TerminalSubCategory значение *TerminalSubCategoryStr
86 Если (!Ar.IsObjectReferenceCollector() || Ar.IsModifyingWeakAndStrongReferences() || Ar.IsPersistent())
88   Объявляет — UObject* Object = T.TerminalSubCategoryObject.Get(true);
89   Операция — Ar << Object
90   Если (Ar.IsLoading() || Ar.IsModifyingWeakAndStrongReferences())
92     Записывает в T.TerminalSubCategoryObject значение Object
96 Операция — Ar << T.bTerminalIsConst
97 Операция — Ar << T.bTerminalIsWeakPointer
99 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::PinTypeIncludesUObjectWrapperFlag)
101   Операция — Ar << T.bTerminalIsUObjectWrapper
104 Если (Ar.IsLoading())
106   Объявляет — bool bFixupPinCategories = (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::BlueprintPinsUseRealNumbers) && ((T.TerminalCategory == TEXT("double")) || (T.TerminalCategory == TEXT("float")));
110   Если (bFixupPinCategories)
112     Записывает в T.TerminalCategory значение TEXT("real")
113     Записывает в T.TerminalSubCategory значение TEXT("double")
117 Возвращает Ar
```

<a id="sym-1325980"></a>

## UEdGraphNode::FCreatePinParams::FCreatePinParams

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 123 · function

```
UEdGraphNode::FCreatePinParams::FCreatePinParams(const FEdGraphPinType & PinType)
```

Границы Ctags · строки 123–130

```
129 Пустое тело функции.
```

<a id="sym-1325981"></a>

## UGraphNodeContextMenuContext::UGraphNodeContextMenuContext

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 136 · function

```
UGraphNodeContextMenuContext::UGraphNodeContextMenuContext()
```

AST · строки 136–139

```
136 Инициализирует — : Pin(nullptr)
138 Пустое тело функции.
```

<a id="sym-1325982"></a>

## UGraphNodeContextMenuContext::Init

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 141 · function

```
void UGraphNodeContextMenuContext::Init(const UEdGraph * InGraph,const UEdGraphNode * InNode,const UEdGraphPin * InPin,bool bInDebuggingMode)
```

AST · строки 141–156

```
143 Записывает в Graph значение InGraph
144 Записывает в Node значение InNode
145 Записывает в Pin значение InPin
146 Записывает в bIsDebugging значение bInDebuggingMode
148 Ветка препроцессора — #if WITH_EDITOR
149   Записывает в Blueprint значение FBlueprintEditorUtils::FindBlueprintForGraph(Graph)
152 Если (Pin)
154   Записывает в Node значение Pin->GetOwningNode()
```

<a id="sym-1325983"></a>

## GatherGraphNodeForLocalization

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 162 · function

```
void GatherGraphNodeForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 162–166

```
164 Объявляет — const UEdGraphNode* const GraphNode = CastChecked<UEdGraphNode>(Object);
165 Вызывает GraphNode->GatherForLocalization(PropertyLocalizationDataGatherer, GatherTextFlags)
```

<a id="sym-1325984"></a>

## UEdGraphNode::GatherForLocalization

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 168 · function

```
void UEdGraphNode::GatherForLocalization(FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

AST · строки 168–189

```
172 Объявляет — const FString PathToObject = GetPathName();
173 Перебор — for (const UEdGraphPin* Pin : Pins)
175   Если (!Pin->DefaultTextValue.IsEmpty())
177     Если (Pin->DoesDefaultValueMatchAutogenerated())
179       Вызывает PropertyLocalizationDataGatherer.MarkDefaultTextInstance(Pin->DefaultTextValue)
181     Иначе
183       Вызывает PropertyLocalizationDataGatherer.GatherTextInstance(Pin->DefaultTextValue, FString::Printf(TEXT("%s.%s"), *PathToObject, *Pin->GetName()), /*bIsEditorOnly*/true)
188 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(this, GatherTextFlags)
```

<a id="sym-1325985"></a>

## UEdGraphNode::UEdGraphNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 192 · function

```
UEdGraphNode::UEdGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 192–210

```
193 Инициализирует — : Super(ObjectInitializer) , AdvancedPinDisplay(ENodeAdvancedPins::NoPins) , EnabledState(ENodeEnabledState::Enabled) , bUserSetEnabledState(false) #if WITH_EDITORONLY_DATA , bIsNodeEnabled_DEPRECATED(true) , bCanResizeNode(false) , bUnrelated(false) , bCommentBubblePinned(false) , bCommentBubbleVisible(false) , bCommentBubbleMakeVisible(false)
207 Ветка препроцессора — #if WITH_EDITORONLY_DATA
208   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UEdGraphNode::StaticClass(), &GatherGraphNodeForLocalization);
```

<a id="sym-1325986"></a>

## UEdGraphNode::Serialize

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 212 · function

```
void UEdGraphNode::Serialize(FArchive & Ar)
```

AST · строки 212–263

```
214 Ветка препроцессора — #if WITH_EDITOR
215   Вызывает Ar.UsingCustomVersion(FBlueprintsObjectVersion::GUID)
218 Объявляет — FString StrippedNodeComment;
219 Если (GEdGraphStripNodeComment && Ar.IsCooking())
221   Записывает в StrippedNodeComment значение NodeComment
222   Записывает в NodeComment значение FString()
225 Вызывает Super::Serialize(Ar)
227 Если (StrippedNodeComment.Len() > 0)
229   Записывает в NodeComment значение StrippedNodeComment
232 Ветка препроцессора — #if WITH_EDITOR
233   Если (Ar.IsLoading())
237     Если (!bIsNodeEnabled_DEPRECATED && !bUserSetEnabledState && EnabledState == ENodeEnabledState::Enabled)
239       Записывает в EnabledState значение ENodeEnabledState::Disabled
242     Если (Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
244       Если (Ar.CustomVer(FBlueprintsObjectVersion::GUID) < FBlueprintsObjectVersion::EdGraphPinOptimized)
246         Перебор — for (UEdGraphPin_Deprecated* LegacyPin : DeprecatedPins)
248           Вызывает Ar.Preload(LegacyPin)
249           Если (UEdGraphPin::FindPinCreatedFromDeprecatedPin(LegacyPin) == nullptr)
251             Вызывает UEdGraphPin::CreatePinFromDeprecatedPin(LegacyPin)
258   Если (Ar.CustomVer(FBlueprintsObjectVersion::GUID) >= FBlueprintsObjectVersion::EdGraphPinOptimized)
260     Вызывает UEdGraphPin::SerializeAsOwningNode(Ar, Pins)
```

<a id="sym-1325987"></a>

## UEdGraphNode::DeclareCustomVersions

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 266 · function

```
void UEdGraphNode::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

AST · строки 266–270

```
268 Вызывает Super::DeclareCustomVersions(Ar, SpecificSubclass)
269 Вызывает UEdGraphPin::DeclarePinCustomVersions(Ar)
```

<a id="sym-1325988"></a>

## UEdGraphNode::GetCanRenameNode

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 274 · function

```
bool UEdGraphNode::GetCanRenameNode() const
```

AST · строки 274–281

```
276 Ветка препроцессора — #if WITH_EDITORONLY_DATA
277   Возвращает bCanRenameNode
278   Ветка препроцессора — #else
279     Возвращает false
```

<a id="sym-1325989"></a>

## UEdGraphNode::GetPropertyNameAndValueForDiff

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 285 · function

```
FString UEdGraphNode::GetPropertyNameAndValueForDiff(const FProperty * Prop,const uint8 * PropertyAddr) const
```

AST · строки 285–301

```
287 Объявляет — FString ExportedStringValue;
288 Если (const FFloatProperty* FloatProp = CastField<const FFloatProperty>(Prop))
291   Объявляет — const float FloatValue = FloatProp->GetPropertyValue(PropertyAddr);
292   Записывает в ExportedStringValue значение FString::SanitizeFloat(FloatValue)
294 Иначе
296   Вызывает Prop->ExportTextItem_Direct(ExportedStringValue, PropertyAddr, NULL, NULL, PPF_PropertyWindow, NULL)
299 Объявляет — const bool bIsBool = Prop->IsA(FBoolProperty::StaticClass());
300 Возвращает FString::Printf(TEXT("%s: %s"), *FName::NameToDisplayString(Prop->GetName(), bIsBool), *ExportedStringValue)
```

<a id="sym-1325990"></a>

## UEdGraphNode::DiffProperties

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 304 · function

```
void UEdGraphNode::DiffProperties(UClass * StructA,UClass * StructB,UObject * DataA,UObject * DataB,FDiffResults & Results,FDiffSingleResult & Diff) const
```

AST · строки 304–314

```
307 Объявляет — UClass* ClassToViewAs = StructA;
308 Цикл с условием — while (!DataB->IsA(ClassToViewAs))
310   Записывает в ClassToViewAs значение ClassToViewAs->GetSuperClass()
313 Вызывает DiffProperties(ClassToViewAs, ClassToViewAs, (uint8*)DataA, (uint8*)DataB, Results, Diff)
```

<a id="sym-1325991"></a>

## UEdGraphNode::DiffProperties

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 316 · function

```
void UEdGraphNode::DiffProperties(UStruct * StructA,UStruct * StructB,uint8 * DataA,uint8 * DataB,FDiffResults & Results,FDiffSingleResult & Diff) const
```

AST · строки 316–382

```
319 Цикл — for (TFieldIterator<FProperty> PropertyIt(StructA, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
321   Объявляет — FProperty* Prop = *PropertyIt;
322   Объявляет — FProperty* PropB = StructB->FindPropertyByName(Prop->GetFName());
324   Если (!PropB || Prop->GetClass() != PropB->GetClass())
327     Переходит к следующей итерации — continue;
330   Объявляет — auto ShouldSkipProperty = [](const FProperty& Prop) { // if the property is an inner property (e.g. for a container) then use the outer property for visibility: const FProperty* PropertyToTest = &Prop; const FProperty* Owner = Prop.GetOwnerProperty(); if(Owner) { PropertyToTest = Owner; } return !PropertyToTest->HasAnyPropertyFlags(CPF_Edit | CPF_BlueprintVisible) || PropertyToTest->HasAnyPropertyFlags(CPF_Transient) || PropertyToTest->HasAnyPropertyFlags(CPF_DisableEditOnInstance) || PropertyToTest->IsA(FDelegateProperty::StaticClass()) || PropertyToTest->IsA(FMulticastDelegateProperty::StaticClass()); };
348   Если (ShouldSkipProperty(*Prop))
350     Переходит к следующей итерации — continue;
353   Объявляет — DiffUtils::FDiffParameters ComparisonParameters;
354   Записывает в ComparisonParameters.ShouldIgnorePropertyPredicate значение ShouldSkipProperty
355   Объявляет — TArray<FPropertySoftPath> DifferingSubProperties;
357   Если (!DiffUtils::Identical(FResolvedProperty(DataA, Prop), FResolvedProperty(DataB, PropB), StructA, StructB, ComparisonParameters, DifferingSubProperties))
360     Если (Results.CanStoreResults())
362       Объявляет — TStringBuilder<256> StringBuilder;
363       Цикл — for (int DifferingIndex = 0; DifferingIndex < DifferingSubProperties.Num(); DifferingIndex++)
365         Обновляет StringBuilder операцией += с DifferingSubProperties[DifferingIndex].ToDisplayName()
368       Если (StringBuilder.Len() > 0)
370         Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePropertyWithSubPropertiesFmt", "Property Changed: {0} - {1}"), FText::FromString(Prop->GetName()), FText::FromString(StringBuilder.ToString()))
374       Иначе
376         Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_NodePropertyFmt", "Property Changed: {0}"), FText::FromString(Prop->GetName()))
379     Вызывает Results.Add(Diff)
```

<a id="sym-1325992"></a>

## UEdGraphNode::DiffProperties::__anond9f418a30102

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 331 · function

```
UEdGraphNode::DiffProperties::__anond9f418a30102(const FProperty& Prop)
```

Лямбда AST · строки 331–345

```
330 Захват лямбды — []
333 Объявляет — const FProperty* PropertyToTest = &Prop;
334 Объявляет — const FProperty* Owner = Prop.GetOwnerProperty();
335 Если (Owner)
337   Записывает в PropertyToTest значение Owner
340 Возвращает !PropertyToTest->HasAnyPropertyFlags(CPF_Edit | CPF_BlueprintVisible) || PropertyToTest->HasAnyPropertyFlags(CPF_Transient) || PropertyToTest->HasAnyPropertyFlags(CPF_DisableEditOnInstance) || PropertyToTest->IsA(FDelegateProperty::StaticClass()) || PropertyToTest->IsA(FMulticastDelegateProperty::StaticClass())
```

<a id="sym-1325993"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 384 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(EEdGraphPinDirection Dir,const FEdGraphPinType & InPinType,const FName PinName,int32 Index)
```

AST · строки 384–402

```
386 Объявляет — UEdGraphPin* NewPin = UEdGraphPin::CreatePin(this);
387 Записывает в NewPin->PinName значение PinName
388 Записывает в NewPin->Direction значение Dir
390 Записывает в NewPin->PinType значение InPinType
392 Вызывает Modify(false)
393 Если (Pins.IsValidIndex(Index))
395   Вызывает Pins.Insert(NewPin, Index)
397 Иначе
399   Вызывает Pins.Add(NewPin)
401 Возвращает NewPin
```

<a id="sym-1325994"></a>

## UEdGraphNode::CreatePin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 404 · function

```
UEdGraphPin * UEdGraphNode::CreatePin(const EEdGraphPinDirection Dir,const FName PinCategory,const FName PinSubCategory,UObject * PinSubCategoryObject,const FName PinName,const FCreatePinParams & PinParams)
```

AST · строки 404–410

```
406 Объявляет — FEdGraphPinType PinType(PinCategory, PinSubCategory, PinSubCategoryObject, PinParams.ContainerType, PinParams.bIsReference, PinParams.ValueTerminalType);
407 Записывает в PinType.bIsConst значение PinParams.bIsConst
409 Возвращает CreatePin(Dir, PinType, PinName, PinParams.Index)
```

<a id="sym-1325995"></a>

## UEdGraphNode::FindPin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 412 · function

```
UEdGraphPin * UEdGraphNode::FindPin(const FName PinName,const EEdGraphPinDirection Direction) const
```

AST · строки 412–423

```
414 Перебор — for (UEdGraphPin* Pin : Pins)
416   Если ((Direction == EGPD_MAX || Direction == Pin->Direction) && Pin->PinName == PinName)
418     Возвращает Pin
422 Возвращает nullptr
```

<a id="sym-1325996"></a>

## UEdGraphNode::FindPin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 425 · function

```
UEdGraphPin * UEdGraphNode::FindPin(const TCHAR * const PinName,const EEdGraphPinDirection Direction) const
```

AST · строки 425–429

```
427 Объявляет — const FName PinFName(PinName, FNAME_Find);
428 Возвращает (!PinFName.IsNone() ? FindPin(PinFName, Direction) : nullptr)
```

<a id="sym-1325997"></a>

## UEdGraphNode::FindPinById

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 431 · function

```
UEdGraphPin * UEdGraphNode::FindPinById(const FGuid PinId) const
```

AST · строки 431–442

```
433 Перебор — for (UEdGraphPin* Pin : Pins)
435   Если (Pin->PinId == PinId)
437     Возвращает Pin
441 Возвращает nullptr
```

<a id="sym-1325998"></a>

## UEdGraphNode::FindPinByIdChecked

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 444 · function

```
UEdGraphPin * UEdGraphNode::FindPinByIdChecked(const FGuid PinId) const
```

AST · строки 444–449

```
446 Объявляет — UEdGraphPin* Result = FindPinById(PinId);
447 Вызывает check(Result)
448 Возвращает Result
```

<a id="sym-1325999"></a>

## UEdGraphNode::FindPinByPredicate

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 451 · function

```
UEdGraphPin * UEdGraphNode::FindPinByPredicate(TFunctionRef<bool (UEdGraphPin * InPin)> InFunction) const
```

AST · строки 451–462

```
453 Перебор — for (UEdGraphPin* Pin : Pins)
455   Если (InFunction(Pin))
457     Возвращает Pin
461 Возвращает nullptr
```

<a id="sym-1326000"></a>

## UEdGraphNode::RemovePin

Source/Runtime/Engine/Private/EdGraph/EdGraphNode.cpp, строка 464 · function

```
bool UEdGraphNode::RemovePin(UEdGraphPin * Pin)
```

AST · строки 464–485

```
466 Вызывает check( Pin )
468 Вызывает Modify()
469 Объявляет — UEdGraphPin* RootPin = (Pin->ParentPin != nullptr) ? Pin->ParentPin : Pin;
470 Вызывает RootPin->MarkAsGarbage()
472 Если (Pins.Remove( RootPin ))
475   Перебор — for (UEdGraphPin* ChildPin : RootPin->SubPins)
477     Вызывает Pins.Remove(ChildPin)
478     Вызывает ChildPin->MarkAsGarbage()
480   Вызывает OnPinRemoved(Pin)
481   Возвращает true
484 Возвращает false
```

