# Записи 799001–800000

[По модулям](README.md) · [Предыдущий том](symbols-0799.md) · [Следующий том](symbols-0801.md)

<a id="sym-799001"></a>

## ADisplayClusterLightCardActor::GetRootActorOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 740 · function

```
ADisplayClusterRootActor * ADisplayClusterLightCardActor::GetRootActorOwner() const
```

AST · строки 740–743

```
742 Возвращает StageActorComponent && StageActorComponent->GetRootActor().IsValid() ? StageActorComponent->GetRootActor().Get() : WeakRootActorOwner.Get()
```

<a id="sym-799002"></a>

## ADisplayClusterLightCardActor::GetStageActorComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 745 · function

```
UDisplayClusterStageActorComponent * ADisplayClusterLightCardActor::GetStageActorComponent() const
```

AST · строки 745–748

```
747 Возвращает StageActorComponent
```

<a id="sym-799003"></a>

## ADisplayClusterLightCardActor::AddToLightCardLayer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 750 · function

```
void ADisplayClusterLightCardActor::AddToLightCardLayer(ADisplayClusterRootActor * InRootActor)
```

Передаёт управление AddToRootActor с аргументами InRootActor. Сам вызов записан как отдельная инструкция.

AST · строки 750–753

```
752 Вызывает AddToRootActor(InRootActor)
```

<a id="sym-799004"></a>

## ADisplayClusterLightCardActor::AddToRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 755 · function

```
void ADisplayClusterLightCardActor::AddToRootActor(ADisplayClusterRootActor * InRootActor)
```

AST · строки 755–795

```
757 Вызывает check(InRootActor)
759 Ветка препроцессора — #if WITH_EDITOR
760   Вызывает Modify()
764 Если (IsUVActor())
766   Объявляет — TSet<ADisplayClusterLightCardActor*> LightCards;
767   Вызывает UDisplayClusterBlueprintLib::FindLightCardsForRootActor(InRootActor, LightCards)
769   Объявляет — int32 HighestPriority = MIN_int32;
770   Объявляет — bool bExistingPrioritiesFound = false;
772   Перебор — for (const ADisplayClusterLightCardActor* LightCard : LightCards)
774     Если (LightCard->IsUVActor())
776       Если (LightCard->LightCardComponent->TranslucencySortPriority > HighestPriority)
778         Записывает в HighestPriority значение LightCard->LightCardComponent->TranslucencySortPriority
780       Записывает в bExistingPrioritiesFound значение true
784   Если (bExistingPrioritiesFound)
787     Записывает в LightCardComponent->TranslucencySortPriority значение HighestPriority < MAX_int32 ? HighestPriority + 1 : HighestPriority
791 Ветка препроцессора — #if WITH_EDITOR
792   Вызывает StageActorComponent->Modify()
794 Вызывает StageActorComponent->SetRootActor(InRootActor)
```

<a id="sym-799005"></a>

## ADisplayClusterLightCardActor::RemoveFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 797 · function

```
void ADisplayClusterLightCardActor::RemoveFromRootActor()
```

AST · строки 797–827

```
799 Ветка препроцессора — #if WITH_EDITOR
800   Вызывает Modify()
804 Если (ADisplayClusterRootActor* RootActorOwner = GetRootActorOwner())
807   Вызывает RemoveFromRootActorList(RootActorOwner)
809 Иначе
812   Если (const UWorld* World = GetWorld())
814     Цикл — for (TActorIterator<ADisplayClusterRootActor> Iter(World); Iter; ++Iter)
816       Вызывает RemoveFromRootActorList(*Iter)
821 Если (StageActorComponent)
823   Вызывает StageActorComponent->SetRootActor(nullptr)
826 Вызывает WeakRootActorOwner.Reset()
```

<a id="sym-799006"></a>

## ADisplayClusterLightCardActor::UpdateStageActorTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 829 · function

```
void ADisplayClusterLightCardActor::UpdateStageActorTransform()
```

AST · строки 829–859

```
833 Если (bIsUVLightCard)
835   Записывает в MainSpringArmComponent->TargetArmLength значение 0.0f
836   Вызывает MainSpringArmComponent->SetRelativeRotation(FRotator(0.0, 180.0, 0.0))
843   Объявляет — constexpr float DistanceFactor = 0.99f;
845   Вызывает LightCardTransformerComponent->SetWorldLocation(FVector(DistanceFactor * UVPlaneDefaultDistance, -UVPlaneDefaultSize * (0.5 - UVCoordinates.X), UVPlaneDefaultSize * (0.5 - UVCoordinates.Y)))
846   Вызывает LightCardTransformerComponent->SetWorldRotation(FVector(-1, 0, 0).Rotation())
847   Вызывает LightCardTransformerComponent->SetWorldScale3D(FVector::OneVector)
849 Иначе
851   Записывает в MainSpringArmComponent->TargetArmLength значение DistanceFromCenter + RadialOffset
852   Вызывает MainSpringArmComponent->SetRelativeRotation(FRotator(-Latitude, Longitude, 0.0))
855 Объявляет — FRotator LightCardOrientation = FRotator(-Pitch, Yaw, Spin);
857 Вызывает LightCardComponent->SetRelativeRotation((LightCardOrientation.Quaternion() * PlaneMeshRotation.Quaternion()).Rotator())
858 Вызывает LightCardComponent->SetRelativeScale3D(FVector(Scale, 1.f))
```

<a id="sym-799007"></a>

## ADisplayClusterLightCardActor::GetStageActorTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 861 · function

```
FTransform ADisplayClusterLightCardActor::GetStageActorTransform(bool bRemoveOrigin) const
```

AST · строки 861–884

```
863 Объявляет — FTransform Transform;
865 Объявляет — const FVector ForwardVector = (GetActorRotation().Quaternion() * FRotator(-Latitude, Longitude, 0.0).Quaternion()).RotateVector(-FVector::ForwardVector);
866 Объявляет — constexpr float DistanceFactor = 0.99f;
867 Объявляет — FVector Position = bIsUVLightCard ? FVector(DistanceFactor * UVPlaneDefaultDistance, -UVPlaneDefaultSize * (0.5 - UVCoordinates.X), UVPlaneDefaultSize * (0.5 - UVCoordinates.Y)) : GetActorLocation() + DistanceFromCenter * ForwardVector;
871 Если (bRemoveOrigin)
873   Обновляет Position операцией -= с GetActorLocation()
875 Вызывает Transform.SetLocation(MoveTemp(Position))
879 Объявляет — const FQuat LightCardOrientation = LightCardComponent->GetComponentQuat() * PlaneMeshRotation.Quaternion().Inverse();
881 Вызывает Transform.SetRotation(LightCardOrientation)
883 Возвращает Transform
```

<a id="sym-799008"></a>

## ADisplayClusterLightCardActor::GetBoxBounds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 886 · function

```
FBox ADisplayClusterLightCardActor::GetBoxBounds(bool bLocalSpace) const
```

AST · строки 886–898

```
888 Объявляет — FTransform ObjectOrientedTransform;
889 Вызывает ObjectOrientedTransform.SetRotation(PlaneMeshRotation.Quaternion())
891 Если (!bLocalSpace)
893   Вызывает ObjectOrientedTransform.SetTranslation(LightCardComponent->GetComponentLocation())
894   Вызывает ObjectOrientedTransform.SetScale3D(LightCardComponent->GetComponentScale())
897 Возвращает LightCardComponent->CalcBounds(ObjectOrientedTransform).GetBox()
```

<a id="sym-799009"></a>

## ADisplayClusterLightCardActor::SetLongitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 900 · function

```
void ADisplayClusterLightCardActor::SetLongitude(double InValue)
```

Выполняет присваивание Longitude из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 900–903

```
902 Записывает в Longitude значение InValue
```

<a id="sym-799010"></a>

## ADisplayClusterLightCardActor::GetLongitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 905 · function

```
double ADisplayClusterLightCardActor::GetLongitude() const
```

AST · строки 905–908

```
907 Возвращает Longitude
```

<a id="sym-799011"></a>

## ADisplayClusterLightCardActor::SetLatitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 910 · function

```
void ADisplayClusterLightCardActor::SetLatitude(double InValue)
```

Выполняет присваивание Latitude из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 910–913

```
912 Записывает в Latitude значение InValue
```

<a id="sym-799012"></a>

## ADisplayClusterLightCardActor::GetLatitude

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 915 · function

```
double ADisplayClusterLightCardActor::GetLatitude() const
```

AST · строки 915–918

```
917 Возвращает Latitude
```

<a id="sym-799013"></a>

## ADisplayClusterLightCardActor::SetDistanceFromCenter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 920 · function

```
void ADisplayClusterLightCardActor::SetDistanceFromCenter(double InValue)
```

Выполняет присваивание DistanceFromCenter из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 920–923

```
922 Записывает в DistanceFromCenter значение InValue
```

<a id="sym-799014"></a>

## ADisplayClusterLightCardActor::GetDistanceFromCenter

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 925 · function

```
double ADisplayClusterLightCardActor::GetDistanceFromCenter() const
```

AST · строки 925–928

```
927 Возвращает DistanceFromCenter
```

<a id="sym-799015"></a>

## ADisplayClusterLightCardActor::SetSpin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 930 · function

```
void ADisplayClusterLightCardActor::SetSpin(double InValue)
```

Выполняет присваивание Spin из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 930–933

```
932 Записывает в Spin значение InValue
```

<a id="sym-799016"></a>

## ADisplayClusterLightCardActor::SetPitch

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 935 · function

```
void ADisplayClusterLightCardActor::SetPitch(double InValue)
```

Выполняет присваивание Pitch из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 935–938

```
937 Записывает в Pitch значение InValue
```

<a id="sym-799017"></a>

## ADisplayClusterLightCardActor::GetSpin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 940 · function

```
double ADisplayClusterLightCardActor::GetSpin() const
```

AST · строки 940–943

```
942 Возвращает Spin
```

<a id="sym-799018"></a>

## ADisplayClusterLightCardActor::GetPitch

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 945 · function

```
double ADisplayClusterLightCardActor::GetPitch() const
```

AST · строки 945–948

```
947 Возвращает Pitch
```

<a id="sym-799019"></a>

## ADisplayClusterLightCardActor::SetYaw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 950 · function

```
void ADisplayClusterLightCardActor::SetYaw(double InValue)
```

Выполняет присваивание Yaw из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 950–953

```
952 Записывает в Yaw значение InValue
```

<a id="sym-799020"></a>

## ADisplayClusterLightCardActor::GetYaw

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 955 · function

```
double ADisplayClusterLightCardActor::GetYaw() const
```

AST · строки 955–958

```
957 Возвращает Yaw
```

<a id="sym-799021"></a>

## ADisplayClusterLightCardActor::SetRadialOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 960 · function

```
void ADisplayClusterLightCardActor::SetRadialOffset(double InValue)
```

Выполняет присваивание RadialOffset из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 960–963

```
962 Записывает в RadialOffset значение InValue
```

<a id="sym-799022"></a>

## ADisplayClusterLightCardActor::GetRadialOffset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 965 · function

```
double ADisplayClusterLightCardActor::GetRadialOffset() const
```

AST · строки 965–968

```
967 Возвращает RadialOffset
```

<a id="sym-799023"></a>

## ADisplayClusterLightCardActor::IsUVActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 970 · function

```
bool ADisplayClusterLightCardActor::IsUVActor() const
```

AST · строки 970–973

```
972 Возвращает bIsUVLightCard
```

<a id="sym-799024"></a>

## ADisplayClusterLightCardActor::SetOrigin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 975 · function

```
void ADisplayClusterLightCardActor::SetOrigin(const FTransform & InOrigin)
```

AST · строки 975–980

```
977 Вызывает SetActorLocation(InOrigin.GetLocation())
978 Вызывает SetActorRotation(InOrigin.GetRotation())
```

<a id="sym-799025"></a>

## ADisplayClusterLightCardActor::GetOrigin

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 982 · function

```
FTransform ADisplayClusterLightCardActor::GetOrigin() const
```

AST · строки 982–985

```
984 Возвращает {GetActorRotation(), GetActorLocation(), FVector::One()}
```

<a id="sym-799026"></a>

## ADisplayClusterLightCardActor::SetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 987 · function

```
void ADisplayClusterLightCardActor::SetScale(const FVector2D & InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 987–990

```
989 Записывает в Scale значение InScale
```

<a id="sym-799027"></a>

## ADisplayClusterLightCardActor::GetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 992 · function

```
FVector2D ADisplayClusterLightCardActor::GetScale() const
```

AST · строки 992–995

```
994 Возвращает Scale
```

<a id="sym-799028"></a>

## ADisplayClusterLightCardActor::SetUVCoordinates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 997 · function

```
void ADisplayClusterLightCardActor::SetUVCoordinates(const FVector2D & InUVCoordinates)
```

Выполняет присваивание UVCoordinates из InUVCoordinates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 997–1000

```
999 Записывает в UVCoordinates значение InUVCoordinates
```

<a id="sym-799029"></a>

## ADisplayClusterLightCardActor::GetUVCoordinates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1002 · function

```
FVector2D ADisplayClusterLightCardActor::GetUVCoordinates() const
```

AST · строки 1002–1005

```
1004 Возвращает UVCoordinates
```

<a id="sym-799030"></a>

## ADisplayClusterLightCardActor::GetPositionalProperties

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1007 · function

```
void ADisplayClusterLightCardActor::GetPositionalProperties(FPositionalPropertyArray & OutPropertyPairs) const
```

AST · строки 1007–1021

```
1009 Объявляет — void* Container = (void*)(this);
1011 Объявляет — const TSet<FName>& PropertyNames = GetPositionalPropertyNames();
1012 Вызывает OutPropertyPairs.Reserve(PropertyNames.Num())
1014 Перебор — for (const FName& PropertyName : PropertyNames)
1016   Если (FProperty* Property = FindFProperty<FProperty>(GetClass(), PropertyName))
1018     Вызывает OutPropertyPairs.Emplace(Container, Property)
```

<a id="sym-799031"></a>

## ADisplayClusterLightCardActor::CreateComponentsForExtenders

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1023 · function

```
void ADisplayClusterLightCardActor::CreateComponentsForExtenders()
```

AST · строки 1023–1050

```
1025 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1026 Объявляет — const TArray<IDisplayClusterLightCardActorExtender*> Extenders = ModularFeatures.GetModularFeatureImplementations<IDisplayClusterLightCardActorExtender>(IDisplayClusterLightCardActorExtender::ModularFeatureName);
1027 Перебор — for (IDisplayClusterLightCardActorExtender* Extender : Extenders)
1029   Объявляет — UClass* ExtenderComponentClass = Extender->GetAdditionalSubobjectClass().Get();
1030   Объявляет — const FName ExtenderName = Extender->GetExtenderName();
1031   Если (!ensureAlwaysMsgf(ExtenderComponentClass, TEXT("Cannot apply display cluster Extender. Invalid component class.")))
1033     Переходит к следующей итерации — continue;
1035   Иначе
1035     Если (!ensureAlwaysMsgf(!ExtenderName.IsNone(), TEXT("Cannot apply display cluster Extender. Extender name cannot be empty.")))
1037       Переходит к следующей итерации — continue;
1039     Иначе
1039       Если (!ensureAlwaysMsgf(!ExtenderNameToComponentMap.Contains(ExtenderName), TEXT("Cannot apply display cluster Extender. Extender name already in use.")))
1041         Переходит к следующей итерации — continue;
1044   Объявляет — const FName ObjectName = MakeUniqueObjectName(this, ExtenderComponentClass, ExtenderName);
1045   Объявляет — constexpr bool bIsRequired = false;
1046   Объявляет — constexpr bool bIsTransient = false;
1047   Объявляет — UObject* Component = CreateDefaultSubobject(ObjectName, UActorComponent::StaticClass(), ExtenderComponentClass, bIsRequired, bIsTransient);
1048   Вызывает ExtenderNameToComponentMap.Add(ExtenderName, CastChecked<UActorComponent>(Component))
```

<a id="sym-799032"></a>

## ADisplayClusterLightCardActor::CleanUpComponentsForExtenders

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1052 · function

```
void ADisplayClusterLightCardActor::CleanUpComponentsForExtenders()
```

AST · строки 1052–1069

```
1054 Объявляет — TArray<FName> AvailableExtenders;
1055 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1056 Объявляет — const TArray<IDisplayClusterLightCardActorExtender*> Extenders = ModularFeatures.GetModularFeatureImplementations<IDisplayClusterLightCardActorExtender>(IDisplayClusterLightCardActorExtender::ModularFeatureName);
1057 Перебор — for (IDisplayClusterLightCardActorExtender* Extender : Extenders)
1059   Вызывает AvailableExtenders.Add(Extender->GetExtenderName())
1061 Объявляет — const TMap<FName, TObjectPtr<UActorComponent>> CachedExtenderNameToComponentMap(ExtenderNameToComponentMap);
1062 Перебор — for (const TTuple<FName, TObjectPtr<UActorComponent>>& ExtenderNameToComponentPair : CachedExtenderNameToComponentMap)
1064   Если (!AvailableExtenders.Contains(ExtenderNameToComponentPair.Key))
1066     Вызывает ExtenderNameToComponentMap.Remove(ExtenderNameToComponentPair.Key)
```

<a id="sym-799033"></a>

## ADisplayClusterLightCardActor::RemoveFromRootActorList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1071 · function

```
void ADisplayClusterLightCardActor::RemoveFromRootActorList(ADisplayClusterRootActor * RootActor)
```

AST · строки 1071–1088

```
1073 Если (!RootActor)
1075   Завершает вызов без значения
1078 Если (UDisplayClusterConfigurationData* CurrentData = RootActor->GetConfigData())
1080   Цикл — for (auto Iter = CurrentData->StageSettings.Lightcard.ShowOnlyList.Actors.CreateIterator(); Iter; ++Iter)
1082     Если (Iter->Get() == this)
1084       Вызывает Iter.RemoveCurrent()
```

<a id="sym-799034"></a>

## ADisplayClusterLightCardActor::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterLightCardActor.cpp, строка 1091 · function

```
void ADisplayClusterLightCardActor::OnLevelActorDeleted(AActor * DeletedActor)
```

AST · строки 1091–1098

```
1093 Объявляет — ADisplayClusterRootActor* RootActorOwner = GetRootActorOwner();
1094 Если (DeletedActor && RootActorOwner && StageActorComponent && Cast<ADisplayClusterRootActor>(DeletedActor) == RootActorOwner)
1096   Вызывает RemoveFromRootActor()
```

<a id="sym-799035"></a>

## UDisplayClusterOriginComponent::UDisplayClusterOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 11 · function

```
UDisplayClusterOriginComponent::UDisplayClusterOriginComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–26

```
12 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bEnableGizmo(true) , BaseGizmoScale(FVector(0.1f, 0.1f, 0.1f)) , GizmoScaleMultiplier(1.f)
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (GIsEditor && !IsRunningCommandlet())
22     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ProxyMeshRef(TEXT("/nDisplay/Meshes/SM_nDisplayOrigin"));
23     Записывает в ProxyMesh значение ProxyMeshRef.Object
```

<a id="sym-799036"></a>

## UDisplayClusterOriginComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 29 · function

```
void UDisplayClusterOriginComponent::SetVisualizationScale(float Scale)
```

AST · строки 29–33

```
31 Записывает в GizmoScaleMultiplier значение Scale
32 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799037"></a>

## UDisplayClusterOriginComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 35 · function

```
void UDisplayClusterOriginComponent::SetVisualizationEnabled(bool bEnabled)
```

AST · строки 35–39

```
37 Записывает в bEnableGizmo значение bEnabled
38 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799038"></a>

## UDisplayClusterOriginComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 42 · function

```
void UDisplayClusterOriginComponent::OnRegister()
```

AST · строки 42–67

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (GIsEditor && !IsRunningCommandlet())
47     Если (ProxyMeshComponent == nullptr)
49       Записывает в ProxyMeshComponent значение NewObject<UStaticMeshComponent>(this, NAME_None, RF_Transactional | RF_TextExportTransient)
50       Вызывает ProxyMeshComponent->SetupAttachment(this)
51       Вызывает ProxyMeshComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
52       Вызывает ProxyMeshComponent->SetMobility(EComponentMobility::Movable)
53       Вызывает ProxyMeshComponent->SetIsVisualizationComponent(true)
54       Вызывает ProxyMeshComponent->SetStaticMesh(ProxyMesh)
55       Вызывает ProxyMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
56       Записывает в ProxyMeshComponent->bHiddenInGame значение true
57       Записывает в ProxyMeshComponent->CastShadow значение false
58       Записывает в ProxyMeshComponent->CreationMethod значение CreationMethod
59       Вызывает ProxyMeshComponent->RegisterComponentWithWorld(GetWorld())
63   Вызывает RefreshVisualRepresentation()
66 Вызывает Super::OnRegister()
```

<a id="sym-799039"></a>

## UDisplayClusterOriginComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 70 · function

```
void UDisplayClusterOriginComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–75

```
72 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
74 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799040"></a>

## UDisplayClusterOriginComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterOriginComponent.cpp, строка 77 · function

```
void UDisplayClusterOriginComponent::RefreshVisualRepresentation()
```

AST · строки 77–94

```
80 Если (ProxyMeshComponent && ProxyMeshComponent->GetStaticMesh() != ProxyMesh)
82   Вызывает ProxyMeshComponent->SetStaticMesh(ProxyMesh)
84   Записывает в bEnableGizmo значение true
85   Записывает в BaseGizmoScale значение FVector::OneVector
86   Записывает в GizmoScaleMultiplier значение 1.f
89 Если (ProxyMeshComponent)
91   Вызывает ProxyMeshComponent->SetVisibility(bEnableGizmo)
92   Вызывает ProxyMeshComponent->SetWorldScale3D(BaseGizmoScale * GizmoScaleMultiplier)
```

<a id="sym-799041"></a>

## UE::DisplayCluster::PreviewShareComponent::FViewportData::FViewportData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 38 · function

```
UE::DisplayCluster::PreviewShareComponent::FViewportData::FViewportData(const FString & NodeId,const FString & ViewportId,UDisplayClusterConfigurationViewport * Viewport)
```

AST · строки 38–42

```
39 Инициализирует — : NodeId(NodeId) , ViewportId(ViewportId) , Viewport(Viewport)
42 Пустое тело функции.
```

<a id="sym-799042"></a>

## UE::DisplayCluster::PreviewShareComponent::GetConfigViewportsFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 46 · function

```
TArray<FViewportData> UE::DisplayCluster::PreviewShareComponent::GetConfigViewportsFromRootActor(const ADisplayClusterRootActor * RootActor)
```

AST · строки 46–86

```
48 Объявляет — TArray<FViewportData> ViewportDatas;
50 Если (!RootActor)
52   Возвращает ViewportDatas
55 Объявляет — UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData();
57 Если (!ConfigData || !ConfigData->Cluster)
59   Возвращает ViewportDatas
62 Перебор — for (const auto& NodeElem : ConfigData->Cluster->Nodes)
64   Если (!NodeElem.Value)
66     Переходит к следующей итерации — continue;
69   Перебор — for (const auto& ViewportElem : NodeElem.Value->Viewports)
71     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> Viewport = ViewportElem.Value;
73     Если (!Viewport)
75       Переходит к следующей итерации — continue;
78     Объявляет — const FString& NodeId = NodeElem.Key;
79     Объявляет — const FString& ViewportId = ViewportElem.Key;
81     Вызывает ViewportDatas.Emplace(NodeId, ViewportId, Viewport)
85 Возвращает ViewportDatas
```

<a id="sym-799043"></a>

## UE::DisplayCluster::PreviewShareComponent::GetViewportFromDCRA

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 89 · function

```
UDisplayClusterConfigurationViewport * UE::DisplayCluster::PreviewShareComponent::GetViewportFromDCRA(ADisplayClusterRootActor * RootActor,const FString & NodeId,const FString & ViewportId)
```

AST · строки 89–125

```
91 Если (!RootActor)
93   Возвращает nullptr
96 Объявляет — UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData();
98 Если (!ConfigData)
100   Возвращает nullptr
103 Объявляет — const TObjectPtr<UDisplayClusterConfigurationClusterNode>* NodePtr = ConfigData->Cluster->Nodes.Find(NodeId);
105 Если (!NodePtr)
107   Возвращает nullptr
110 Объявляет — const UDisplayClusterConfigurationClusterNode* Node = *NodePtr;
112 Если (!Node)
114   Возвращает nullptr
117 Объявляет — const TObjectPtr<UDisplayClusterConfigurationViewport>* ViewportPtr = Node->Viewports.Find(ViewportId);
119 Если (!ViewportPtr)
121   Возвращает nullptr
124 Возвращает *ViewportPtr
```

<a id="sym-799044"></a>

## UE::DisplayCluster::PreviewShareComponent::RemoveExternalMapReferences

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 127 · function

```
void UE::DisplayCluster::PreviewShareComponent::RemoveExternalMapReferences(ADisplayClusterRootActor * RootActor)
```

AST · строки 127–163

```
133 Если (!RootActor)
135   Завершает вызов без значения
138 Объявляет — const UPackage* RootActorPackage = RootActor->GetPackage();
140 Если (!RootActorPackage)
142   Завершает вызов без значения
145 Перебор — for (const FViewportData& ViewportData : GetConfigViewportsFromRootActor(RootActor))
147   Если (ViewportData.Viewport->RenderSettings.Replace.SourceTexture)
149     Объявляет — const UPackage* TexturePackage = ViewportData.Viewport->RenderSettings.Replace.SourceTexture->GetPackage();
151     Если (TexturePackage && TexturePackage->ContainsMap() && (TexturePackage != RootActorPackage))
153       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Removing unexpected external reference to texture package '%ls', a map different to the owning RootActor package '%ls'", *TexturePackage->GetName(), *RootActorPackage->GetName() )
159       Записывает в ViewportData.Viewport->RenderSettings.Replace.SourceTexture значение nullptr
```

<a id="sym-799045"></a>

## UDisplayClusterPreviewShareComponent::UDisplayClusterPreviewShareComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 166 · function

```
UDisplayClusterPreviewShareComponent::UDisplayClusterPreviewShareComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 166–172

```
167 Инициализирует — : Super(ObjectInitializer)
169 Записывает в PrimaryComponentTick.bCanEverTick значение true
170 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
171 Вызывает SetTickEnable(false)
```

<a id="sym-799046"></a>

## UDisplayClusterPreviewShareComponent::AllowedToShare

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 174 · function

```
bool UDisplayClusterPreviewShareComponent::AllowedToShare() const
```

AST · строки 174–208

```
177 Если (HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
179   Возвращает false
184 Объявляет — UWorld* World = GetWorld();
186 Если (!World)
188   Возвращает false
191 Если (World->IsPreviewWorld())
193   Возвращает false
198 Объявляет — IDisplayCluster& Display = IDisplayCluster::Get();
199 Объявляет — IDisplayClusterGameManager* GameMgr = Display.GetGameMgr();
201 Если (GameMgr && GameMgr->GetRootActor() == GetOwner())
203   Возвращает false
207 Возвращает true
```

<a id="sym-799047"></a>

## UDisplayClusterPreviewShareComponent::ModeChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 210 · function

```
void UDisplayClusterPreviewShareComponent::ModeChanged()
```

AST · строки 210–240

```
213 Если (!AllowedToShare())
215   Записывает в Mode значение EDisplayClusterPreviewShareMode::None
219 Вызывает CloseAllMedia()
222 Вызывает RestoreDefaultPreviewSettings()
225 Вызывает RestoreRootActorOriginalSettings()
227 Выбор ветви — switch (Mode)
229   Ветка EDisplayClusterPreviewShareMode::PullActor
230   Ветка EDisplayClusterPreviewShareMode::Send
231   Ветка EDisplayClusterPreviewShareMode::Receive
232     Вызывает SetTickEnable(true)
233     Выходит из ближайшего цикла или switch — break;
235   Ветка default
237     Вызывает SetTickEnable(false)
238     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799048"></a>

## UDisplayClusterPreviewShareComponent::SetTickEnable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 242 · function

```
void UDisplayClusterPreviewShareComponent::SetTickEnable(const bool bEnable)
```

AST · строки 242–246

```
244 Записывает в bTickInEditor значение bEnable
245 Вызывает PrimaryComponentTick.SetTickFunctionEnable(bEnable)
```

<a id="sym-799049"></a>

## UDisplayClusterPreviewShareComponent::RestoreRootActorOriginalSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 248 · function

```
void UDisplayClusterPreviewShareComponent::RestoreRootActorOriginalSettings()
```

AST · строки 248–294

```
250 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
252 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
254 Если (!RootActor)
256   Завершает вызов без значения
259 Если (OriginalSourceTextures.IsEmpty() && OriginalTextureReplaces.IsEmpty())
261   Завершает вызов без значения
265 Перебор — for (const FViewportData& ViewportData : GetConfigViewportsFromRootActor(RootActor))
267   Вызывает check(ViewportData.Viewport)
269   Объявляет — const FString ViewportKey = GenerateViewportKey(ViewportData.NodeId, ViewportData.ViewportId);
271   Если (bool* BoolPtr = OriginalTextureReplaces.Find(ViewportKey))
273     Записывает в ViewportData.Viewport->RenderSettings.Replace.bAllowReplace значение *BoolPtr
276   Если (TObjectPtr<UTexture>* OriginalTexturePtr = OriginalSourceTextures.Find(ViewportKey))
288     Записывает в ViewportData.Viewport->RenderSettings.Replace.SourceTexture значение *OriginalTexturePtr
292 Вызывает OriginalSourceTextures.Empty()
293 Вызывает OriginalTextureReplaces.Empty()
```

<a id="sym-799050"></a>

## UDisplayClusterPreviewShareComponent::CloseAllMedia

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 296 · function

```
void UDisplayClusterPreviewShareComponent::CloseAllMedia()
```

AST · строки 296–331

```
299 Перебор — for (const TPair<FString, TObjectPtr<UMediaCapture>>& Pair : MediaCaptures)
301   Объявляет — UMediaCapture* MediaCapture = Pair.Value;
303   Если (!IsValid(MediaCapture))
305     Переходит к следующей итерации — continue;
308   Вызывает MediaCapture->StopCapture(false)
311 Перебор — for (const TPair<FString, TObjectPtr<UMediaPlayer>>& Pair : MediaPlayers)
313   Объявляет — UMediaPlayer* MediaPlayer = Pair.Value;
315   Если (!IsValid(MediaPlayer))
317     Переходит к следующей итерации — continue;
320   Вызывает MediaPlayer->Close()
325 Вызывает MediaCaptures.Empty()
326 Вызывает MediaOutputs.Empty()
328 Вызывает MediaSources.Empty()
329 Вызывает MediaPlayers.Empty()
330 Вызывает MediaTextures.Empty()
```

<a id="sym-799051"></a>

## UDisplayClusterPreviewShareComponent::RestoreDefaultPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 333 · function

```
void UDisplayClusterPreviewShareComponent::RestoreDefaultPreviewSettings()
```

AST · строки 333–350

```
336 Вызывает CustomViewportManager.Reset()
339 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
341   Если (IDisplayClusterViewportManager* ViewportManager = RootActor->GetViewportManager())
344     Записывает в RootActor->PreviewSetttingsSource значение EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor
347     Вызывает ViewportManager->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, RootActor)
```

<a id="sym-799052"></a>

## UDisplayClusterPreviewShareComponent::UpdateCustomViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 352 · function

```
bool UDisplayClusterPreviewShareComponent::UpdateCustomViewportManager(const ADisplayClusterRootActor * InSrcRootActor)
```

AST · строки 352–386

```
354 Вызывает check(IsInGameThread())
356 Если (!InSrcRootActor)
359   Возвращает false
362 Если (!CustomViewportManager.IsValid())
364   Записывает в CustomViewportManager значение IDisplayClusterViewportManager::CreateViewportManager()
367 Объявляет — IDisplayClusterViewportConfiguration& CustomConfiguration = CustomViewportManager->GetConfiguration();
370 Вызывает CustomConfiguration.SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, InSrcRootActor)
373 Объявляет — FDisplayClusterViewport_PreviewSettings NewPreviewSettings = InSrcRootActor->GetPreviewSettings(true);
376 Записывает в NewPreviewSettings.bPreviewEnable значение true
377 Записывает в NewPreviewSettings.bEnablePreviewMesh значение false
378 Записывает в NewPreviewSettings.bEnablePreviewEditableMesh значение false
379 Записывает в NewPreviewSettings.bPreviewICVFXFrustums значение false
380 Вызывает CustomConfiguration.SetPreviewSettings(NewPreviewSettings)
383 Вызывает CustomViewportManager->GetViewportManagerPreview().UpdateEntireClusterPreviewRender(true)
385 Возвращает true
```

<a id="sym-799053"></a>

## UDisplayClusterPreviewShareComponent::GenerateViewportKey

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 388 · function

```
FString UDisplayClusterPreviewShareComponent::GenerateViewportKey(const FString & NodeName,const FString & ViewportName) const
```

AST · строки 388–394

```
390 Возвращает FString::Printf(TEXT("%s_%s"), *NodeName, *ViewportName )
```

<a id="sym-799054"></a>

## UDisplayClusterPreviewShareComponent::GenerateMediaUniqueName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 396 · function

```
FString UDisplayClusterPreviewShareComponent::GenerateMediaUniqueName(const FString & ActorName,const FString & UniqueViewportName) const
```

AST · строки 396–402

```
398 Возвращает FString::Printf(TEXT("%s_%s"), UniqueName.IsEmpty() ? *ActorName : *UniqueName, *UniqueViewportName )
```

<a id="sym-799055"></a>

## UDisplayClusterPreviewShareComponent::TickSend

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 404 · function

```
void UDisplayClusterPreviewShareComponent::TickSend()
```

AST · строки 404–538

```
406 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
409 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
410 Если (!UpdateCustomViewportManager(RootActor))
412   Вызывает CloseAllMedia()
413   Вызывает RestoreDefaultPreviewSettings()
415   Завершает вызов без значения
420 Объявляет — TSet<FString> LeftoverViewportKeys;
421 Вызывает MediaOutputs.GetKeys(LeftoverViewportKeys)
423 Перебор — for (const TSharedPtr<IDisplayClusterViewportPreview, ESPMode::ThreadSafe>& ViewportPreviewIt : CustomViewportManager->GetViewportManagerPreview().GetEntireClusterPreviewViewports())
425   Если (!ViewportPreviewIt.IsValid())
427     Переходит к следующей итерации — continue;
431   Объявляет — UTextureRenderTarget2D* PreviewTexture = ViewportPreviewIt->GetPreviewTextureRenderTarget2D();
432   Если (!PreviewTexture)
434     Переходит к следующей итерации — continue;
439   Объявляет — const FString ViewportKey = GenerateViewportKey( ViewportPreviewIt->GetClusterNodeId(), ViewportPreviewIt->GetId() );
444   Вызывает LeftoverViewportKeys.Remove(ViewportKey)
448   Объявляет — USharedMemoryMediaOutput* MediaOutput = nullptr;
450   Если (TObjectPtr<UMediaOutput>* MediaOutputPtr = MediaOutputs.Find(ViewportKey))
452     Записывает в MediaOutput значение Cast<USharedMemoryMediaOutput>(*MediaOutputPtr)
456   Если (!MediaOutput)
459     Записывает в MediaOutput значение NewObject<USharedMemoryMediaOutput>(GetTransientPackage(), USharedMemoryMediaOutput::StaticClass())
461     Записывает в MediaOutput->UniqueName значение GenerateMediaUniqueName( RootActor->GetActorNameOrLabel(), ViewportKey )
467     Объявляет — UMediaCapture* MediaCapture = MediaOutput->CreateMediaCapture();
468     Вызывает check(MediaCapture)
470     Вызывает MediaCapture->SetMediaOutput(MediaOutput)
475     Объявляет — FMediaCaptureOptions MediaCaptureOptions;
476     Записывает в MediaCaptureOptions.NumberOfFramesToCapture значение -1
477     Записывает в MediaCaptureOptions.bAutoRestartOnSourceSizeChange значение true
478     Записывает в MediaCaptureOptions.bSkipFrameWhenRunningExpensiveTasks значение false
479     Записывает в MediaCaptureOptions.OverrunAction значение EMediaCaptureOverrunAction::Skip
481     Объявляет — const bool bCaptureStarted = MediaCapture->CaptureTextureRenderTarget2D(PreviewTexture, MediaCaptureOptions);
483     Если (bCaptureStarted)
485       Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Started media capture for viewport '%ls'", *MediaOutput->UniqueName)
487     Иначе
489       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Couldn't start media capture for viewport '%ls'", *MediaOutput->UniqueName)
492     Вызывает MediaOutputs.Add(ViewportKey, MediaOutput)
493     Вызывает MediaCaptures.Add(ViewportKey, MediaCapture)
500 Перебор — for (const FString& ViewportKey : LeftoverViewportKeys)
502   Вызывает MediaOutputs.Remove(ViewportKey)
503   Объявляет — UMediaCapture* MediaCapture = MediaCaptures.FindAndRemoveChecked(ViewportKey);
504   Вызывает check(MediaCapture)
505   Вызывает MediaCapture->StopCapture(false /* bAllowPendingFrameToBeProcess */)
510 Объявляет — TArray<FString> StalledCaptureViewportKeys;
512 Перебор — for (const TPair<FString, TObjectPtr<UMediaCapture>>& Pair : MediaCaptures)
514   Объявляет — UMediaCapture* MediaCapture = Pair.Value;
516   Если (!IsValid(MediaCapture))
518     Вызывает StalledCaptureViewportKeys.Add(Pair.Key)
519     Переходит к следующей итерации — continue;
522   Если ( MediaCapture->GetState() == EMediaCaptureState::Stopped || MediaCapture->GetState() == EMediaCaptureState::Error)
525     Вызывает MediaCapture->StopCapture(false /* bAllowPendingFrameToBeProcess */)
526     Вызывает StalledCaptureViewportKeys.Add(Pair.Key)
527     Переходит к следующей итерации — continue;
531 Перебор — for (const FString& ViewportKey : StalledCaptureViewportKeys)
533   Вызывает MediaCaptures.Remove(ViewportKey)
534   Вызывает MediaOutputs.Remove(ViewportKey)
```

<a id="sym-799056"></a>

## UDisplayClusterPreviewShareComponent::TickPullActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 540 · function

```
void UDisplayClusterPreviewShareComponent::TickPullActor(const bool bUseSourceActorSettings)
```

AST · строки 540–591

```
542 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
544 Объявляет — ADisplayClusterRootActor* SourceRootActor = SourceNDisplayActor.Get();
545 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
546 Объявляет — IDisplayClusterViewportManager* ViewportManager = RootActor ? RootActor->GetViewportManager() : nullptr;
547 Если (!IsValid(SourceRootActor) || !IsValid(RootActor) || RootActor == SourceRootActor || !ViewportManager)
550   Вызывает RestoreDefaultPreviewSettings()
552   Завершает вызов без значения
558 Вызывает ViewportManager->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, SourceRootActor)
561 Объявляет — ADisplayClusterRootActor* PreviewSettingsRootActor = bUseSourceActorSettings ? SourceRootActor : RootActor;
564 Объявляет — FDisplayClusterViewport_PreviewSettings NewPreviewSettings = PreviewSettingsRootActor->GetPreviewSettings(true);
567 Записывает в NewPreviewSettings.DisplayDeviceRootActorType значение bUseSourceActorSettings ? EDisplayClusterRootActorType::Configuration : EDisplayClusterRootActorType::Preview
569 Вызывает ViewportManager->GetConfiguration().SetPreviewSettings(NewPreviewSettings)
572 Записывает в RootActor->PreviewSetttingsSource значение EDisplayClusterConfigurationRootActorPreviewSettingsSource::Configuration
578 Выбор ветви — switch (IcvfxCamerasSyncType)
580   Ветка EDisplayClusterPreviewShareIcvfxSync::PullActor
581     Вызывает SyncIcvxCamerasFromSourceActor(SourceRootActor, RootActor)
582     Выходит из ближайшего цикла или switch — break;
584   Ветка EDisplayClusterPreviewShareIcvfxSync::PushActor
585     Вызывает SyncIcvxCamerasFromSourceActor(RootActor, SourceRootActor)
586     Выходит из ближайшего цикла или switch — break;
588   Ветка default
589     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799057"></a>

## UDisplayClusterPreviewShareComponent::SyncIcvxCamerasFromSourceActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 593 · function

```
void UDisplayClusterPreviewShareComponent::SyncIcvxCamerasFromSourceActor(const ADisplayClusterRootActor * SourceRootActor,const ADisplayClusterRootActor * DstRootActor)
```

AST · строки 593–698

```
595 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
597 Если (!SourceRootActor || !DstRootActor)
599   Завершает вызов без значения
604 Если (DstRootActor == SourceRootActor)
606   Завершает вызов без значения
611 Объявляет — TMap<FString, UDisplayClusterICVFXCameraComponent*> SrcCameraComponentWithId;
613 Перебор — for (UActorComponent* SrcComponent : SourceRootActor->K2_GetComponentsByClass(UDisplayClusterICVFXCameraComponent::StaticClass()))
615   Объявляет — UDisplayClusterICVFXCameraComponent* SrcCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(SrcComponent);
617   Если (!SrcCameraComponent)
619     Переходит к следующей итерации — continue;
622   Вызывает SrcCameraComponentWithId.Add(SrcCameraComponent->GetCameraUniqueId(), SrcCameraComponent)
627 Перебор — for (UActorComponent* DstComponent : DstRootActor->K2_GetComponentsByClass(UDisplayClusterICVFXCameraComponent::StaticClass()))
629   Объявляет — UDisplayClusterICVFXCameraComponent* DstIcvfxCameraComponent = Cast<UDisplayClusterICVFXCameraComponent>(DstComponent);
631   Если (!DstIcvfxCameraComponent)
633     Переходит к следующей итерации — continue;
636   Объявляет — UDisplayClusterICVFXCameraComponent** SrcIcvfxCameraComponentPtr = SrcCameraComponentWithId.Find(DstIcvfxCameraComponent->GetCameraUniqueId());
638   Если (!SrcIcvfxCameraComponentPtr || !*SrcIcvfxCameraComponentPtr)
640     Переходит к следующей итерации — continue;
643   Объявляет — UDisplayClusterICVFXCameraComponent* SrcIcvfxCameraComponent = *SrcIcvfxCameraComponentPtr;
644   Вызывает check(SrcIcvfxCameraComponent)
647   Объявляет — const UCineCameraComponent* SrcCameraComponent = SrcIcvfxCameraComponent->GetActualCineCameraComponent();
648   Вызывает check(SrcCameraComponent)
651   Объявляет — const FTransform SrcCameraToSrcRootActorTransform = SrcCameraComponent->GetComponentTransform().GetRelativeTransform(SourceRootActor->GetTransform());
655   Объявляет — UCineCameraComponent* DstCameraComponent = DstIcvfxCameraComponent->GetActualCineCameraComponent();
657   Объявляет — AActor* DstCameraOwnerActor = DstCameraComponent->GetOwner();
659   Если (!DstCameraOwnerActor)
661     Переходит к следующей итерации — continue;
664   Объявляет — const FTransform DstCameraComponentWorldTransform = SrcCameraToSrcRootActorTransform * DstRootActor->GetTransform();
667   Если (DstCameraOwnerActor->IsA(ACineCameraActor::StaticClass()))
672     Объявляет — const FTransform DstCameraToOwingActorTransform = DstCameraComponent->GetComponentTransform().GetRelativeTransform(DstCameraOwnerActor->GetTransform());
674     Вызывает DstCameraOwnerActor->SetActorTransform(DstCameraToOwingActorTransform.Inverse() * DstCameraComponentWorldTransform)
676   Иначе
679     Вызывает DstCameraComponent->SetWorldTransform(DstCameraComponentWorldTransform)
686   Объявляет — const UCineCameraComponent* SrcCineCameraComponent = Cast<UCineCameraComponent>(SrcCameraComponent);
687   Объявляет — UCineCameraComponent* DstCineCameraComponent = Cast<UCineCameraComponent>(DstCameraComponent);
689   Если (!SrcCineCameraComponent || !DstCineCameraComponent)
691     Переходит к следующей итерации — continue;
694   Записывает в DstCineCameraComponent->Filmback значение SrcCineCameraComponent->Filmback
695   Вызывает DstCineCameraComponent->SetCurrentFocalLength(SrcCineCameraComponent->CurrentFocalLength)
```

<a id="sym-799058"></a>

## UDisplayClusterPreviewShareComponent::TickReceive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 700 · function

```
void UDisplayClusterPreviewShareComponent::TickReceive()
```

AST · строки 700–862

```
702 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
704 Объявляет — ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner());
705 Объявляет — IDisplayClusterViewportManager* ViewportManager = RootActor ? RootActor->GetViewportManager() : nullptr;
706 Если (!ViewportManager)
708   Вызывает CloseAllMedia()
709   Завершает вызов без значения
714 Объявляет — TSet<FString> LeftoverViewportKeys;
715 Вызывает MediaSources.GetKeys(LeftoverViewportKeys)
717 Перебор — for (TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->GetEntireClusterViewports())
719   Если (!ViewportIt.IsValid())
721     Переходит к следующей итерации — continue;
726   Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetViewportFromDCRA(RootActor, ViewportIt->GetClusterNodeId(), ViewportIt->GetId());
728   Если (!Viewport)
730     Переходит к следующей итерации — continue;
735   Объявляет — const FString ViewportKey = GenerateViewportKey( ViewportIt->GetClusterNodeId(), ViewportIt->GetId() );
740   Вызывает LeftoverViewportKeys.Remove(ViewportKey)
744   Объявляет — USharedMemoryMediaSource* MediaSource = nullptr;
746   Если (TObjectPtr<UMediaSource>* MediaOutputPtr = MediaSources.Find(ViewportKey))
748     Записывает в MediaSource значение Cast<USharedMemoryMediaSource>(*MediaOutputPtr)
752   Если (!MediaSource)
755     Записывает в MediaSource значение NewObject<USharedMemoryMediaSource>(GetTransientPackage(), USharedMemoryMediaSource::StaticClass())
757     Записывает в MediaSource->UniqueName значение GenerateMediaUniqueName( RootActor->GetActorNameOrLabel(), ViewportKey )
764     Записывает в MediaSource->Mode значение ESharedMemoryMediaSourceMode::Freerun
768     Объявляет — UMediaPlayer* MediaPlayer = NewObject<UMediaPlayer>();
769     Если (!MediaPlayer)
771       Вызывает UE_LOGF(LogDisplayClusterGame, Error, "Failed to create MediaPlayer")
772       Переходит к следующей итерации — continue;
775     Вызывает MediaPlayer->SetLooping(false)
776     Записывает в MediaPlayer->PlayOnOpen значение false
778     Объявляет — UMediaTexture* MediaTexture = NewObject<UMediaTexture>();
779     Если (!MediaTexture)
781       Вызывает UE_LOGF(LogDisplayClusterGame, Error, "Failed to create MediaTexture")
782       Переходит к следующей итерации — continue;
785     Записывает в MediaTexture->NewStyleOutput значение true
786     Вызывает MediaTexture->SetRenderMode(UMediaTexture::ERenderMode::Default)
787     Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
788     Вызывает MediaTexture->UpdateResource()
792     Если (!OriginalTextureReplaces.Find(ViewportKey))
794       Вызывает OriginalTextureReplaces.Add(ViewportKey, Viewport->RenderSettings.Replace.bAllowReplace)
797     Если (!OriginalSourceTextures.Find(ViewportKey))
799       Вызывает OriginalSourceTextures.Add(ViewportKey, Viewport->RenderSettings.Replace.SourceTexture)
803     Записывает в MediaPlayer->PlayOnOpen значение true
804     Вызывает MediaPlayer->OpenSource(MediaSource)
808     Вызывает MediaSources.Add(ViewportKey, MediaSource)
809     Вызывает MediaPlayers.Add(ViewportKey, MediaPlayer)
810     Вызывает MediaTextures.Add(ViewportKey, MediaTexture)
814   Если (TObjectPtr<UMediaTexture>* MediaTexturePtr = MediaTextures.Find(ViewportKey))
816     Записывает в Viewport->RenderSettings.Replace.bAllowReplace значение true
817     Записывает в Viewport->RenderSettings.Replace.SourceTexture значение *MediaTexturePtr
822 Перебор — for (const FString& ViewportKey : LeftoverViewportKeys)
824   Вызывает MediaSources.Remove(ViewportKey)
826   Объявляет — UMediaPlayer* MediaPlayer = MediaPlayers.FindAndRemoveChecked(ViewportKey);
827   Вызывает check(MediaPlayer)
829   Вызывает MediaPlayer->Close()
831   Вызывает MediaTextures.Remove(ViewportKey)
836 Объявляет — TArray<FString> StalledPlayerViewportKeys;
838 Перебор — for (const TPair<FString, TObjectPtr<UMediaPlayer>>& Pair : MediaPlayers)
840   Объявляет — UMediaPlayer* MediaPlayer = Pair.Value;
842   Если (!IsValid(MediaPlayer))
844     Вызывает StalledPlayerViewportKeys.Add(Pair.Key)
845     Переходит к следующей итерации — continue;
848   Если (MediaPlayer->IsClosed())
850     Вызывает StalledPlayerViewportKeys.Add(Pair.Key)
851     Переходит к следующей итерации — continue;
855 Перебор — for (const FString& ViewportKey : StalledPlayerViewportKeys)
857   Вызывает MediaPlayers.Remove(ViewportKey)
858   Вызывает MediaSources.Remove(ViewportKey)
859   Вызывает MediaTextures.Remove(ViewportKey)
```

<a id="sym-799059"></a>

## UDisplayClusterPreviewShareComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 864 · function

```
void UDisplayClusterPreviewShareComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 864–888

```
866 Выбор ветви — switch (Mode)
868   Ветка EDisplayClusterPreviewShareMode::None
870     Выходит из ближайшего цикла или switch — break;
872   Ветка EDisplayClusterPreviewShareMode::PullActor
874     Вызывает TickPullActor(false)
875     Выходит из ближайшего цикла или switch — break;
877   Ветка EDisplayClusterPreviewShareMode::Send
879     Вызывает TickSend()
880     Выходит из ближайшего цикла или switch — break;
882   Ветка EDisplayClusterPreviewShareMode::Receive
884     Вызывает TickReceive()
885     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799060"></a>

## UDisplayClusterPreviewShareComponent::OnComponentDestroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 890 · function

```
void UDisplayClusterPreviewShareComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 890–908

```
894 Вызывает SetMode(EDisplayClusterPreviewShareMode::None)
896 Ветка препроцессора — #if WITH_EDITOR
897   Если (GIsEditor)
900     Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
902       Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
907 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-799061"></a>

## UDisplayClusterPreviewShareComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 910 · function

```
void UDisplayClusterPreviewShareComponent::OnRegister()
```

AST · строки 910–916

```
912 Вызывает Super::OnRegister()
915 Вызывает ModeChanged()
```

<a id="sym-799062"></a>

## UDisplayClusterPreviewShareComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 918 · function

```
void UDisplayClusterPreviewShareComponent::Serialize(FArchive & Ar)
```

AST · строки 918–935

```
920 Объявляет — using namespace UE::DisplayCluster::PreviewShareComponent;
922 Если (Ar.IsSaving())
927   Если (Mode == EDisplayClusterPreviewShareMode::PullActor)
929     Вызывает RestoreRootActorOriginalSettings()
930     Вызывает RemoveExternalMapReferences(Cast<ADisplayClusterRootActor>(GetOwner()))
934 Вызывает Super::Serialize(Ar)
```

<a id="sym-799063"></a>

## UDisplayClusterPreviewShareComponent::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 937 · function

```
void UDisplayClusterPreviewShareComponent::PostLoad()
```

AST · строки 937–955

```
939 Вызывает Super::PostLoad()
942 Вызывает ModeChanged()
944 Ветка препроцессора — #if WITH_EDITOR
945   Если (GIsEditor)
949     Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
951       Вызывает LevelEditor->OnMapChanged().AddUObject(this, &UDisplayClusterPreviewShareComponent::HandleMapChanged_Editor)
```

<a id="sym-799064"></a>

## UDisplayClusterPreviewShareComponent::SetMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 957 · function

```
void UDisplayClusterPreviewShareComponent::SetMode(EDisplayClusterPreviewShareMode NewMode)
```

AST · строки 957–968

```
960 Если (Mode == NewMode)
962   Завершает вызов без значения
965 Записывает в Mode значение NewMode
967 Вызывает ModeChanged()
```

<a id="sym-799065"></a>

## UDisplayClusterPreviewShareComponent::SetUniqueName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 970 · function

```
void UDisplayClusterPreviewShareComponent::SetUniqueName(const FString & NewUniqueName)
```

AST · строки 970–976

```
972 Записывает в UniqueName значение NewUniqueName.TrimStartAndEnd()
975 Вызывает CloseAllMedia()
```

<a id="sym-799066"></a>

## UDisplayClusterPreviewShareComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 980 · function

```
void UDisplayClusterPreviewShareComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 980–1000

```
982 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
984 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterPreviewShareComponent, Mode))
986   Вызывает ModeChanged()
988 Иначе
988   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterPreviewShareComponent, UniqueName))
991     Записывает в UniqueName значение UniqueName.TrimStartAndEnd()
994     Вызывает CloseAllMedia()
996   Иначе
996     Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterPreviewShareComponent, SourceNDisplayActor))
998       Вызывает ModeChanged()
```

<a id="sym-799067"></a>

## UDisplayClusterPreviewShareComponent::HandleMapChanged_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterPreviewShareComponent.cpp, строка 1002 · function

```
void UDisplayClusterPreviewShareComponent::HandleMapChanged_Editor(UWorld * InWorld,EMapChangeType InMapChangeType)
```

AST · строки 1002–1010

```
1006 Если (Mode == EDisplayClusterPreviewShareMode::PullActor)
1008   Вызывает RestoreRootActorOriginalSettings()
```

<a id="sym-799068"></a>

## UE::DisplayCluster::RootActor::CollectPrimitiveComponentsImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 69 · function

```
void UE::DisplayCluster::RootActor::CollectPrimitiveComponentsImpl(TSet<FPrimitiveComponentId> & OutPrimitives,const TComp * pComp,bool bForceHide=false,const bool bCollectChildrenVisualizationComponent=true)
```

AST с фрагментами · строки 69–98

```
71 Если (const UPrimitiveComponent* PrimComp = Cast<const UPrimitiveComponent>(pComp))
73   Если (PrimComp->bHiddenInGame || bForceHide #if WITH_EDITOR || (GIsEditor && PrimComp->bHiddenInSceneCapture /* We are running as a scene capture for preview */) #endif )
80     Объявляет — const FPrimitiveComponentId CompId = PrimComp->GetPrimitiveSceneId();
81     Вызывает OutPrimitives.Add(CompId)
85 Если (bCollectChildrenVisualizationComponent)
87   Если (const USceneComponent* SceneComp = Cast<const USceneComponent>(pComp))
89     Объявляет — TArray<USceneComponent*> ChildrenComponents;
90     Вызывает SceneComp->GetChildrenComponents(false, ChildrenComponents)
92     Перебор — for (const USceneComponent* CompIt : ChildrenComponents)
94       Вызывает CollectPrimitiveComponentsImpl(OutPrimitives, CompIt, bForceHide, bCollectChildrenVisualizationComponent)
```

<a id="sym-799069"></a>

## UE::DisplayCluster::RootActor::PropagateMediaSettingsFromDefault

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 105 · function

```
void UE::DisplayCluster::RootActor::PropagateMediaSettingsFromDefault(ADisplayClusterRootActor * InstanceDCRA)
```

AST · строки 105–187

```
107 Если (!InstanceDCRA || InstanceDCRA->IsTemplate())
109   Завершает вызов без значения
116 Объявляет — const UDisplayClusterConfigurationData* const ArchetypeConfig = InstanceDCRA->GetDefaultConfigDataFromAsset();
117 Объявляет — const UDisplayClusterConfigurationData* const InstanceConfig = InstanceDCRA->GetConfigData();
119 Если (!IsValid(ArchetypeConfig) || !IsValid(InstanceConfig) || !IsValid(ArchetypeConfig->Cluster) || !IsValid(InstanceConfig->Cluster))
124   Завершает вызов без значения
128 Цикл — for (auto ItNode = InstanceConfig->Cluster->Nodes.CreateIterator(); ItNode; ++ItNode)
130   Объявляет — const FString& NodeName = ItNode.Key();
131   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode> InstanceNode = ItNode.Value();
133   Если (!InstanceNode)
135     Переходит к следующей итерации — continue;
138   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode>* ArchetypeNodePtr = ArchetypeConfig->Cluster->Nodes.Find(NodeName);
140   Если (!ArchetypeNodePtr)
142     Переходит к следующей итерации — continue;
145   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode> ArchetypeNode = *ArchetypeNodePtr;
147   Если (!ArchetypeNode)
149     Переходит к следующей итерации — continue;
153   Записывает в InstanceNode->MediaSettings значение ArchetypeNode->MediaSettings
159   Цикл — for (auto ItViewport = InstanceNode->Viewports.CreateIterator(); ItViewport; ++ItViewport)
161     Объявляет — const FString& ViewportName = ItViewport.Key();
162     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> InstanceViewport = ItViewport.Value();
164     Если (!InstanceViewport)
166       Переходит к следующей итерации — continue;
169     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport>* ArchetypeViewportPtr = ArchetypeNode->Viewports.Find(ViewportName);
171     Если (!ArchetypeViewportPtr)
173       Переходит к следующей итерации — continue;
176     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> ArchetypeViewport = *ArchetypeViewportPtr;
178     Если (!ArchetypeViewport)
180       Переходит к следующей итерации — continue;
184     Записывает в InstanceViewport->RenderSettings.Media значение ArchetypeViewport->RenderSettings.Media
```

<a id="sym-799070"></a>

## ADisplayClusterRootActor::ADisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 193 · function

```
ADisplayClusterRootActor::ADisplayClusterRootActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 193–255

```
194 Инициализирует — : Super(ObjectInitializer) , OperationMode(EDisplayClusterOperationMode::Disabled)
209 Записывает в DisplayClusterRootComponent значение CreateDefaultSubobject<UDisplayClusterOriginComponent>(TEXT("RootComponent"))
210 Вызывает SetRootComponent(DisplayClusterRootComponent)
214 Записывает в SyncTickComponent значение CreateDefaultSubobject<UDisplayClusterSyncTickComponent>(TEXT("DisplayClusterSyncTick"))
216 Записывает в StageGeometryComponent значение CreateDefaultSubobject<UDisplayClusterStageGeometryComponent>(TEXT("DisplayClusterStageGeometry"))
218 Записывает в StageIsosphereComponent значение CreateDefaultSubobject<UDisplayClusterStageIsosphereComponent>(TEXT("DisplayClusterStageIsosphere"))
219 Вызывает StageIsosphereComponent->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
222 Записывает в DefaultViewPoint значение CreateDefaultSubobject<UDisplayClusterCameraComponent>(TEXT("DefaultViewPoint"))
223 Вызывает DefaultViewPoint->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
224 Вызывает DefaultViewPoint->SetRelativeLocation(FVector(0.f, 0.f, 50.f))
226 Записывает в PrimaryActorTick.bCanEverTick значение true
227 Записывает в PrimaryActorTick.TickGroup значение ETickingGroup::TG_PostUpdateWork
229 Записывает в bFindCameraComponentWhenViewTarget значение false
230 Записывает в bReplicates значение false
231 Записывает в SpawnCollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
234 Вызывает SetActorHiddenInGame(true)
237 Ветка препроцессора — #if WITH_EDITORONLY_DATA
238   Записывает в bIsSpatiallyLoaded значение false
242 Записывает в DefaultDisplayDeviceName значение GetInternalDisplayDeviceName()
245 Записывает в BasicDisplayDeviceComponent значение CreateDefaultSubobject<UDisplayClusterDisplayDeviceComponent>(GetInternalDisplayDeviceName())
248 Записывает в LineBatcherComponent значение CreateDefaultSubobject<ULineBatchComponent>(TEXT("LineBatcher"), true)
250 Вызывает ResetEntireClusterPreviewRendering()
252 Ветка препроцессора — #if WITH_EDITOR
253   Вызывает Constructor_Editor()
```

<a id="sym-799071"></a>

## ADisplayClusterRootActor::~ADisplayClusterRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 257 · function

```
ADisplayClusterRootActor::~ADisplayClusterRootActor()
```

AST · строки 257–262

```
259 Ветка препроцессора — #if WITH_EDITOR
260   Вызывает Destructor_Editor()
```

<a id="sym-799072"></a>

## ADisplayClusterRootActor::ResetEntireClusterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 264 · function

```
void ADisplayClusterRootActor::ResetEntireClusterPreviewRendering()
```

AST · строки 264–271

```
266 Если (IDisplayClusterViewportManager* ViewportManager = GetViewportManager())
269   Вызывает ViewportManager->GetViewportManagerPreview().ResetEntireClusterPreviewRendering()
```

<a id="sym-799073"></a>

## ADisplayClusterRootActor::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 273 · function

```
IDisplayClusterViewportManager * ADisplayClusterRootActor::GetViewportManager() const
```

Возвращает результат GetViewportManagerImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает GetViewportManagerImpl()
```

<a id="sym-799074"></a>

## ADisplayClusterRootActor::GetOrCreateViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 278 · function

```
IDisplayClusterViewportManager * ADisplayClusterRootActor::GetOrCreateViewportManager()
```

AST · строки 278–293

```
280 Вызывает check(IsInGameThread())
282 Если (!ViewportManagerPtr.IsValid())
284   Вызывает UE_LOGF(LogDisplayClusterGame, Log, "DCRA '%ls': Create viewport manager.", *GetName())
286   Записывает в ViewportManagerPtr значение IDisplayClusterViewportManager::CreateViewportManager()->ToSharedRef()
289   Вызывает ViewportManagerPtr->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Any, this)
292 Возвращает GetViewportManagerImpl()
```

<a id="sym-799075"></a>

## ADisplayClusterRootActor::GetViewportManagerImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 295 · function

```
FDisplayClusterViewportManager * ADisplayClusterRootActor::GetViewportManagerImpl() const
```

Возвращает результат ViewportManagerPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает ViewportManagerPtr.Get()
```

<a id="sym-799076"></a>

## ADisplayClusterRootActor::GetViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 300 · function

```
IDisplayClusterViewportConfiguration * ADisplayClusterRootActor::GetViewportConfiguration() const
```

AST · строки 300–303

```
302 Возвращает ViewportManagerPtr.IsValid() ? &ViewportManagerPtr->GetConfiguration() : nullptr
```

<a id="sym-799077"></a>

## ADisplayClusterRootActor::RemoveViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 305 · function

```
void ADisplayClusterRootActor::RemoveViewportManager()
```

AST · строки 305–317

```
307 Если (ViewportManagerPtr.IsValid())
309   Вызывает UE_LOGF(LogDisplayClusterGame, Log, "DCRA '%ls': Remove viewport manager.", *GetName())
312   Вызывает ViewportManagerPtr->Release()
315   Вызывает ViewportManagerPtr.Reset()
```

<a id="sym-799078"></a>

## ADisplayClusterRootActor::IsPrimaryRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 319 · function

```
bool ADisplayClusterRootActor::IsPrimaryRootActor() const
```

AST · строки 319–327

```
321 Если (IDisplayCluster::Get().GetGameMgr()->GetRootActor() == this)
323   Возвращает true
326 Возвращает false
```

<a id="sym-799079"></a>

## ADisplayClusterRootActor::IsPrimaryRootActorForPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 329 · function

```
bool ADisplayClusterRootActor::IsPrimaryRootActorForPIE() const
```

AST · строки 329–343

```
331 Ветка препроцессора — #if WITH_EDITOR
333   Если (PreviewNodeId == DisplayClusterConfigurationStrings::gui::preview::PreviewNodeNone)
335     Возвращает false
339   Возвращает IsPrimaryRootActor()
340   Ветка препроцессора — #else
341     Возвращает false
```

<a id="sym-799080"></a>

## ADisplayClusterRootActor::IsRunningPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 345 · function

```
bool ADisplayClusterRootActor::IsRunningPIE() const
```

AST · строки 345–354

```
347 Ветка препроцессора — #if WITH_EDITOR
348   Объявляет — const UWorld* World = GetWorld();
349   Возвращает World && World->IsPlayInEditor()
350   Ветка препроцессора — #else
352     Возвращает false
```

<a id="sym-799081"></a>

## ADisplayClusterRootActor::IsRunningDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 356 · function

```
bool ADisplayClusterRootActor::IsRunningDisplayCluster() const
```

AST · строки 356–364

```
358 Если (OperationMode == EDisplayClusterOperationMode::Cluster || OperationMode == EDisplayClusterOperationMode::Editor)
360   Возвращает true
363 Возвращает false
```

<a id="sym-799082"></a>

## ADisplayClusterRootActor::GetStageSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 366 · function

```
const FDisplayClusterConfigurationICVFX_StageSettings & ADisplayClusterRootActor::GetStageSettings() const
```

Границы Ctags · строки 366–378

```
374 Вызывает checkSlow(CurrentConfigData)
375 Вызывает ensureMsgf(IsValid(CurrentConfigData), TEXT("Found invalid DCRA configuration"))
376 Объявляет — static const FDisplayClusterConfigurationICVFX_StageSettings DummyStageSettings;
377 Возвращает IsValid(CurrentConfigData) ? CurrentConfigData->StageSettings : DummyStageSettings
```

<a id="sym-799083"></a>

## ADisplayClusterRootActor::GetRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 380 · function

```
const FDisplayClusterConfigurationRenderFrame & ADisplayClusterRootActor::GetRenderFrameSettings() const
```

Границы Ctags · строки 380–392

```
388 Вызывает checkSlow(CurrentConfigData)
389 Вызывает ensureMsgf(IsValid(CurrentConfigData), TEXT("Found invalid DCRA configuration"))
390 Объявляет — static const FDisplayClusterConfigurationRenderFrame DummyRenderFrameSettings;
391 Возвращает IsValid(CurrentConfigData) ? CurrentConfigData->RenderFrameSettings : DummyRenderFrameSettings
```

<a id="sym-799084"></a>

## ADisplayClusterRootActor::InitializeFromConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 394 · function

```
void ADisplayClusterRootActor::InitializeFromConfig(UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 394–403

```
396 Если (ConfigData)
399   Вызывает UpdateConfigDataInstance(ConfigData, true)
401   Вызывает BuildHierarchy()
```

<a id="sym-799085"></a>

## ADisplayClusterRootActor::OverrideFromConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 405 · function

```
void ADisplayClusterRootActor::OverrideFromConfig(UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 405–564

```
407 Вызывает check(ConfigData)
408 Вызывает check(ConfigData->Scene)
409 Вызывает check(ConfigData->Cluster)
412 Записывает в CurrentConfigData->Meta значение ConfigData->Meta
413 Записывает в CurrentConfigData->Info значение ConfigData->Info
414 Записывает в CurrentConfigData->CustomParameters значение ConfigData->CustomParameters
415 Записывает в CurrentConfigData->Diagnostics значение ConfigData->Diagnostics
416 Записывает в CurrentConfigData->bFollowLocalPlayerCamera значение ConfigData->bFollowLocalPlayerCamera
417 Записывает в CurrentConfigData->bExitOnEsc значение ConfigData->bExitOnEsc
421 Объявляет — FName SceneName = NAME_None;
423 Если (CurrentConfigData->Scene)
425   Записывает в SceneName значение CurrentConfigData->Scene->GetFName()
427   Объявляет — const FName DeadName = MakeUniqueObjectName(CurrentConfigData, UDisplayClusterConfigurationScene::StaticClass(), "DEAD_DisplayClusterConfigurationScene");
428   Вызывает CurrentConfigData->Scene->Rename(*DeadName.ToString())
431 Записывает в CurrentConfigData->Scene значение DuplicateObject(ConfigData->Scene, CurrentConfigData, SceneName)
435 Если (CurrentConfigData->Cluster)
437   Записывает в CurrentConfigData->Cluster->PrimaryNode значение ConfigData->Cluster->PrimaryNode
438   Записывает в CurrentConfigData->Cluster->Sync значение ConfigData->Cluster->Sync
439   Записывает в CurrentConfigData->Cluster->Network значение ConfigData->Cluster->Network
440   Записывает в CurrentConfigData->Cluster->Failover значение ConfigData->Cluster->Failover
444   Цикл — for (auto CurrentNodeIt = CurrentConfigData->Cluster->Nodes.CreateIterator(); CurrentNodeIt; ++CurrentNodeIt)
446     Если (!ConfigData->Cluster->Nodes.Find(CurrentNodeIt->Key))
448       Вызывает CurrentNodeIt.RemoveCurrent()
454   Цикл — for (auto NewNodeIt = ConfigData->Cluster->Nodes.CreateConstIterator(); NewNodeIt; ++NewNodeIt)
456     Если (!IsValid(NewNodeIt->Value) || NewNodeIt->Key.IsEmpty())
458       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Cluster node '%ls' in the external config was skipped, so its settings were not applied: %ls. " "Recompile and save the nDisplay config to clear this.", *NewNodeIt->Key, !IsValid(NewNodeIt->Value) ? TEXT("the node object could not be resolved") : TEXT("the key is empty"))
464       Переходит к следующей итерации — continue;
470     Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode>* CurrentNodePtr = CurrentConfigData->Cluster->Nodes.Find(NewNodeIt->Key);
471     Если (!CurrentNodePtr || !IsValid(*CurrentNodePtr))
474       Вызывает CurrentConfigData->Cluster->Nodes.Emplace( NewNodeIt->Key, DuplicateObject(NewNodeIt->Value, CurrentConfigData->Cluster, NewNodeIt->Value->GetFName()) )
479       Переходит к следующей итерации — continue;
482     Объявляет — UDisplayClusterConfigurationClusterNode* CurrentNode = *CurrentNodePtr;
483     Вызывает check(CurrentNode)
485     Объявляет — const UDisplayClusterConfigurationClusterNode* NewNode = NewNodeIt->Value;
486     Вызывает check(NewNode)
490     Записывает в CurrentNode->Host значение NewNode->Host
491     Записывает в CurrentNode->bIsSoundEnabled значение NewNode->bIsSoundEnabled
492     Записывает в CurrentNode->bIsFullscreen значение NewNode->bIsFullscreen
493     Записывает в CurrentNode->WindowRect значение NewNode->WindowRect
494     Записывает в CurrentNode->Postprocess значение NewNode->Postprocess
495     Записывает в CurrentNode->OutputRemap значение NewNode->OutputRemap
497     Если (ConfigData->bOverrideViewportsFromExternalConfig)
500       Цикл — for (auto CurrentViewportIt = CurrentNode->Viewports.CreateIterator(); CurrentViewportIt; ++CurrentViewportIt)
502         Если (!NewNode->Viewports.Find(CurrentViewportIt->Key))
504           Вызывает CurrentViewportIt.RemoveCurrent()
509       Цикл — for (auto NewViewportIt = NewNode->Viewports.CreateConstIterator(); NewViewportIt; ++NewViewportIt)
513         Если (!IsValid(NewViewportIt->Value) || NewViewportIt->Key.IsEmpty())
515           Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Viewport '%ls' on cluster node '%ls' in the external config was skipped, so its " "settings were not applied: %ls. Recompile and save the nDisplay config to clear this.", *NewViewportIt->Key, *NewNodeIt->Key, !IsValid(NewViewportIt->Value) ? TEXT("the viewport object could not be resolved") : TEXT("the key is empty"))
521           Переходит к следующей итерации — continue;
526         Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport>* CurrentViewportPtr = CurrentNode->Viewports.Find(NewViewportIt->Key);
527         Если (!CurrentViewportPtr || !IsValid(*CurrentViewportPtr))
530           Вызывает CurrentNode->Viewports.Add( NewViewportIt->Key, DuplicateObject(NewViewportIt->Value, CurrentNode, NewViewportIt->Value->GetFName()) )
534           Переходит к следующей итерации — continue;
537         Объявляет — UDisplayClusterConfigurationViewport* CurrentViewport = *CurrentViewportPtr;
538         Вызывает check(CurrentViewport)
540         Объявляет — const UDisplayClusterConfigurationViewport* NewViewport = NewViewportIt->Value;
541         Вызывает check(NewViewport)
545         Записывает в CurrentViewport->Camera значение NewViewport->Camera
546         Записывает в CurrentViewport->RenderSettings.BufferRatio значение NewViewport->RenderSettings.BufferRatio
547         Записывает в CurrentViewport->GPUIndex значение NewViewport->GPUIndex
548         Записывает в CurrentViewport->Region значение NewViewport->Region
549         Записывает в CurrentViewport->ProjectionPolicy значение NewViewport->ProjectionPolicy
556 Если (ConfigData->bOverrideTransformsFromExternalConfig)
558   Объявляет — TUniquePtr<FDisplayClusterRootActorInitializer> Initializer = MakeUnique<FDisplayClusterRootActorInitializer>();
559   Вызывает Initializer->UpdateComponentTransformsOnly(this, ConfigData)
```

<a id="sym-799086"></a>

## ADisplayClusterRootActor::UpdateConfigDataInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 566 · function

```
void ADisplayClusterRootActor::UpdateConfigDataInstance(UDisplayClusterConfigurationData * ConfigDataTemplate,bool bForceRecreate)
```

AST с фрагментами · строки 566–621

```
568 Если (ConfigDataTemplate == nullptr)
570   Записывает в CurrentConfigData значение nullptr
571   Записывает в ConfigDataName значение TEXT("")
573 Иначе
575   Если (CurrentConfigData == nullptr)
580     Объявляет — const EObjectFlags CommonFlags = RF_Public | RF_Transactional;
582     Записывает в CurrentConfigData значение NewObject<UDisplayClusterConfigurationData>( this, UDisplayClusterConfigurationData::StaticClass(), NAME_None, IsTemplate() ? RF_ArchetypeObject | CommonFlags : CommonFlags, ConfigDataTemplate)
589     Если (CurrentConfigData->Cluster == nullptr)
591       Записывает в CurrentConfigData->Cluster значение NewObject<UDisplayClusterConfigurationCluster>( CurrentConfigData, UDisplayClusterConfigurationCluster::StaticClass(), NAME_None, IsTemplate() ? RF_ArchetypeObject | CommonFlags : CommonFlags)
598     Если (CurrentConfigData->Scene == nullptr)
600       Записывает в CurrentConfigData->Scene значение NewObject<UDisplayClusterConfigurationScene>( CurrentConfigData, UDisplayClusterConfigurationScene::StaticClass(), NAME_None, IsTemplate() ? RF_ArchetypeObject | CommonFlags : CommonFlags)
607   Иначе
607     Если (bForceRecreate)
609       Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
610       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Leaving this enabled for now for the purposes of the aggressive replacement auditing Params.bAggressiveDefaultSubobjectReplacement = true;
613       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Params.bNotifyObjectReplacement = false;
615       Записывает в Params.bDoDelta значение false
616       Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ConfigDataTemplate, CurrentConfigData, Params)
619   Записывает в ConfigDataName значение CurrentConfigData->GetFName()
```

<a id="sym-799087"></a>

## ADisplayClusterRootActor::GetDefaultConfigDataFromAsset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 623 · function

```
UDisplayClusterConfigurationData * ADisplayClusterRootActor::GetDefaultConfigDataFromAsset() const
```

AST · строки 623–636

```
625 Объявляет — UClass* CurrentClass = GetClass();
626 Цикл с условием — while (CurrentClass)
628   Если (UObject* FoundTemplate = Cast<UObject>(CurrentClass->GetDefaultSubobjectByName(ConfigDataName)))
630     Возвращает Cast<UDisplayClusterConfigurationData>(FoundTemplate)
632   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
635 Возвращает nullptr
```

<a id="sym-799088"></a>

## ADisplayClusterRootActor::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 638 · function

```
UDisplayClusterConfigurationData * ADisplayClusterRootActor::GetConfigData() const
```

AST · строки 638–641

```
640 Возвращает CurrentConfigData
```

<a id="sym-799089"></a>

## ADisplayClusterRootActor::IsInnerFrustumEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 643 · function

```
bool ADisplayClusterRootActor::IsInnerFrustumEnabled(const FString & InnerFrustumID) const
```

AST · строки 643–655

```
646 Объявляет — const bool bClusterGlobalInnersEnabled = (CurrentConfigData ? CurrentConfigData->StageSettings.bEnableInnerFrustums : true);
654 Возвращает bClusterGlobalInnersEnabled
```

<a id="sym-799090"></a>

## ADisplayClusterRootActor::GetInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 657 · function

```
int ADisplayClusterRootActor::GetInnerFrustumPriority(const FString & InnerFrustumID) const
```

AST · строки 657–670

```
659 Объявляет — int Order = 100000;
660 Перебор — for (const FDisplayClusterComponentRef& It : InnerFrustumPriority)
662   Если (It.Name.Compare(InnerFrustumID, ESearchCase::IgnoreCase) == 0)
664     Возвращает Order
666   Операция — Order--
669 Возвращает -1
```

<a id="sym-799091"></a>

## ADisplayClusterRootActor::GetTypedPrimitives

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 673 · function

```
void ADisplayClusterRootActor::GetTypedPrimitives(TSet<FPrimitiveComponentId> & OutPrimitives,const TArray<FString> * InCompNames,bool bForceHide,bool bCollectChildrenVisualizationComponent) const
```

AST · строки 673–698

```
675 Объявляет — using namespace UE::DisplayCluster::RootActor;
677 Объявляет — TArray<TComp*> TypedComponents;
678 Вызывает GetComponents<TComp>(TypedComponents, true)
680 Перебор — for (TComp*& CompIt : TypedComponents)
682   Если (CompIt)
684     Если (InCompNames != nullptr)
686       Если (InCompNames->Find(CompIt->GetName()) != INDEX_NONE)
689         Вызывает CollectPrimitiveComponentsImpl(OutPrimitives, CompIt, bForceHide, bCollectChildrenVisualizationComponent)
692     Иначе
694       Вызывает CollectPrimitiveComponentsImpl(OutPrimitives, CompIt, bForceHide, bCollectChildrenVisualizationComponent)
```

<a id="sym-799092"></a>

## ADisplayClusterRootActor::FindPrimitivesByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 700 · function

```
bool ADisplayClusterRootActor::FindPrimitivesByName(const TArray<FString> & InNames,TSet<FPrimitiveComponentId> & OutPrimitives,bool bForceHide)
```

AST · строки 700–705

```
702 Вызывает GetTypedPrimitives<UActorComponent>(OutPrimitives, &InNames, bForceHide, false)
704 Возвращает !OutPrimitives.IsEmpty()
```

<a id="sym-799093"></a>

## ADisplayClusterRootActor::GetHiddenInGamePrimitives

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 708 · function

```
bool ADisplayClusterRootActor::GetHiddenInGamePrimitives(TSet<FPrimitiveComponentId> & OutPrimitives)
```

AST · строки 708–871

```
710 Объявляет — using namespace UE::DisplayCluster::RootActor;
712 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCRootActor_GetHiddenInGamePrimitives)
714 Вызывает check(IsInGameThread())
716 Вызывает OutPrimitives.Empty()
718 Если (CurrentConfigData)
721   Объявляет — TArray<FString> WarpMeshNames;
722   Вызывает CurrentConfigData->GetReferencedMeshNames(WarpMeshNames)
723   Если (WarpMeshNames.Num() > 0)
725     Вызывает GetTypedPrimitives<UStaticMeshComponent>(OutPrimitives, &WarpMeshNames)
726     Вызывает GetTypedPrimitives<UProceduralMeshComponent>(OutPrimitives, &WarpMeshNames)
731 Вызывает GetTypedPrimitives<UDisplayClusterScreenComponent>(OutPrimitives)
733 Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
736   Перебор — for (TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManager->GetEntireClusterViewports())
738     Если (ViewportIt.IsValid())
740       Если (UMeshComponent* PreviewMesh = ViewportIt->GetViewportPreview().GetPreviewMeshComponent())
742         Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(PreviewMesh))
744           Вызывает OutPrimitives.Add(PrimComp->GetPrimitiveSceneId())
748       Если (UMeshComponent* PreviewEditableMesh = ViewportIt->GetViewportPreview().GetPreviewEditableMeshComponent())
750         Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(PreviewEditableMesh))
752           Вызывает OutPrimitives.Add(PrimComp->GetPrimitiveSceneId())
759 Ветка препроцессора — #if WITH_EDITOR
762   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
763   Вызывает GetComponents(PrimitiveComponents)
765   Перебор — for (UPrimitiveComponent* CompIt : PrimitiveComponents)
767     Вызывает CollectPrimitiveComponentsImpl(OutPrimitives, CompIt)
773   Объявляет — const UWorld* CurrentWorld = GetWorld();
775   Если (CurrentWorld && !CurrentWorld->IsGameWorld())
777     Объявляет — TArray<AActor*> Actors;
779     Объявляет — int32 NumActors = 0;
781     Перебор — for (const ULevel* Level : CurrentWorld->GetLevels())
783       Если (Level && Level->bIsVisible)
785         Обновляет NumActors операцией += с Level->Actors.Num()
790     Вызывает Actors.Reserve(NumActors)
793     Перебор — for (const ULevel* Level : CurrentWorld->GetLevels())
795       Если (Level && Level->bIsVisible)
797         Вызывает Actors.Append(Level->Actors)
803     Объявляет — int32 NumIterThreads;
805     Объявляет — constexpr int32 ReservedCores = 4;
806     Объявляет — static const int32 NumberOfCores = FPlatformMisc::NumberOfCores();
808     Записывает в NumIterThreads значение NumberOfCores - ReservedCores
811     Объявляет — constexpr int32 MinActorsPerThread = 64;
812     Записывает в NumIterThreads значение FMath::Min(NumIterThreads, Actors.Num() / MinActorsPerThread)
815     Записывает в NumIterThreads значение FMath::Max(NumIterThreads, 1)
819     Объявляет — TArray<TSet<FPrimitiveComponentId>> PrimitiveComponentsArray;
820     Вызывает PrimitiveComponentsArray.AddDefaulted(NumIterThreads)
823     Вызывает ParallelFor(NumIterThreads, [NumIterThreads, CurrentWorld, &Actors, CurrentRootActor = this, &PrimitiveComponentsArray](int32 Index) { // Using inline allocator for efficiency constexpr int32 MaxExpectedComponentsPerActor = 64; TArray<UPrimitiveComponent*, TInlineAllocator<MaxExpectedComponentsPerActor>> PrimitiveComponents; // The thread index is our starting actor index int32 ActorIdx = Index; while (ActorIdx < Actors.Num()) { const AActor* Actor = Actors[ActorIdx]; // RootActor visibility is already handled by this GetHiddenInGamePrimitives() function. (See the code above.) // The code below is generic for all actor types and hides all primitives without following the DCRA rules used above. if (IsValid(Actor) && Actor != CurrentRootActor) { Actor->GetComponents(PrimitiveComponents); for (UPrimitiveComponent* PrimComp : PrimitiveComponents) { CollectPrimitiveComponentsImpl(PrimitiveComponentsArray[Index], PrimComp, Actor->IsHidden()); } // Empty w/o ever shrinking, for efficiency PrimitiveComponents.Empty(PrimitiveComponents.Max()); } // Jump to every other NumIterThreads actors. ActorIdx += NumIterThreads; } })
856     Перебор — for (const TSet<FPrimitiveComponentId>& PrimitiveComponents : PrimitiveComponentsArray)
858       Вызывает OutPrimitives.Append(PrimitiveComponents)
864 Если (ULineBatchComponent* LineBatch = GetLineBatchComponent())
867   Вызывает CollectPrimitiveComponentsImpl(OutPrimitives, LineBatch, true)
870 Возвращает OutPrimitives.Num() > 0
```

<a id="sym-799094"></a>

## ADisplayClusterRootActor::GetHiddenInGamePrimitives::__anon7b3a50cc0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 824 · function

```
ADisplayClusterRootActor::GetHiddenInGamePrimitives::__anon7b3a50cc0102(int32 Index)
```

Лямбда AST · строки 824–853

```
823 Захват лямбды — [NumIterThreads, CurrentWorld, &Actors, CurrentRootActor = this, &PrimitiveComponentsArray]
826 Объявляет — constexpr int32 MaxExpectedComponentsPerActor = 64;
827 Объявляет — TArray<UPrimitiveComponent*, TInlineAllocator<MaxExpectedComponentsPerActor>> PrimitiveComponents;
830 Объявляет — int32 ActorIdx = Index;
832 Цикл с условием — while (ActorIdx < Actors.Num())
834   Объявляет — const AActor* Actor = Actors[ActorIdx];
838   Если (IsValid(Actor) && Actor != CurrentRootActor)
840     Вызывает Actor->GetComponents(PrimitiveComponents)
841     Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
843       Вызывает CollectPrimitiveComponentsImpl(PrimitiveComponentsArray[Index], PrimComp, Actor->IsHidden())
847     Вызывает PrimitiveComponents.Empty(PrimitiveComponents.Max())
851   Обновляет ActorIdx операцией += с NumIterThreads
```

<a id="sym-799095"></a>

## ADisplayClusterRootActor::InitializeRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 873 · function

```
void ADisplayClusterRootActor::InitializeRootActor()
```

AST · строки 873–902

```
875 Объявляет — const UWorld* World = GetWorld();
877 Если (!World)
879   Завершает вызов без значения
882 Объявляет — bool bIsPIE = false;
884 Если (!CurrentConfigData && !ConfigDataName.IsNone())
887   Вызывает UpdateConfigDataInstance(GetDefaultConfigDataFromAsset())
890 Вызывает StageGeometryComponent->Invalidate()
892 Если (CurrentConfigData)
894   Вызывает BuildHierarchy()
901 Вызывает UE::DisplayCluster::RootActor::PropagateMediaSettingsFromDefault(this)
```

<a id="sym-799096"></a>

## ADisplayClusterRootActor::UpdateProceduralMeshComponentData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 904 · function

```
void ADisplayClusterRootActor::UpdateProceduralMeshComponentData(const UProceduralMeshComponent * InProceduralMeshComponent)
```

AST · строки 904–915

```
906 Вызывает check(IsInGameThread())
908 Если (FDisplayClusterViewportManager* ViewportManager = GetViewportManagerImpl())
910   Объявляет — FName ProceduralComponentName = (InProceduralMeshComponent==nullptr) ? NAME_None : InProceduralMeshComponent->GetFName();
913   Вызывает ViewportManager->MarkComponentGeometryDirty(ProceduralComponentName)
```

<a id="sym-799097"></a>

## ADisplayClusterRootActor::SetPreviewEnablePostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 917 · function

```
void ADisplayClusterRootActor::SetPreviewEnablePostProcess(const bool bNewPreviewEnablePostProcess)
```

AST · строки 917–927

```
919 Ветка препроцессора — #if WITH_EDITOR
920   Если (bNewPreviewEnablePostProcess != bPreviewEnablePostProcess)
922     Записывает в bPreviewEnablePostProcess значение bNewPreviewEnablePostProcess
924     Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-799098"></a>

## ADisplayClusterRootActor::SetPreviewEnableHoldoutComposite

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 929 · function

```
void ADisplayClusterRootActor::SetPreviewEnableHoldoutComposite(const bool bNewPreviewEnableHoldoutComposite)
```

AST · строки 929–939

```
931 Ветка препроцессора — #if WITH_EDITOR
932   Если (bNewPreviewEnableHoldoutComposite != bPreviewEnableHoldoutComposite)
934     Записывает в bPreviewEnableHoldoutComposite значение bNewPreviewEnableHoldoutComposite
936     Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-799099"></a>

## ADisplayClusterRootActor::BuildHierarchy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 941 · function

```
bool ADisplayClusterRootActor::BuildHierarchy()
```

AST · строки 941–956

```
943 Вызывает check(CurrentConfigData)
944 Вызывает check(IsInGameThread())
946 Если (!IsBlueprint())
951   Объявляет — TUniquePtr<FDisplayClusterRootActorInitializer> Initializer = MakeUnique<FDisplayClusterRootActorInitializer>();
952   Вызывает Initializer->Initialize(this, CurrentConfigData)
955 Возвращает true
```

<a id="sym-799100"></a>

## ADisplayClusterRootActor::SetLightCardOwnership

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 958 · function

```
void ADisplayClusterRootActor::SetLightCardOwnership()
```

AST · строки 958–1067

```
960 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCRootActor_SetLightCardOwnership)
962 Если (UDisplayClusterConfigurationData* CurrentData = GetConfigData())
964   Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& LightCardVisibilityList = CurrentData->StageSettings.Lightcard.ShowOnlyList;
965   Вызывает LightCardVisibilityList.AutoAddedActors.Reset()
967   Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> ICVFXComponents;
968   Вызывает GetComponents(ICVFXComponents)
973   Перебор — for (const TSoftObjectPtr<AActor>& Actor : LightCardVisibilityList.Actors)
975     Если (ADisplayClusterLightCardActor* LightCardActor = Actor.IsValid() ? Cast<ADisplayClusterLightCardActor>(Actor.Get()) : nullptr)
977       Вызывает LightCardActor->SetWeakRootActorOwner(this)
981   Перебор — for (UDisplayClusterICVFXCameraComponent* Camera : ICVFXComponents)
983     Объявляет — FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* CameraChromakeyRenderSettings = Camera->CameraSettings.Chromakey.GetWritableChromakeyRenderSettings(GetStageSettings());
984     Если (!CameraChromakeyRenderSettings)
987       Переходит к следующей итерации — continue;
990     Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& ChromakeyCards = CameraChromakeyRenderSettings->ShowOnlyList;
991     Вызывает ChromakeyCards.AutoAddedActors.Reset()
993     Перебор — for (const TSoftObjectPtr<AActor>& Actor : ChromakeyCards.Actors)
995       Если (ADisplayClusterChromakeyCardActor* ChromakeyCardActor = Actor.IsValid() ? Cast<ADisplayClusterChromakeyCardActor>(Actor.Get()) : nullptr)
997         Вызывает ChromakeyCardActor->SetWeakRootActorOwner(this)
1005   Если (const UWorld* World = GetWorld())
1007     Цикл — for (TActorIterator<ADisplayClusterLightCardActor> Iter(World); Iter; ++Iter)
1009       Объявляет — ADisplayClusterLightCardActor* LightCardActor = *Iter;
1010       Если (ADisplayClusterChromakeyCardActor* ChromakeyCardActor = Cast<ADisplayClusterChromakeyCardActor>(LightCardActor))
1012         Перебор — for (UDisplayClusterICVFXCameraComponent* Camera : ICVFXComponents)
1014           Объявляет — FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* CameraChromakeyRenderSettings = Camera->CameraSettings.Chromakey.GetWritableChromakeyRenderSettings(GetStageSettings());
1015           Если (!CameraChromakeyRenderSettings)
1018             Переходит к следующей итерации — continue;
1021           Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& ChromakeyCards = CameraChromakeyRenderSettings->ShowOnlyList;
1023           Объявляет — const UDisplayClusterChromakeyCardStageActorComponent* ChromakeyStageActor = Cast<UDisplayClusterChromakeyCardStageActorComponent>(ChromakeyCardActor->GetStageActorComponent());
1024           Если (ChromakeyStageActor && ChromakeyStageActor->IsReferencedByICVFXCamera(Camera))
1027             Вызывает ChromakeyCards.AutoAddedActors.Add(ChromakeyCardActor)
1029           Иначе
1032             Перебор — for (const FActorLayer& ActorLayer : ChromakeyCards.ActorLayers)
1034               Если (ChromakeyCardActor->Layers.Contains(ActorLayer.Name))
1036                 Вызывает ChromakeyCardActor->SetWeakRootActorOwner(this)
1037                 Выходит из ближайшего цикла или switch — break;
1043       Иначе
1045         Если (LightCardActor->GetStageActorComponent() && LightCardActor->GetStageActorComponent()->GetRootActor() == this)
1049           Вызывает LightCardVisibilityList.AutoAddedActors.Add(LightCardActor)
1051         Иначе
1051           Если (LightCardVisibilityList.ActorLayers.Num() > 0)
1054             Перебор — for (const FActorLayer& ActorLayer : LightCardVisibilityList.ActorLayers)
1056               Если (LightCardActor->Layers.Contains(ActorLayer.Name))
1058                 Вызывает LightCardActor->SetWeakRootActorOwner(this)
1059                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799101"></a>

## ADisplayClusterRootActor::GetFlushPositionAndNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1069 · function

```
bool ADisplayClusterRootActor::GetFlushPositionAndNormal(const FVector & WorldPosition,FVector & OutPosition,FVector & OutNormal)
```

AST · строки 1069–1090

```
1071 Объявляет — const FVector StagePosition = GetCommonViewPoint()->GetComponentLocation();
1072 Объявляет — const FVector Direction = (WorldPosition - StagePosition).GetSafeNormal();
1074 Объявляет — float Distance;
1075 Объявляет — FVector Normal;
1077 Если (StageGeometryComponent->GetStageDistanceAndNormal(Direction, Distance, Normal))
1079   Записывает в OutPosition значение Distance * Direction + GetCommonViewPoint()->GetComponentLocation()
1084   Объявляет — const FMatrix RadialBasis = FRotationMatrix::MakeFromX(Direction);
1085   Записывает в OutNormal значение RadialBasis.TransformVector(Normal)
1086   Возвращает true
1089 Возвращает false
```

<a id="sym-799102"></a>

## ADisplayClusterRootActor::MakeStageActorFlushToWall

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1092 · function

```
bool ADisplayClusterRootActor::MakeStageActorFlushToWall(const TScriptInterface<IDisplayClusterStageActor> & StageActor,double DesiredOffsetFromFlush)
```

AST · строки 1092–1118

```
1094 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCRootActor_MakeStageActorFlushToWall)
1096 Если (StageActor.GetObject() && !StageActor->IsUVActor())
1098   Объявляет — FVector Position;
1099   Объявляет — FVector Normal;
1100   Если (GetFlushPositionAndNormal(StageActor->GetStageActorTransform().GetLocation(), Position, Normal))
1102     Объявляет — const FTransform StageActorTransform = StageActor->GetOrigin();
1103     Объявляет — const FVector LocalPosition = StageActorTransform.InverseTransformPosition(Position);
1104     Объявляет — const FVector LocalNormal = FRotationMatrix::MakeFromX(LocalPosition.GetSafeNormal()).InverseTransformVector(StageActorTransform.InverseTransformVectorNoScale(Normal));
1105     Объявляет — const FRotator Rotation = FRotationMatrix::MakeFromX(-LocalNormal).Rotator();
1106     Объявляет — const float Distance = FMath::Max(FMath::Min(LocalPosition.Length(), StageGeometryComponent->GetStageBoundingRadius()) + DesiredOffsetFromFlush, 0);
1108     Вызывает StageActor->SetDistanceFromCenter(Distance)
1109     Вызывает StageActor->SetPitch(Rotation.Pitch)
1110     Вызывает StageActor->SetYaw(Rotation.Yaw)
1112     Вызывает StageActor->UpdateStageActorTransform()
1113     Возвращает true
1117 Возвращает false
```

<a id="sym-799103"></a>

## ADisplayClusterRootActor::GetDistanceToStageGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1120 · function

```
bool ADisplayClusterRootActor::GetDistanceToStageGeometry(const FVector & WorldPosition,const FVector & WorldDirection,float & OutDistance) const
```

AST · строки 1120–1144

```
1122 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ADisplayClusterRootActor::GetDistanceToStageGeometry)
1124 Если (StageGeometryComponent->IsGeometryMapValid())
1126   Объявляет — FHitResult HitResult;
1129   Объявляет — const float TraceDistance = FVector::Distance(WorldPosition, GetActorLocation()) + StageGeometryComponent->GetStageBoundingRadius();
1130   Объявляет — const FVector TraceEnd = WorldPosition + WorldDirection.GetSafeNormal() * TraceDistance;
1132   Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(DisplayClusterStageTrace), true);
1133   Если (StageIsosphereComponent->LineTraceComponent(HitResult, WorldPosition, TraceEnd, Params))
1135     Записывает в OutDistance значение HitResult.Distance
1136     Возвращает true
1139   Записывает в OutDistance значение 0
1140   Возвращает false
1143 Возвращает false
```

<a id="sym-799104"></a>

## ADisplayClusterRootActor::IsBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1146 · function

```
bool ADisplayClusterRootActor::IsBlueprint() const
```

AST · строки 1146–1157

```
1148 Цикл — for (UClass* Class = GetClass(); Class; Class = Class->GetSuperClass())
1150   Если (Cast<UBlueprintGeneratedClass>(Class) != nullptr)
1152     Возвращает true
1156 Возвращает false
```

<a id="sym-799105"></a>

## ADisplayClusterRootActor::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1159 · function

```
void ADisplayClusterRootActor::BeginPlay()
```

AST · строки 1159–1167

```
1161 Вызывает Super::BeginPlay()
1164 Записывает в OperationMode значение GDisplayCluster->GetOperationMode()
1166 Вызывает InitializeRootActor()
```

<a id="sym-799106"></a>

## ADisplayClusterRootActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1169 · function

```
void ADisplayClusterRootActor::Tick(float DeltaSeconds)
```

AST · строки 1169–1232

```
1172 Записывает в LastDeltaSecondsValue значение DeltaSeconds
1174 Если (ULineBatchComponent* LineBatch = GetLineBatchComponent())
1176   Вызывает LineBatch->Flush()
1181 Объявляет — const bool bIsPrimaryRootActor = IsPrimaryRootActor();
1182 Объявляет — const bool bIsRunningDisplayCluster = IsRunningDisplayCluster();
1183 Если (bIsRunningDisplayCluster && bIsPrimaryRootActor)
1185   Объявляет — UWorld* const CurWorld = GetWorld();
1186   Если (CurWorld && CurrentConfigData)
1188     Объявляет — APlayerController* const CurPlayerController = CurWorld->GetFirstPlayerController();
1189     Если (CurPlayerController)
1192       Если (CurrentConfigData->bFollowLocalPlayerCamera)
1194         Объявляет — APlayerCameraManager* const CurPlayerCameraManager = CurPlayerController->PlayerCameraManager;
1195         Если (CurPlayerCameraManager)
1197           Вызывает SetActorLocationAndRotation(CurPlayerCameraManager->GetCameraLocation(), CurPlayerCameraManager->GetCameraRotation())
1201       Если (CurrentConfigData->bExitOnEsc)
1203         Если (CurPlayerController->WasInputKeyJustPressed(EKeys::Escape))
1205           Вызывает FDisplayClusterAppExit::ExitApplication(FString("Exit on ESC requested"))
1213 Если (OperationMode != EDisplayClusterOperationMode::Disabled && bIsPrimaryRootActor)
1215   Объявляет — static const TConsoleVariableData<int32>* const InstancedStereoCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.InstancedStereo"));
1216   Если (InstancedStereoCVar)
1218     Объявляет — const bool bIsInstancedStereoRequested = (InstancedStereoCVar->GetValueOnGameThread() != 0);
1219     Если (bIsInstancedStereoRequested)
1221       Вызывает UE_LOGF(LogDisplayClusterGame, Error, "Instanced stereo was requested. nDisplay doesn't support instanced stereo so far.")
1222       Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.f, FColor::Red, TEXT("nDisplay doesn't support instanced stereo"))
1227 Вызывает TickPreviewRenderer()
1229 Вызывает SetLightCardOwnership()
1231 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-799107"></a>

## ADisplayClusterRootActor::PreparePreviewRendererSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1234 · function

```
bool ADisplayClusterRootActor::PreparePreviewRendererSettings(FDisplayClusterViewport_PreviewSettings & OutPreviewSettings) const
```

AST · строки 1234–1319

```
1236 Объявляет — const bool bIsPrimaryRootActor = IsPrimaryRootActor();
1237 Объявляет — const bool bIsRunningDisplayCluster = IsRunningDisplayCluster();
1241 Записывает в OutPreviewSettings значение GetPreviewSettings()
1243 Объявляет — const bool bIsRunningPIE = IsRunningPIE();
1244 Объявляет — const bool bIsRunningGame = IsRunningGame();
1247 Объявляет — bool bEnablePreviewInScene = OutPreviewSettings.bPreviewEnable;
1248 Объявляет — bool bPreviewInGame = false;
1250 Если (bIsRunningPIE)
1252   Записывает в bPreviewInGame значение true
1254   Если (IsPrimaryRootActorForPIE())
1256     Записывает в bEnablePreviewInScene значение false
1259     Записывает в OutPreviewSettings.bPreviewICVFXFrustums значение false
1261   Иначе
1264     Записывает в bEnablePreviewInScene значение OutPreviewSettings.bPreviewEnable && OutPreviewSettings.bPreviewInGameEnable
1267 Иначе
1267   Если (bIsRunningGame || bIsRunningDisplayCluster)
1269     Записывает в bPreviewInGame значение true
1272     Если (bIsPrimaryRootActor)
1275       Записывает в bEnablePreviewInScene значение false
1277     Иначе
1280       Записывает в bEnablePreviewInScene значение OutPreviewSettings.bPreviewEnable && OutPreviewSettings.bPreviewInGameEnable
1284 Если (GetGameInstance() && GetGameInstance()->IsDedicatedServerInstance())
1287   Записывает в bEnablePreviewInScene значение false
1290 Если (bPreviewInGame && !OutPreviewSettings.bPreviewInGameRenderFrustum)
1293   Записывает в OutPreviewSettings.bPreviewICVFXFrustums значение false
1296 Если (!bEnablePreviewInScene)
1299   Записывает в OutPreviewSettings.bPreviewEnable значение false
1303 Если (!OutPreviewSettings.bPreviewEnablePostProcess)
1305   Записывает в OutPreviewSettings.bPreviewEnableHoldoutComposite значение false
1309 Если (OutPreviewSettings.bPreviewEnableHoldoutComposite && !UCompositeCoreSubsystem::IsProjectSettingsValid())
1312   Записывает в OutPreviewSettings.bPreviewEnableHoldoutComposite значение false
1315   Записывает в OutPreviewSettings.bPreviewEnablePostProcess значение false
1318 Возвращает bEnablePreviewInScene
```

<a id="sym-799108"></a>

## ADisplayClusterRootActor::TickPreviewRenderer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1321 · function

```
void ADisplayClusterRootActor::TickPreviewRenderer()
```

AST · строки 1321–1354

```
1323 Объявляет — FDisplayClusterViewport_PreviewSettings NewPreviewSettings;
1324 Объявляет — bool bEnablePreviewInScene = PreparePreviewRendererSettings(NewPreviewSettings);
1326 Если (IDisplayClusterViewportManager* ViewportManager = bEnablePreviewInScene ? GetOrCreateViewportManager() : GetViewportManager())
1329   Если (ViewportManager->GetConfiguration().IsRootActorExclusivelyLocked())
1332     Записывает в NewPreviewSettings.bPreviewEnable значение false
1333     Записывает в bEnablePreviewInScene значение false
1337   Вызывает ViewportManager->GetConfiguration().SetPreviewSettings(NewPreviewSettings)
1340   Вызывает ViewportManager->GetViewportManagerPreview().UpdateEntireClusterPreviewRender(bEnablePreviewInScene)
1343 Ветка препроцессора — #if WITH_EDITOR
1345   Объявляет — const bool bShowStageIsosphere = NewPreviewSettings.bPreviewEnable && bPreviewStageGeometryMesh;
1346   Если (StageIsosphereComponent && StageIsosphereComponent->GetVisibleFlag() != bShowStageIsosphere)
1348     Вызывает StageIsosphereComponent->SetVisibility(bShowStageIsosphere)
1353 Вызывает SetActorHiddenInGame(!bEnablePreviewInScene)
```

<a id="sym-799109"></a>

## ADisplayClusterRootActor::GetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1356 · function

```
FDisplayClusterViewport_PreviewSettings ADisplayClusterRootActor::GetPreviewSettings(bool bIgnorePreviewSetttingsSource) const
```

AST · строки 1356–1412

```
1358 Если (!bIgnorePreviewSetttingsSource)
1361   Выбор ветви — switch (PreviewSetttingsSource)
1363     Ветка EDisplayClusterConfigurationRootActorPreviewSettingsSource::Configuration
1364       Если (IDisplayClusterViewportManager* ViewportManager = GetViewportManager())
1366         Возвращает ViewportManager->GetConfiguration().GetPreviewSettings()
1368       Выходит из ближайшего цикла или switch — break;
1371     Ветка EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor
1372     Ветка default
1373       Выходит из ближайшего цикла или switch — break;
1379 Объявляет — FDisplayClusterViewport_PreviewSettings OutPreviewSettings;
1382 Записывает в OutPreviewSettings.EntireClusterPreviewRenderMode значение EDisplayClusterRenderFrameMode::PreviewInScene
1384 Записывает в OutPreviewSettings.bPreviewEnable значение bPreviewEnable
1385 Записывает в OutPreviewSettings.bFreezePreviewRender значение bFreezePreviewRender
1387 Записывает в OutPreviewSettings.bEnablePreviewTechvis значение bEnablePreviewTechvis
1388 Записывает в OutPreviewSettings.bPreviewEnablePostProcess значение bPreviewEnablePostProcess
1389 Записывает в OutPreviewSettings.bPreviewEnableOCIO значение bPreviewEnableOCIO
1391 Записывает в OutPreviewSettings.bPreviewEnableOverlayMaterial значение bPreviewEnableOverlayMaterial
1393 Записывает в OutPreviewSettings.bPreviewICVFXFrustums значение bPreviewICVFXFrustums
1394 Записывает в OutPreviewSettings.PreviewICVFXFrustumsFarDistance значение PreviewICVFXFrustumsFarDistance
1396 Записывает в OutPreviewSettings.bEnablePreviewMesh значение bEnablePreviewMesh
1397 Записывает в OutPreviewSettings.bEnablePreviewEditableMesh значение bEnablePreviewEditableMesh
1399 Записывает в OutPreviewSettings.PreviewRenderTargetRatioMult значение PreviewRenderTargetRatioMult
1400 Записывает в OutPreviewSettings.PreviewMaxTextureDimension значение PreviewMaxTextureDimension
1402 Записывает в OutPreviewSettings.TickPerFrame значение TickPerFrame
1403 Записывает в OutPreviewSettings.ViewportsPerFrame значение ViewportsPerFrame
1405 Записывает в OutPreviewSettings.bPreviewInGameEnable значение bPreviewInGameEnable
1406 Записывает в OutPreviewSettings.bPreviewInGameRenderFrustum значение bPreviewInGameRenderFrustum
1408 Записывает в OutPreviewSettings.bPreviewEnableHoldoutComposite значение bPreviewEnableHoldoutComposite
1409 Записывает в OutPreviewSettings.bPreviewEnableTSR значение bPreviewEnableTSR
1411 Возвращает OutPreviewSettings
```

<a id="sym-799110"></a>

## ADisplayClusterRootActor::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1414 · function

```
void ADisplayClusterRootActor::PostLoad()
```

AST · строки 1414–1423

```
1416 Вызывает Super::PostLoad()
1418 Ветка препроцессора — #if WITH_EDITOR
1419   Вызывает PostLoad_Editor()
1422 Вызывает InitializeRootActor()
```

<a id="sym-799111"></a>

## ADisplayClusterRootActor::PostActorCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1425 · function

```
void ADisplayClusterRootActor::PostActorCreated()
```

AST · строки 1425–1434

```
1427 Вызывает Super::PostActorCreated()
1429 Ветка препроцессора — #if WITH_EDITOR
1430   Вызывает PostActorCreated_Editor()
1433 Вызывает InitializeRootActor()
```

<a id="sym-799112"></a>

## ADisplayClusterRootActor::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1436 · function

```
void ADisplayClusterRootActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 1436–1443

```
1438 Ветка препроцессора — #if WITH_EDITOR
1439   Вызывает EndPlay_Editor(EndPlayReason)
1442 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-799113"></a>

## ADisplayClusterRootActor::Destroyed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1445 · function

```
void ADisplayClusterRootActor::Destroyed()
```

AST · строки 1445–1455

```
1447 Ветка препроцессора — #if WITH_EDITOR
1448   Вызывает Destroyed_Editor()
1452 Вызывает RemoveViewportManager()
1454 Вызывает Super::Destroyed()
```

<a id="sym-799114"></a>

## ADisplayClusterRootActor::BeginDestroy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1457 · function

```
void ADisplayClusterRootActor::BeginDestroy()
```

AST · строки 1457–1467

```
1459 Ветка препроцессора — #if WITH_EDITOR
1460   Вызывает BeginDestroy_Editor()
1464 Вызывает RemoveViewportManager()
1466 Вызывает Super::BeginDestroy()
```

<a id="sym-799115"></a>

## ADisplayClusterRootActor::GetDefaultCamera

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1469 · function

```
UDisplayClusterCameraComponent * ADisplayClusterRootActor::GetDefaultCamera() const
```

AST · строки 1469–1472

```
1471 Возвращает DefaultViewPoint
```

<a id="sym-799116"></a>

## ADisplayClusterRootActor::GetInternalDisplayDeviceName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1474 · function

```
FName ADisplayClusterRootActor::GetInternalDisplayDeviceName() const
```

Возвращает результат FName с аргументами "BasicDisplayDevice". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1474–1477

```
1476 Возвращает FName("BasicDisplayDevice")
```

<a id="sym-799117"></a>

## ADisplayClusterRootActor::GetDefaultDisplayDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1479 · function

```
UDisplayClusterDisplayDeviceBaseComponent * ADisplayClusterRootActor::GetDefaultDisplayDevice() const
```

AST · строки 1479–1510

```
1481 Если (DefaultDisplayDeviceComponent)
1484   Если (DefaultDisplayDeviceComponent->GetFName() == DefaultDisplayDeviceName)
1486     Возвращает DefaultDisplayDeviceComponent
1490 Записывает в DefaultDisplayDeviceComponent значение nullptr
1493 Если (!DefaultDisplayDeviceName.IsNone() && DefaultDisplayDeviceName != GetInternalDisplayDeviceName())
1495   Записывает в DefaultDisplayDeviceComponent значение GetComponentByName<UDisplayClusterDisplayDeviceBaseComponent>(DefaultDisplayDeviceName.ToString())
1497   Если (!DefaultDisplayDeviceComponent)
1499     Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Invalid default display device. Using internal nDisplay default device.")
1504 Если (!DefaultDisplayDeviceComponent)
1506   Записывает в DefaultDisplayDeviceComponent значение BasicDisplayDeviceComponent
1509 Возвращает DefaultDisplayDeviceComponent
```

<a id="sym-799118"></a>

## ADisplayClusterRootActor::GetLineBatchComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1512 · function

```
ULineBatchComponent * ADisplayClusterRootActor::GetLineBatchComponent() const
```

AST · строки 1512–1515

```
1514 Возвращает LineBatcherComponent
```

<a id="sym-799119"></a>

## ADisplayClusterRootActor::GetCommonViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1517 · function

```
USceneComponent * ADisplayClusterRootActor::GetCommonViewPoint() const
```

AST · строки 1517–1574

```
1519 Если (UDisplayClusterConfigurationData* ConfigData = GetConfigData())
1521   Если (ConfigData->Cluster)
1523     Объявляет — TMap<FString, int32> ViewPointCounts;
1526     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodePair : ConfigData->Cluster->Nodes)
1528       Если (!NodePair.Value)
1530         Переходит к следующей итерации — continue;
1533       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportPair : NodePair.Value->Viewports)
1535         Если (!ViewportPair.Value)
1537           Переходит к следующей итерации — continue;
1540         Операция — ViewPointCounts.FindOrAdd(ViewportPair.Value->Camera)++
1544     Если (!ViewPointCounts.IsEmpty())
1547       Объявляет — TPair<FString, int32>* MostCommonViewPointCount = Algo::MaxElementBy(ViewPointCounts, [](const TPair<FString, int32>& Pair) { return Pair.Value; } );
1554       Если (MostCommonViewPointCount && !MostCommonViewPointCount->Key.IsEmpty())
1557         Если (USceneComponent* Camera = GetComponentByName<UDisplayClusterCameraComponent>(MostCommonViewPointCount->Key))
1559           Возвращает Camera
1567 Если (USceneComponent* DefaultCamera = GetDefaultCamera())
1569   Возвращает DefaultCamera
1573 Возвращает GetRootComponent()
```

<a id="sym-799120"></a>

## ADisplayClusterRootActor::GetCommonViewPoint::__anon7b3a50cc0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1549 · function

```
ADisplayClusterRootActor::GetCommonViewPoint::__anon7b3a50cc0202(const TPair<FString, int32>& Pair)
```

Лямбда AST · строки 1549–1551

```
1548 Захват лямбды — []
1550 Возвращает Pair.Value
```

<a id="sym-799121"></a>

## ADisplayClusterRootActor::SetReplaceTextureFlagForAllViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1576 · function

```
bool ADisplayClusterRootActor::SetReplaceTextureFlagForAllViewports(bool bReplace)
```

AST · строки 1576–1642

```
1578 Объявляет — IDisplayCluster& Display = IDisplayCluster::Get();
1580 Объявляет — UDisplayClusterConfigurationData* ConfigData = GetConfigData();
1582 Если (!ConfigData)
1584   Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "RootActor's ConfigData was null")
1585   Возвращает false
1588 Если (!ConfigData->Cluster)
1590   Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "ConfigData's Cluster was null")
1591   Возвращает false
1596 Объявляет — const FString NodeId = Display.GetClusterMgr()->GetNodeId();
1597 Объявляет — TArray<typename decltype(UDisplayClusterConfigurationCluster::Nodes)::ValueType, TInlineAllocator<1>> Nodes;
1599 Если (NodeId.IsEmpty())
1601   Вызывает ConfigData->Cluster->Nodes.GenerateValueArray(Nodes)
1603 Иначе
1606   Если ((GDisplayCluster->GetOperationMode() == EDisplayClusterOperationMode::Cluster) && (this != Display.GetGameMgr()->GetRootActor()))
1609     Возвращает false
1612   Объявляет — UDisplayClusterConfigurationClusterNode* Node = ConfigData->Cluster->GetNode(NodeId);
1614   Если (!Node)
1616     Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "NodeId '%ls' not found in ConfigData", *NodeId)
1617     Возвращает false
1620   Вызывает Nodes.Add(Node)
1623 Перебор — for (const UDisplayClusterConfigurationClusterNode* Node : Nodes)
1627   Если (!IsValid(Node))
1629     Переходит к следующей итерации — continue;
1632   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportItem : Node->Viewports)
1634     Если (IsValid(ViewportItem.Value))
1636       Записывает в ViewportItem.Value->RenderSettings.Replace.bAllowReplace значение bReplace
1641 Возвращает true
```

<a id="sym-799122"></a>

## ADisplayClusterRootActor::SetFreezeOuterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1644 · function

```
bool ADisplayClusterRootActor::SetFreezeOuterViewports(bool bEnable)
```

AST · строки 1644–1664

```
1646 Объявляет — UDisplayClusterConfigurationData* ConfigData = GetConfigData();
1648 Если (!ConfigData)
1650   Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "ADisplayClusterRootActor::SetFreezeOuterViewports failed because ConfigData was null")
1651   Возвращает false
1654 Если (ConfigData->StageSettings.bFreezeRenderOuterViewports != bEnable)
1656   Ветка препроцессора — #if WITH_EDITOR
1657     Вызывает Modify()
1658     Вызывает ConfigData->Modify()
1660   Записывает в ConfigData->StageSettings.bFreezeRenderOuterViewports значение bEnable
1663 Возвращает true
```

<a id="sym-799123"></a>

## ADisplayClusterRootActor::RemoveRootActorExpiredLockOwners

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1666 · function

```
void ADisplayClusterRootActor::RemoveRootActorExpiredLockOwners()
```

AST · строки 1666–1677

```
1668 Цикл — for (auto LockOwnerIt = RootActorExclusiveLockOwners.CreateIterator(); LockOwnerIt; ++LockOwnerIt)
1670   Если (!LockOwnerIt->IsValid() || !LockOwnerIt->Pin().IsValid() || !LockOwnerIt->Pin().Get()->GetConfiguration().IsRootActorLockedByThis(this))
1674     Вызывает LockOwnerIt.RemoveCurrent()
```

<a id="sym-799124"></a>

## ADisplayClusterRootActor::AddRootActorExclusiveLockOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1679 · function

```
void ADisplayClusterRootActor::AddRootActorExclusiveLockOwner(const TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> InOwner)
```

AST · строки 1679–1684

```
1681 Объявляет — FScopeLock Lock(&RootActorExclusiveLockOwnersMutex);
1682 Вызывает RootActorExclusiveLockOwners.Add(InOwner)
1683 Вызывает RemoveRootActorExpiredLockOwners()
```

<a id="sym-799125"></a>

## ADisplayClusterRootActor::RemoveRootActorExclusiveLockOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1686 · function

```
void ADisplayClusterRootActor::RemoveRootActorExclusiveLockOwner(const TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> InOwner)
```

AST · строки 1686–1691

```
1688 Объявляет — FScopeLock Lock(&RootActorExclusiveLockOwnersMutex);
1689 Вызывает RootActorExclusiveLockOwners.Remove(InOwner)
1690 Вызывает RemoveRootActorExpiredLockOwners()
```

<a id="sym-799126"></a>

## ADisplayClusterRootActor::IsRootActorExclusivelyLocked

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1693 · function

```
bool ADisplayClusterRootActor::IsRootActorExclusivelyLocked() const
```

AST · строки 1693–1713

```
1695 Объявляет — FScopeLock Lock(&RootActorExclusiveLockOwnersMutex);
1697 Если (RootActorExclusiveLockOwners.IsEmpty())
1699   Возвращает false
1702 Перебор — for(const TWeakPtr<IDisplayClusterViewportManager, ESPMode::ThreadSafe>& LockOwnerIt : RootActorExclusiveLockOwners)
1704   Если (LockOwnerIt.IsValid() && LockOwnerIt.Pin().IsValid() && LockOwnerIt.Pin().Get()->GetConfiguration().IsRootActorLockedByThis(this))
1708     Возвращает true
1712 Возвращает false
```

<a id="sym-799127"></a>

## ADisplayClusterRootActor::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1715 · function

```
void ADisplayClusterRootActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1715–1724

```
1717 Объявляет — ADisplayClusterRootActor* This = CastChecked<ADisplayClusterRootActor>(InThis);
1718 Если (FDisplayClusterViewportManager* ViewportManager = This ? This->GetViewportManagerImpl() : nullptr)
1720   Вызывает ViewportManager->AddReferencedObjects(Collector)
1723 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-799128"></a>

## ADisplayClusterRootActor::OverrideRootActorProperties

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActor.cpp, строка 1732 · function

```
void ADisplayClusterRootActor::OverrideRootActorProperties(const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides)
```

AST · строки 1732–1753

```
1734 Вызывает OVERRIDE_PROPERTY(bPreviewInGameEnable)
1735 Вызывает OVERRIDE_PROPERTY(bPreviewInGameRenderFrustum)
1736 Вызывает OVERRIDE_PROPERTY(bPreviewEnable)
1737 Вызывает OVERRIDE_PROPERTY(PreviewRenderTargetRatioMult)
1738 Вызывает OVERRIDE_PROPERTY(bPreviewEnablePostProcess)
1739 Вызывает OVERRIDE_PROPERTY(bPreviewEnableOCIO)
1740 Вызывает OVERRIDE_PROPERTY(bPreviewEnableHoldoutComposite)
1741 Вызывает OVERRIDE_PROPERTY(bPreviewEnableTSR)
1742 Вызывает OVERRIDE_PROPERTY(bPreviewEnableOverlayMaterial)
1743 Вызывает OVERRIDE_PROPERTY(bEnablePreviewTechvis)
1744 Вызывает OVERRIDE_PROPERTY(bEnablePreviewMesh)
1745 Вызывает OVERRIDE_PROPERTY(bEnablePreviewEditableMesh)
1746 Вызывает OVERRIDE_PROPERTY(PreviewSetttingsSource)
1747 Вызывает OVERRIDE_PROPERTY(bFreezePreviewRender)
1748 Вызывает OVERRIDE_PROPERTY(bPreviewICVFXFrustums)
1749 Вызывает OVERRIDE_PROPERTY(PreviewICVFXFrustumsFarDistance)
1750 Вызывает OVERRIDE_PROPERTY(TickPerFrame)
1751 Вызывает OVERRIDE_PROPERTY(ViewportsPerFrame)
1752 Вызывает OVERRIDE_PROPERTY(PreviewMaxTextureDimension)
```

<a id="sym-799129"></a>

## UE::DisplayCluster::RootActor_Editor::PropagateDefaultMapToInstancedMap_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 82 · function

```
void UE::DisplayCluster::RootActor_Editor::PropagateDefaultMapToInstancedMap_Editor(const FMapProperty * MapProperty,UObject * DefaultsOwner,UObject * InstanceOwner)
```

AST · строки 82–240

```
84 Вызывает check(DefaultsOwner)
85 Вызывает check(InstanceOwner)
87 Объявляет — const void* MapContainerDefaults = MapProperty->ContainerPtrToValuePtr<void*>(DefaultsOwner);
88 Объявляет — const void* MapContainerInstance = MapProperty->ContainerPtrToValuePtr<void*>(InstanceOwner);
89 Объявляет — FScriptMapHelper MapDefaultsHelper(MapProperty, MapContainerDefaults);
90 Объявляет — FScriptMapHelper MapInstanceHelper(MapProperty, MapContainerInstance);
92 Объявляет — bool bHasChanged = false;
94 Объявляет — auto AddKeyWithInstancedObject = [&](const FString* Key, UObject* ArchetypeToUse) { if (const uint8* ExistingPair = MapInstanceHelper.FindMapPairPtrFromHash(Key)) { MapInstanceHelper.RemovePair(ExistingPair); } // Existing objects should only occur in the case of delete and undo. UObject* ObjectToAdd = FindObject<UObject>(InstanceOwner, *ArchetypeToUse->GetName()); if (ObjectToAdd == nullptr) { // Create the instance to assign to the map. Provide the archetype as a template with // the same name so properties are propagated automatically. ObjectToAdd = NewObject<UObject>(InstanceOwner, ArchetypeToUse->GetClass(), ArchetypeToUse->GetFName(), RF_Transactional, ArchetypeToUse); } #if WITH_EDITOR else if (GIsTransacting) { // HACK: Projection policy parameters can become cleared when a VP is deleted, undone, redone, undone. // The policy params are meant to only be set from the DCRA CDO, so resetting them back to the VP archetype is safe. // @todo figure out how the parameters are being cleared between the redo/undo. No other properties seem to be impacted. if (UDisplayClusterConfigurationViewport* InstanceViewport = Cast<UDisplayClusterConfigurationViewport>(ObjectToAdd)) { const UDisplayClusterConfigurationViewport* ArchetypeViewport = CastChecked<UDisplayClusterConfigurationViewport>(ArchetypeToUse); if (InstanceViewport->ProjectionPolicy.Parameters.IsEmpty() && !ArchetypeViewport->ProjectionPolicy.Parameters.IsEmpty()) { UE_LOGF(LogDisplayClusterBlueprint, Warning, "Projection Policy mismatch from archetype on viewport, correcting. Instance: %ls, Archetype: %ls.", *ObjectToAdd->GetName(), *ObjectToAdd->GetArchetype()->GetName()); InstanceViewport->ProjectionPolicy.Parameters = ArchetypeViewport->ProjectionPolicy.Parameters; } } } #endif MapInstanceHelper.AddPair(Key, &ObjectToAdd); bHasChanged = true; };
136 Цикл — for (FScriptMapHelper::FIterator DefaultIt = MapDefaultsHelper.CreateIterator(); DefaultIt; ++DefaultIt)
138   Объявляет — uint8* DefaultPairPtr = MapDefaultsHelper.GetPairPtr(DefaultIt);
139   Вызывает check(DefaultPairPtr)
141   Объявляет — FString* Key = MapProperty->KeyProp->ContainerPtrToValuePtr<FString>(DefaultPairPtr);
142   Вызывает check(Key)
144   Объявляет — UObject** DefaultObjectPtr = MapProperty->ValueProp->ContainerPtrToValuePtr<UObject*>(DefaultPairPtr);
145   Вызывает check(DefaultObjectPtr)
147   Объявляет — UObject* DefaultObject = *DefaultObjectPtr;
152   Если (!DefaultObject)
154     Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Null default object for key '%ls' in map %ls on %ls; skipping propagation. " "The nDisplay config may need to be recompiled and saved.", **Key, *MapProperty->GetName(), *DefaultsOwner->GetName())
158     Переходит к следующей итерации — continue;
161   Если (UObject** InstancedObjectPtr = (UObject**)MapInstanceHelper.FindValueFromHash(Key))
163     Если (const UObject* InstancedObject = *InstancedObjectPtr)
165       Объявляет — const bool bArchetypeCorrect = DefaultObject == InstancedObject->GetArchetype();
170       Если (!bArchetypeCorrect)
172         Объявляет — const ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(InstancedObject->GetTypedOuter(ADisplayClusterRootActor::StaticClass()));
174         Если (!RootActor)
177           Вызывает check(InstancedObject->GetPackage() == GetTransientPackage())
178           Переходит к следующей итерации — continue;
180         Ветка препроцессора — #if WITH_EDITOR
181           Если (GEditor)
183             Объявляет — bool bIsMultiUserSession = false;
184             Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
185             Если (ConcertSyncClient.IsValid())
187               Объявляет — TSharedPtr<IConcertClientWorkspace> Workspace = ConcertSyncClient->GetWorkspace();
188               Записывает в bIsMultiUserSession значение Workspace.IsValid()
191             Вызывает ensure(bArchetypeCorrect || bIsMultiUserSession)
194         Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Archetype mismatch on nDisplay config %ls. Make sure the config is compiled and saved. Property: %ls, Instance: %ls, Archetype: %ls, Default: %ls.", *RootActor->GetName(), *MapProperty->GetName(), *InstancedObject->GetName(), *InstancedObject->GetArchetype()->GetName(), *DefaultObject->GetName())
197       Переходит к следующей итерации — continue;
201   Вызывает AddKeyWithInstancedObject(Key, DefaultObject)
205 Цикл — for (FScriptMapHelper::FIterator InstanceIt = MapInstanceHelper.CreateIterator(); InstanceIt; ++InstanceIt)
207   Объявляет — uint8* InstancePairPtr = MapInstanceHelper.GetPairPtr(InstanceIt);
208   Вызывает check(InstancePairPtr)
210   Объявляет — FString* Key = MapProperty->KeyProp->ContainerPtrToValuePtr<FString>(InstancePairPtr);
211   Вызывает check(Key)
213   Если (!MapDefaultsHelper.FindValueFromHash(Key))
215     Если (UObject** InstanceObjectPtr = MapProperty->ValueProp->ContainerPtrToValuePtr<UObject*>(InstancePairPtr))
217       Если (UObject* InstanceObject = *InstanceObjectPtr)
223         Вызывает InstanceObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
224         Вызывает InstanceObject->SetFlags(RF_Transient)
228     Вызывает MapInstanceHelper.RemoveAt(InstanceIt.GetInternalIndex())
229     Записывает в bHasChanged значение true
233 Если (bHasChanged)
235   Вызывает MapInstanceHelper.Rehash()
236   Ветка препроцессора — #if WITH_EDITOR
237     Вызывает InstanceOwner->PostEditChange()
```

<a id="sym-799130"></a>

## UE::DisplayCluster::RootActor_Editor::PropagateDefaultMapToInstancedMap_Editor::__anona3c0ca530102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 95 · function

```
UE::DisplayCluster::RootActor_Editor::PropagateDefaultMapToInstancedMap_Editor::__anona3c0ca530102(const FString* Key, UObject* ArchetypeToUse)
```

Лямбда AST · строки 95–133

```
94 Захват лямбды — [&]
96 Если (const uint8* ExistingPair = MapInstanceHelper.FindMapPairPtrFromHash(Key))
98   Вызывает MapInstanceHelper.RemovePair(ExistingPair)
102 Объявляет — UObject* ObjectToAdd = FindObject<UObject>(InstanceOwner, *ArchetypeToUse->GetName());
103 Если (ObjectToAdd == nullptr)
107   Записывает в ObjectToAdd значение NewObject<UObject>(InstanceOwner, ArchetypeToUse->GetClass(), ArchetypeToUse->GetFName(), RF_Transactional, ArchetypeToUse)
110 Ветка препроцессора — #if WITH_EDITOR
111   Вложенное определение — else if (GIsTransacting)
130 Вызывает MapInstanceHelper.AddPair(Key, &ObjectToAdd)
132 Записывает в bHasChanged значение true
```

<a id="sym-799131"></a>

## UE::DisplayCluster::RootActor_Editor::PropagateDataFromDefaultConfig_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 248 · function

```
void UE::DisplayCluster::RootActor_Editor::PropagateDataFromDefaultConfig_Editor(UDisplayClusterConfigurationData * InDefaultConfigData,UDisplayClusterConfigurationData * InInstanceConfigData)
```

AST · строки 248–299

```
250 Вызывает check(InDefaultConfigData)
251 Вызывает check(InInstanceConfigData)
256 Если (!IsValid(InDefaultConfigData->Cluster) || !IsValid(InInstanceConfigData->Cluster))
258   Завершает вызов без значения
261 Объявляет — const FMapProperty* ClusterNodesMapProperty = FindFieldChecked<FMapProperty>(UDisplayClusterConfigurationCluster::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationCluster, Nodes));
263 Объявляет — const FMapProperty* ViewportsMapProperty = FindFieldChecked<FMapProperty>(UDisplayClusterConfigurationClusterNode::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, Viewports));
266 Вызывает PropagateDefaultMapToInstancedMap_Editor(ClusterNodesMapProperty, InDefaultConfigData->Cluster, InInstanceConfigData->Cluster)
268 Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterKeyVal : InDefaultConfigData->Cluster->Nodes)
271   Если (!ClusterKeyVal.Value || ClusterKeyVal.Key.IsEmpty())
273     Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Skipping viewport propagation for default cluster node '%ls': %ls. " "The nDisplay config may need to be recompiled and saved.", *ClusterKeyVal.Key, !ClusterKeyVal.Value ? TEXT("the node object could not be resolved") : TEXT("the key is empty"))
279     Переходит к следующей итерации — continue;
284   Объявляет — const TObjectPtr<UDisplayClusterConfigurationClusterNode>* DestinationValue = InInstanceConfigData->Cluster->Nodes.Find(ClusterKeyVal.Key);
286   Если (!DestinationValue || !*DestinationValue)
288     Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Skipping viewport propagation for instance cluster node '%ls': %ls. " "The nDisplay config may need to be recompiled and saved.", *ClusterKeyVal.Key, !DestinationValue ? TEXT("no matching entry exists") : TEXT("the node object could not be resolved"))
294     Переходит к следующей итерации — continue;
297   Вызывает PropagateDefaultMapToInstancedMap_Editor(ViewportsMapProperty, ClusterKeyVal.Value, *DestinationValue)
```

<a id="sym-799132"></a>

## UE::DisplayCluster::RootActor_Editor::PropagateMediaSettingsFromDefault_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 307 · function

```
void UE::DisplayCluster::RootActor_Editor::PropagateMediaSettingsFromDefault_Editor(ADisplayClusterRootActor * InstanceDCRA)
```

AST · строки 307–462

```
309 Если (!InstanceDCRA)
311   Завершает вызов без значения
317 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> InstanceCameras;
318 Вызывает InstanceDCRA->GetComponents<UDisplayClusterICVFXCameraComponent>(InstanceCameras)
320 Перебор — for (UDisplayClusterICVFXCameraComponent* InstanceCamera : InstanceCameras)
322   Если (!InstanceCamera)
324     Переходит к следующей итерации — continue;
327   Объявляет — const UDisplayClusterICVFXCameraComponent* CameraArchetype = Cast<UDisplayClusterICVFXCameraComponent>(InstanceCamera->GetArchetype());
329   Если (!CameraArchetype)
331     Переходит к следующей итерации — continue;
335   Вызывает check(InstanceCamera != CameraArchetype)
339   Объявляет — const FProperty* MediaProperty = FindFProperty<FProperty>( FDisplayClusterConfigurationICVFX_CameraRenderSettings::StaticStruct(), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_CameraRenderSettings, Media) );
344   Вызывает check(MediaProperty)
346   Объявляет — void* MediaInstancePtr = &InstanceCamera->CameraSettings.RenderSettings.Media;
347   Объявляет — const void* MediaArchetypePtr = &CameraArchetype->CameraSettings.RenderSettings.Media;
350   Вызывает MediaProperty->CopyCompleteValue(MediaInstancePtr /*Dest*/, MediaArchetypePtr /*Src*/)
357 Объявляет — const UDisplayClusterBlueprint* DCBP = Cast<UDisplayClusterBlueprint>(UBlueprint::GetBlueprintFromClass(InstanceDCRA->GetClass()));
359 Если (!DCBP)
361   Завершает вызов без значения
364 Объявляет — const UDisplayClusterConfigurationData* const ArchetypeConfig = DCBP->GetConfig();
365 Объявляет — const UDisplayClusterConfigurationData* const InstanceConfig = InstanceDCRA->GetConfigData();
367 Если (!IsValid(ArchetypeConfig) || !IsValid(InstanceConfig) || !IsValid(ArchetypeConfig->Cluster) || !IsValid(InstanceConfig->Cluster))
372   Завершает вызов без значения
376 Цикл — for (auto ItNode = InstanceConfig->Cluster->Nodes.CreateIterator(); ItNode; ++ItNode)
378   Объявляет — const FString& NodeName = ItNode.Key();
379   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode> InstanceNode = ItNode.Value();
381   Если (!InstanceNode)
383     Переходит к следующей итерации — continue;
386   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode>* ArchetypeNodePtr = ArchetypeConfig->Cluster->Nodes.Find(NodeName);
388   Если (!ArchetypeNodePtr)
390     Переходит к следующей итерации — continue;
393   Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode> ArchetypeNode = *ArchetypeNodePtr;
395   Если (!ArchetypeNode)
397     Переходит к следующей итерации — continue;
402   Объявляет — const FProperty* NodeMediaProperty = FindFProperty<FProperty>( UDisplayClusterConfigurationClusterNode::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, MediaSettings) );
407   Вызывает check(NodeMediaProperty)
410   Объявляет — void* NodeMediaInstancePtr = &InstanceNode->MediaSettings;
411   Объявляет — const void* NodeMediaArchetypePtr = &ArchetypeNode->MediaSettings;
414   Вызывает NodeMediaProperty->CopyCompleteValue(NodeMediaInstancePtr /*Dest*/, NodeMediaArchetypePtr /*Src*/)
420   Цикл — for (auto ItViewport = InstanceNode->Viewports.CreateIterator(); ItViewport; ++ItViewport)
422     Объявляет — const FString& ViewportName = ItViewport.Key();
423     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> InstanceViewport = ItViewport.Value();
425     Если (!InstanceViewport)
427       Переходит к следующей итерации — continue;
430     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport>* ArchetypeViewportPtr = ArchetypeNode->Viewports.Find(ViewportName);
432     Если (!ArchetypeViewportPtr)
434       Переходит к следующей итерации — continue;
437     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> ArchetypeViewport = *ArchetypeViewportPtr;
439     Если (!ArchetypeViewport)
441       Переходит к следующей итерации — continue;
446     Объявляет — const FProperty* ViewportMediaProperty = FindFProperty<FProperty>( FDisplayClusterConfigurationViewport_RenderSettings::StaticStruct(), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RenderSettings, Media) );
451     Вызывает check(ViewportMediaProperty)
454     Объявляет — void* ViewportMediaInstancePtr = &InstanceViewport->RenderSettings.Media;
455     Объявляет — const void* ViewportMediaArchetypePtr = &ArchetypeViewport->RenderSettings.Media;
458     Вызывает ViewportMediaProperty->CopyCompleteValue(ViewportMediaInstancePtr /*Dest*/, ViewportMediaArchetypePtr /*Src*/)
```

<a id="sym-799133"></a>

## ADisplayClusterRootActor::RerunConstructionScripts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 470 · function

```
void ADisplayClusterRootActor::RerunConstructionScripts()
```

AST · строки 470–498

```
472 Объявляет — using namespace UE::DisplayCluster::RootActor_Editor;
474 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ADisplayClusterRootActor::RerunConstructionScripts"), STAT_RerunConstructionScripts, STATGROUP_NDisplay)
476 Объявляет — const IDisplayClusterConfiguration& Config = IDisplayClusterConfiguration::Get();
477 Если (!Config.IsTransactingSnapshot())
479   Вызывает Super::RerunConstructionScripts()
481   Если (!IsTemplate())
483     Если (UDisplayClusterConfigurationData* CurrentData = GetConfigData())
485       Объявляет — const ADisplayClusterRootActor* CDO = CastChecked<ADisplayClusterRootActor>(GetClass()->GetDefaultObject());
486       Объявляет — UDisplayClusterConfigurationData* DefaultData = CDO->GetConfigData();
487       Вызывает PropagateDataFromDefaultConfig_Editor(DefaultData, CurrentData)
494     Вызывает PropagateMediaSettingsFromDefault_Editor(this)
496   Вызывает RerunConstructionScripts_Editor()
```

<a id="sym-799134"></a>

## ADisplayClusterRootActor::Constructor_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 500 · function

```
void ADisplayClusterRootActor::Constructor_Editor()
```

AST · строки 500–511

```
503 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
505 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddUObject(this, &ADisplayClusterRootActor::HandleAssetReload)
507 Если (GEditor)
509   Вызывает GEditor->OnEndObjectMovement().AddUObject(this, &ADisplayClusterRootActor::OnEndObjectMovement)
```

<a id="sym-799135"></a>

## ADisplayClusterRootActor::Destructor_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 513 · function

```
void ADisplayClusterRootActor::Destructor_Editor()
```

AST · строки 513–521

```
515 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
517 Если (GEditor)
519   Вызывает GEditor->OnEndObjectMovement().RemoveAll(this)
```

<a id="sym-799136"></a>

## ADisplayClusterRootActor::PostActorCreated_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 523 · function

```
void ADisplayClusterRootActor::PostActorCreated_Editor()
```

Передаёт управление ResetEntireClusterPreviewRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-799137"></a>

## ADisplayClusterRootActor::PostLoad_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 528 · function

```
void ADisplayClusterRootActor::PostLoad_Editor()
```

Передаёт управление ResetEntireClusterPreviewRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-799138"></a>

## ADisplayClusterRootActor::EndPlay_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 533 · function

```
void ADisplayClusterRootActor::EndPlay_Editor(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 533–535

```
534 Пустое тело функции.
```

<a id="sym-799139"></a>

## ADisplayClusterRootActor::Destroyed_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 537 · function

```
void ADisplayClusterRootActor::Destroyed_Editor()
```

AST · строки 537–542

```
539 Вызывает ResetEntireClusterPreviewRendering()
541 Вызывает MarkAsGarbage()
```

<a id="sym-799140"></a>

## ADisplayClusterRootActor::BeginDestroy_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 544 · function

```
void ADisplayClusterRootActor::BeginDestroy_Editor()
```

Передаёт управление ResetEntireClusterPreviewRendering без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает ResetEntireClusterPreviewRendering()
```

<a id="sym-799141"></a>

## ADisplayClusterRootActor::RerunConstructionScripts_Editor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 549 · function

```
void ADisplayClusterRootActor::RerunConstructionScripts_Editor()
```

AST · строки 549–557

```
551 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ADisplayClusterRootActor::RerunConstructionScripts_Editor"), STAT_RerunConstructionScripts_Editor, STATGROUP_NDisplay)
554 Вызывает InitializeRootActor()
556 Вызывает UpdateInnerFrustumPriority()
```

<a id="sym-799142"></a>

## ADisplayClusterRootActor::UpdateInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 559 · function

```
void ADisplayClusterRootActor::UpdateInnerFrustumPriority()
```

AST · строки 559–594

```
561 Если (InnerFrustumPriority.Num() == 0)
563   Вызывает ResetInnerFrustumPriority()
564   Завершает вызов без значения
567 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> Components;
568 Вызывает GetComponents(Components)
570 Объявляет — TArray<FString> ValidCameras;
571 Перебор — for (UDisplayClusterICVFXCameraComponent* Camera : Components)
573   Объявляет — FString CameraName = Camera->GetName();
574   Вызывает InnerFrustumPriority.AddUnique(CameraName)
575   Вызывает ValidCameras.Add(CameraName)
579 Вызывает InnerFrustumPriority.RemoveAll([ValidCameras, this](const FDisplayClusterComponentRef& CameraRef) { return !ValidCameras.Contains(CameraRef.Name) || InnerFrustumPriority.FilterByPredicate([CameraRef](const FDisplayClusterComponentRef& CameraRefN2) { return CameraRef == CameraRefN2; }).Num() > 1; })
587 Цикл — for (int32 Idx = 0; Idx < InnerFrustumPriority.Num(); ++Idx)
589   Если (UDisplayClusterICVFXCameraComponent* CameraComponent = FindObjectFast<UDisplayClusterICVFXCameraComponent>(this, *InnerFrustumPriority[Idx].Name))
591     Записывает в CameraComponent->CameraSettings.RenderSettings.RenderOrder значение Idx
```

<a id="sym-799143"></a>

## ADisplayClusterRootActor::UpdateInnerFrustumPriority::__anona3c0ca530202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 580 · function

```
ADisplayClusterRootActor::UpdateInnerFrustumPriority::__anona3c0ca530202(const FDisplayClusterComponentRef& CameraRef)
```

Лямбда AST · строки 580–585

```
579 Захват лямбды — [ValidCameras, this]
581 Возвращает !ValidCameras.Contains(CameraRef.Name) || InnerFrustumPriority.FilterByPredicate([CameraRef](const FDisplayClusterComponentRef& CameraRefN2) { return CameraRef == CameraRefN2; }).Num() > 1
```

<a id="sym-799144"></a>

## ADisplayClusterRootActor::UpdateInnerFrustumPriority::__anona3c0ca530202::__anona3c0ca530302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 582 · function

```
ADisplayClusterRootActor::UpdateInnerFrustumPriority::__anona3c0ca530202::__anona3c0ca530302(const FDisplayClusterComponentRef& CameraRefN2)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [CameraRef]
583 Возвращает CameraRef == CameraRefN2
```

<a id="sym-799145"></a>

## ADisplayClusterRootActor::ResetInnerFrustumPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 596 · function

```
void ADisplayClusterRootActor::ResetInnerFrustumPriority()
```

AST · строки 596–620

```
598 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> Components;
599 Вызывает GetComponents(Components)
601 Вызывает InnerFrustumPriority.Reset(Components.Num())
602 Перебор — for (UDisplayClusterICVFXCameraComponent* Camera : Components)
604   Вызывает InnerFrustumPriority.Add(Camera->GetName())
608 Вызывает InnerFrustumPriority.Sort([this](const FDisplayClusterComponentRef& CameraA, const FDisplayClusterComponentRef& CameraB) { UDisplayClusterICVFXCameraComponent* CameraComponentA = FindObjectFast<UDisplayClusterICVFXCameraComponent>(this, *CameraA.Name); UDisplayClusterICVFXCameraComponent* CameraComponentB = FindObjectFast<UDisplayClusterICVFXCameraComponent>(this, *CameraB.Name); if (CameraComponentA && CameraComponentB) { return CameraComponentA->CameraSettings.RenderSettings.RenderOrder < CameraComponentB->CameraSettings.RenderSettings.RenderOrder; } return false; })
```

<a id="sym-799146"></a>

## ADisplayClusterRootActor::ResetInnerFrustumPriority::__anona3c0ca530402

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 609 · function

```
ADisplayClusterRootActor::ResetInnerFrustumPriority::__anona3c0ca530402(const FDisplayClusterComponentRef& CameraA, const FDisplayClusterComponentRef& CameraB)
```

Лямбда AST · строки 609–619

```
608 Захват лямбды — [this]
610 Объявляет — UDisplayClusterICVFXCameraComponent* CameraComponentA = FindObjectFast<UDisplayClusterICVFXCameraComponent>(this, *CameraA.Name);
611 Объявляет — UDisplayClusterICVFXCameraComponent* CameraComponentB = FindObjectFast<UDisplayClusterICVFXCameraComponent>(this, *CameraB.Name);
613 Если (CameraComponentA && CameraComponentB)
615   Возвращает CameraComponentA->CameraSettings.RenderSettings.RenderOrder < CameraComponentB->CameraSettings.RenderSettings.RenderOrder
618 Возвращает false
```

<a id="sym-799147"></a>

## ADisplayClusterRootActor::IsSelectedInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 622 · function

```
bool ADisplayClusterRootActor::IsSelectedInEditor() const
```

AST · строки 622–625

```
624 Возвращает bIsSelectedInEditor || Super::IsSelectedInEditor()
```

<a id="sym-799148"></a>

## ADisplayClusterRootActor::SetIsSelectedInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 627 · function

```
void ADisplayClusterRootActor::SetIsSelectedInEditor(bool bValue)
```

Выполняет присваивание bIsSelectedInEditor из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 627–630

```
629 Записывает в bIsSelectedInEditor значение bValue
```

<a id="sym-799149"></a>

## ADisplayClusterRootActor::PostTransacted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 632 · function

```
void ADisplayClusterRootActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 632–645

```
634 Если (bRequiresComponentRefresh && TransactionEvent.GetEventType() == ETransactionObjectEventType::Finalized)
637   Если ((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified())
639     Вызывает UnregisterAllComponents()
640     Вызывает ReregisterAllComponents()
642   Записывает в bRequiresComponentRefresh значение false
644 Вызывает Super::PostTransacted(TransactionEvent)
```

<a id="sym-799150"></a>

## ADisplayClusterRootActor::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 647 · function

```
void ADisplayClusterRootActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

AST · строки 647–667

```
649 Объявляет — const FProperty* RootProperty = PropertyChainEvent.PropertyChain.GetActiveNode()->GetValue();
650 Объявляет — const FProperty* TailProperty = PropertyChainEvent.PropertyChain.GetTail()->GetValue();
651 Если (PropertyChainEvent.ChangeType == EPropertyChangeType::Interactive && RootProperty && TailProperty)
653   Объявляет — const FName RootPropertyName = RootProperty->GetFName();
654   Объявляет — const FName TailPropertyName = TailProperty->GetFName();
655   Если (RootPropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, CurrentConfigData) && RootPropertyName != TailPropertyName)
660     Записывает в bIsInteractiveEditingSubobject значение true
661     Записывает в bRequiresComponentRefresh значение true
665 Вызывает Super::PostEditChangeChainProperty(PropertyChainEvent)
666 Записывает в bIsInteractiveEditingSubobject значение false
```

<a id="sym-799151"></a>

## ADisplayClusterRootActor::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 669 · function

```
void ADisplayClusterRootActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 669–785

```
671 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
673 Если (bIsInteractiveEditingSubobject)
675   Завершает вызов без значения
678 Объявляет — static FName Name_RelativeLocation = USceneComponent::GetRelativeLocationPropertyName();
679 Объявляет — static FName Name_RelativeRotation = USceneComponent::GetRelativeRotationPropertyName();
680 Объявляет — static FName Name_RelativeScale3D = USceneComponent::GetRelativeScale3DPropertyName();
684 Объявляет — auto SuperCallWithoutConstructionScripts = [&] { if (IsPropertyChangedAffectingDataLayers(PropertyChangedEvent)) { FixupDataLayers(/*bRevertChangesOnLockedDataLayer*/true); } const bool bTransformationChanged = (PropertyName == Name_RelativeLocation || PropertyName == Name_RelativeRotation || PropertyName == Name_RelativeScale3D); if ((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified()) { // If a transaction is occurring we rely on the true parent method instead. check(!CurrentTransactionAnnotation.IsValid()); UnregisterAllComponents(); ReregisterAllComponents(); } // Let other systems know that an actor was moved if (bTransformationChanged) { GEngine->BroadcastOnActorMoved(this); } FEditorSupportDelegates::UpdateUI.Broadcast(); UObject::PostEditChangeProperty(PropertyChangedEvent); };
712 Объявляет — bool bResetInnerFrustumPriority = false;
713 Объявляет — bool bResetEntireClusterPreviewRendering = false;
717 Объявляет — bool bReinitializeActor = true;
718 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, bFreezePreviewRender) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewRenderTargetRatioMult) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, bPreviewICVFXFrustums) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewICVFXFrustumsFarDistance) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewMaxTextureDimension) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, PreviewNodeId) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, RenderMode))
726   Записывает в bReinitializeActor значение false
728 Иначе
728   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, TickPerFrame) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, ViewportsPerFrame) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, bPreviewEnablePostProcess) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, bPreviewEnableHoldoutComposite) || PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, DefaultDisplayDeviceName))
734     Записывает в bResetEntireClusterPreviewRendering значение true
736     Записывает в bReinitializeActor значение false
738   Иначе
738     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, InnerFrustumPriority))
740       Записывает в bResetInnerFrustumPriority значение true
746 Объявляет — const bool bChangeInCurrentConfigData = PropertyName == GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, CurrentConfigData);
749 Объявляет — bool bCanSkipForInteractive = false;
750 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
752   Если (const UDisplayClusterBlueprint* Blueprint = Cast<UDisplayClusterBlueprint>(UBlueprint::GetBlueprintFromClass(GetClass())))
754     Записывает в bCanSkipForInteractive значение !Blueprint->bRunConstructionScriptOnInteractiveChange
758 Если (!CurrentTransactionAnnotation.IsValid() && (bChangeInCurrentConfigData || bCanSkipForInteractive))
760   Вызывает SuperCallWithoutConstructionScripts()
762 Иначе
765   Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
768   Записывает в bReinitializeActor значение false
771 Если (bResetEntireClusterPreviewRendering)
773   Вызывает ResetEntireClusterPreviewRendering()
776 Если (bResetInnerFrustumPriority)
778   Вызывает ResetInnerFrustumPriority()
781 Если (bReinitializeActor)
783   Вызывает InitializeRootActor()
```

<a id="sym-799152"></a>

## ADisplayClusterRootActor::PostEditChangeProperty::__anona3c0ca530502

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 685 · function

```
ADisplayClusterRootActor::PostEditChangeProperty::__anona3c0ca530502
```

Лямбда AST · строки 685–710

```
684 Захват лямбды — [&]
686 Если (IsPropertyChangedAffectingDataLayers(PropertyChangedEvent))
688   Вызывает FixupDataLayers(/*bRevertChangesOnLockedDataLayer*/true)
691 Объявляет — const bool bTransformationChanged = (PropertyName == Name_RelativeLocation || PropertyName == Name_RelativeRotation || PropertyName == Name_RelativeScale3D);
693 Если ((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified())
696   Вызывает check(!CurrentTransactionAnnotation.IsValid())
698   Вызывает UnregisterAllComponents()
699   Вызывает ReregisterAllComponents()
703 Если (bTransformationChanged)
705   Вызывает GEngine->BroadcastOnActorMoved(this)
708 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
709 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-799153"></a>

## ADisplayClusterRootActor::PostEditMove

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 787 · function

```
void ADisplayClusterRootActor::PostEditMove(bool bFinished)
```

Передаёт управление Super::PostEditMove с аргументами bFinished. Сам вызов записан как отдельная инструкция.

AST · строки 787–791

```
790 Вызывает Super::PostEditMove(bFinished)
```

<a id="sym-799154"></a>

## ADisplayClusterRootActor::HandleAssetReload

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 793 · function

```
void ADisplayClusterRootActor::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 793–803

```
796 Если (InPackageReloadPhase == EPackageReloadPhase::PrePackageFixup)
801   Вызывает BeginDestroy_Editor()
```

<a id="sym-799155"></a>

## ADisplayClusterRootActor::OnEndObjectMovement

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorEditor.cpp, строка 805 · function

```
void ADisplayClusterRootActor::OnEndObjectMovement(UObject & InObject)
```

AST · строки 805–829

```
808 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(&InObject))
810   Если (SceneComponent->GetOwner() == this)
813     Объявляет — TArray<FString> ProjectionMeshNames;
814     Если (UDisplayClusterConfigurationData* Config = GetConfigData())
816       Вызывает Config->GetReferencedMeshNames(ProjectionMeshNames)
819     Объявляет — const bool bIsProjectionMesh = SceneComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(SceneComponent->GetName());
820     Объявляет — const bool bIsScreen = SceneComponent->IsA<UDisplayClusterScreenComponent>();
821     Объявляет — const bool bIsViewPoint = SceneComponent->IsA<UDisplayClusterCameraComponent>();
823     Если (bIsProjectionMesh || bIsScreen || bIsViewPoint)
825       Вызывает StageGeometryComponent->Invalidate()
```

<a id="sym-799156"></a>

## FDisplayClusterRootActorInitializer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 16 · function

```
void FDisplayClusterRootActorInitializer::Initialize(ADisplayClusterRootActor * InActor,UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 16–45

```
18 Если (!ConfigData)
20   Завершает вызов без значения
24 Вызывает Cleanup()
27 Записывает в ProcessingActor значение InActor
30 Вызывает SpawnComponents<UDisplayClusterXformComponent, UDisplayClusterConfigurationSceneComponentXform>(ConfigData->Scene->Xforms, XformComponents)
31 Вызывает SpawnComponents<UDisplayClusterCameraComponent, UDisplayClusterConfigurationSceneComponentCamera>(ConfigData->Scene->Cameras, CameraComponents)
32 Вызывает SpawnComponents<UDisplayClusterScreenComponent, UDisplayClusterConfigurationSceneComponentScreen>(ConfigData->Scene->Screens, ScreenComponents)
34 Если (ProcessingActor->GetWorld())
37   Вызывает ProcessingActor->ReregisterAllComponents()
41 Вызывает ApplyConfigDataToComponents()
44 Вызывает Cleanup()
```

<a id="sym-799157"></a>

## FDisplayClusterRootActorInitializer::UpdateComponentTransformsOnly

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 47 · function

```
void FDisplayClusterRootActorInitializer::UpdateComponentTransformsOnly(ADisplayClusterRootActor * Actor,UDisplayClusterConfigurationData * ConfigData)
```

AST · строки 47–80

```
49 Если (!(Actor && ConfigData))
51   Завершает вызов без значения
55 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentXform>>& Xform : ConfigData->Scene->Xforms)
57   Если (USceneComponent* const ActorComponent = Actor->GetComponentByName<USceneComponent>(Xform.Key))
59     Вызывает ActorComponent->SetRelativeLocationAndRotation(Xform.Value->Location, Xform.Value->Rotation)
64 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentCamera>>& Camera : ConfigData->Scene->Cameras)
66   Если (USceneComponent* const ActorComponent = Actor->GetComponentByName<USceneComponent>(Camera.Key))
68     Вызывает ActorComponent->SetRelativeLocationAndRotation(Camera.Value->Location, Camera.Value->Rotation)
73 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentScreen>>& Screen : ConfigData->Scene->Screens)
75   Если (USceneComponent* const ActorComponent = Actor->GetComponentByName<USceneComponent>(Screen.Key))
77     Вызывает ActorComponent->SetRelativeLocationAndRotation(Screen.Value->Location, Screen.Value->Rotation)
```

<a id="sym-799158"></a>

## FDisplayClusterRootActorInitializer::ApplyConfigDataToComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 82 · function

```
void FDisplayClusterRootActorInitializer::ApplyConfigDataToComponents()
```

AST · строки 82–110

```
85 Перебор — for (const TPair<FString, FCompInitInfo<UDisplayClusterXformComponent, UDisplayClusterConfigurationSceneComponentXform>>& Xform : XformComponents)
87   Если (!DoesComponentBelongToBlueprint(Xform.Value.Component))
89     Вызывает ConfigureXformComponent(Xform.Value.Component, Xform.Value.Config)
94 Перебор — for (const TPair<FString, FCompInitInfo<UDisplayClusterCameraComponent, UDisplayClusterConfigurationSceneComponentCamera>>& Camera : CameraComponents)
96   Если (!DoesComponentBelongToBlueprint(Camera.Value.Component))
98     Вызывает ConfigureCameraComponent(Camera.Value.Component, Camera.Value.Config)
103 Перебор — for (const TPair<FString, FCompInitInfo<UDisplayClusterScreenComponent, UDisplayClusterConfigurationSceneComponentScreen>>& Screen : ScreenComponents)
105   Если (!DoesComponentBelongToBlueprint(Screen.Value.Component))
107     Вызывает ConfigureScreenComponent(Screen.Value.Component, Screen.Value.Config)
```

<a id="sym-799159"></a>

## FDisplayClusterRootActorInitializer::ConfigureCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 112 · function

```
void FDisplayClusterRootActorInitializer::ConfigureCameraComponent(UDisplayClusterCameraComponent * Component,UDisplayClusterConfigurationSceneComponentCamera * ComponentCfg)
```

AST · строки 112–139

```
115 Вызывает Component->SetInterpupillaryDistance(ComponentCfg->InterpupillaryDistance)
116 Вызывает Component->SetSwapEyes(ComponentCfg->bSwapEyes)
118 Выбор ветви — switch (ComponentCfg->StereoOffset)
120   Ветка EDisplayClusterConfigurationEyeStereoOffset::Left
121     Вызывает Component->SetStereoOffset(EDisplayClusterEyeStereoOffset::Left)
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EDisplayClusterConfigurationEyeStereoOffset::None
125     Вызывает Component->SetStereoOffset(EDisplayClusterEyeStereoOffset::None)
126     Выходит из ближайшего цикла или switch — break;
128   Ветка EDisplayClusterConfigurationEyeStereoOffset::Right
129     Вызывает Component->SetStereoOffset(EDisplayClusterEyeStereoOffset::Right)
130     Выходит из ближайшего цикла или switch — break;
132   Ветка default
133     Вызывает Component->SetStereoOffset(EDisplayClusterEyeStereoOffset::None)
134     Выходит из ближайшего цикла или switch — break;
138 Вызывает ConfigureComponentHierarchy(Component, ComponentCfg)
```

<a id="sym-799160"></a>

## FDisplayClusterRootActorInitializer::ConfigureScreenComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 141 · function

```
void FDisplayClusterRootActorInitializer::ConfigureScreenComponent(UDisplayClusterScreenComponent * Component,UDisplayClusterConfigurationSceneComponentScreen * ComponentCfg)
```

AST · строки 141–147

```
144 Вызывает Component->SetScreenSize(ComponentCfg->Size)
146 Вызывает ConfigureComponentHierarchy(Component, ComponentCfg)
```

<a id="sym-799161"></a>

## FDisplayClusterRootActorInitializer::ConfigureXformComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 149 · function

```
void FDisplayClusterRootActorInitializer::ConfigureXformComponent(UDisplayClusterXformComponent * Component,UDisplayClusterConfigurationSceneComponentXform * ComponentCfg)
```

Передаёт управление ConfigureComponentHierarchy с аргументами Component, ComponentCfg. Сам вызов записан как отдельная инструкция.

AST · строки 149–153

```
152 Вызывает ConfigureComponentHierarchy(Component, ComponentCfg)
```

<a id="sym-799162"></a>

## FDisplayClusterRootActorInitializer::ConfigureComponentHierarchy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 155 · function

```
void FDisplayClusterRootActorInitializer::ConfigureComponentHierarchy(USceneComponent * Component,UDisplayClusterConfigurationSceneComponent * ComponentCfg)
```

AST · строки 155–174

```
158 Если (!ComponentCfg->ParentId.IsEmpty())
160   Объявляет — USceneComponent* const ParentComp = ProcessingActor->GetComponentByName<USceneComponent>(ComponentCfg->ParentId);
161   Если (ParentComp)
163     Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Attaching %ls to %ls", *Component->GetName(), *ParentComp->GetName())
164     Вызывает Component->AttachToComponent(ParentComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
166   Иначе
168     Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Couldn't attach %ls to %ls", *Component->GetName(), *ComponentCfg->ParentId)
173 Вызывает Component->SetRelativeLocationAndRotation(ComponentCfg->Location, ComponentCfg->Rotation)
```

<a id="sym-799163"></a>

## FDisplayClusterRootActorInitializer::DoesComponentBelongToBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 176 · function

```
bool FDisplayClusterRootActorInitializer::DoesComponentBelongToBlueprint(UActorComponent * Component) const
```

AST · строки 176–192

```
178 Объявляет — bool bIsForBlueprint = false;
179 Если (ProcessingActor)
181   Если (ProcessingActor->IsBlueprint())
183     Записывает в bIsForBlueprint значение true
186 Иначе
186   Если (Component->GetTypedOuter<UDisplayClusterBlueprintGeneratedClass>() != nullptr)
188     Записывает в bIsForBlueprint значение true
191 Возвращает bIsForBlueprint
```

<a id="sym-799164"></a>

## FDisplayClusterRootActorInitializer::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 194 · function

```
void FDisplayClusterRootActorInitializer::Cleanup()
```

AST · строки 194–202

```
196 Записывает в ProcessingActor значение nullptr
198 Вызывает AllComponents.Reset()
199 Вызывает XformComponents.Reset()
200 Вызывает CameraComponents.Reset()
201 Вызывает ScreenComponents.Reset()
```

<a id="sym-799165"></a>

## FDisplayClusterRootActorInitializer::SpawnComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.cpp, строка 205 · function

```
void FDisplayClusterRootActorInitializer::SpawnComponents(const TMap<FString,TCfgDataPtr> & InConfigData,TMap<FString,FCompInitInfo<TComp,TCfgData>> & OutTypedMap)
```

AST · строки 205–230

```
208 Перебор — for (const TPair<FString, TCfgDataPtr>& Item : InConfigData)
211   Если (!AllComponents.Contains(Item.Key))
214     Объявляет — UActorComponent* const ExistingComponent = ProcessingActor->GetComponentByName<UActorComponent>(Item.Key);
215     Если (!ExistingComponent)
218       Объявляет — TComp* NewComponent = NewObject<TComp>(ProcessingActor, FName(*Item.Key));
219       Ветка препроцессора — #if !WITH_EDITOR
220         Вызывает NewComponent->SetFlags(EObjectFlags::RF_DuplicateTransient | RF_Transient | RF_TextExportTransient)
222       Вызывает NewComponent->AttachToComponent(ProcessingActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
225       Вызывает AllComponents.Emplace(Item.Key, NewComponent)
226       Вызывает OutTypedMap.Emplace(Item.Key, FCompInitInfo<TComp, TCfgData>(NewComponent, ToRawPtr(Item.Value)))
```

<a id="sym-799166"></a>

## FDisplayClusterRootActorInitializer::FDisplayClusterRootActorInitializer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 27 · function

```
FDisplayClusterRootActorInitializer::FDisplayClusterRootActorInitializer()
```

AST · строки 27–29

```
28 Инициализирует — : ProcessingActor(nullptr)
29 Пустое тело функции.
```

<a id="sym-799167"></a>

## FDisplayClusterRootActorInitializer::~FDisplayClusterRootActorInitializer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 31 · prototype

```
FDisplayClusterRootActorInitializer::~FDisplayClusterRootActorInitializer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799168"></a>

## FDisplayClusterRootActorInitializer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 35 · prototype

```
void FDisplayClusterRootActorInitializer::Initialize(ADisplayClusterRootActor * Actor,UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799156)

Комментарий исходника

```
Main initialization function that manages the whole initialization process
```

<a id="sym-799169"></a>

## FDisplayClusterRootActorInitializer::UpdateComponentTransformsOnly

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 38 · prototype

```
void FDisplayClusterRootActorInitializer::UpdateComponentTransformsOnly(ADisplayClusterRootActor * Actor,UDisplayClusterConfigurationData * ConfigData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799157)

Комментарий исходника

```
Updates component transforms only based on the config settings
```

<a id="sym-799170"></a>

## FDisplayClusterRootActorInitializer::ApplyConfigDataToComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 42 · prototype

```
void FDisplayClusterRootActorInitializer::ApplyConfigDataToComponents()
```

[Разбор связанной реализации](symbols-0800.md#sym-799158)

Комментарий исходника

```
Applies configuration data to the corresponding components
```

<a id="sym-799171"></a>

## FDisplayClusterRootActorInitializer::ConfigureCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 45 · prototype

```
void FDisplayClusterRootActorInitializer::ConfigureCameraComponent(UDisplayClusterCameraComponent * Component,UDisplayClusterConfigurationSceneComponentCamera * ComponentCfg)
```

[Разбор связанной реализации](symbols-0800.md#sym-799159)

Комментарий исходника

```
Helpers to configure component instances depending on their type
```

<a id="sym-799172"></a>

## FDisplayClusterRootActorInitializer::ConfigureScreenComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 46 · prototype

```
void FDisplayClusterRootActorInitializer::ConfigureScreenComponent(UDisplayClusterScreenComponent * Component,UDisplayClusterConfigurationSceneComponentScreen * ComponentCfg)
```

[Разбор связанной реализации](symbols-0800.md#sym-799160)

<a id="sym-799173"></a>

## FDisplayClusterRootActorInitializer::ConfigureXformComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 47 · prototype

```
void FDisplayClusterRootActorInitializer::ConfigureXformComponent(UDisplayClusterXformComponent * Component,UDisplayClusterConfigurationSceneComponentXform * ComponentCfg)
```

[Разбор связанной реализации](symbols-0800.md#sym-799161)

<a id="sym-799174"></a>

## FDisplayClusterRootActorInitializer::ConfigureComponentHierarchy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 48 · prototype

```
void FDisplayClusterRootActorInitializer::ConfigureComponentHierarchy(USceneComponent * Component,UDisplayClusterConfigurationSceneComponent * ComponentCfg)
```

[Разбор связанной реализации](symbols-0800.md#sym-799162)

<a id="sym-799175"></a>

## FDisplayClusterRootActorInitializer::DoesComponentBelongToBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 51 · prototype

```
bool FDisplayClusterRootActorInitializer::DoesComponentBelongToBlueprint(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799163)

Комментарий исходника

```
Checks if specified component belongs to the DCRA blueprint
```

<a id="sym-799176"></a>

## FDisplayClusterRootActorInitializer::Cleanup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 54 · prototype

```
void FDisplayClusterRootActorInitializer::Cleanup()
```

[Разбор связанной реализации](symbols-0800.md#sym-799164)

Комментарий исходника

```
Cleanup internall temporary stuff
```

<a id="sym-799177"></a>

## FDisplayClusterRootActorInitializer::FCompInitInfo::FCompInitInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 61 · function

```
FDisplayClusterRootActorInitializer::FCompInitInfo::FCompInitInfo(TComp * Comp,TCfgData * CfgData)
```

AST · строки 61–64

```
62 Инициализирует — : Component(Comp) , Config(CfgData)
64 Пустое тело функции.
```

<a id="sym-799178"></a>

## FDisplayClusterRootActorInitializer::SpawnComponents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterRootActorInitializer.h, строка 72 · prototype

```
void FDisplayClusterRootActorInitializer::SpawnComponents(const TMap<FString,TCfgDataPtr> & InConfigData,TMap<FString,FCompInitInfo<TComp,TCfgData>> & OutTypedMap)
```

[Разбор связанной реализации](symbols-0800.md#sym-799165)

Комментарий исходника

```
Spawns components listed in a config
```

<a id="sym-799179"></a>

## UDisplayClusterSceneComponentSync::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSync.cpp, строка 17 · function

```
void UDisplayClusterSceneComponentSync::BeginPlay()
```

AST · строки 17–38

```
19 Вызывает Super::BeginPlay()
21 Объявляет — const EDisplayClusterOperationMode OpMode = GDisplayCluster->GetOperationMode();
22 Если (OpMode == EDisplayClusterOperationMode::Cluster)
25   Записывает в SyncId значение GenerateSyncId()
28   Если (IDisplayClusterClusterManager* ClusterMgr = GDisplayCluster->GetClusterMgr())
30     Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Registering sync object %ls...", *SyncId)
31     Вызывает ClusterMgr->RegisterSyncObject(this, EDisplayClusterSyncGroup::Tick)
33   Иначе
35     Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Couldn't register %ls scene component sync.", *SyncId)
```

<a id="sym-799180"></a>

## UDisplayClusterSceneComponentSync::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSync.cpp, строка 40 · function

```
void UDisplayClusterSceneComponentSync::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 40–54

```
42 Объявляет — const EDisplayClusterOperationMode OpMode = GDisplayCluster->GetOperationMode();
43 Если (OpMode == EDisplayClusterOperationMode::Cluster)
46   Если (IDisplayClusterClusterManager* ClusterMgr = GDisplayCluster->GetClusterMgr())
48     Вызывает UE_LOGF(LogDisplayClusterGame, Log, "Unregistering sync object %ls...", *SyncId)
49     Вызывает ClusterMgr->UnregisterSyncObject(this)
53 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-799181"></a>

## UDisplayClusterSceneComponentSync::IsActive

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSync.cpp, строка 56 · function

```
bool UDisplayClusterSceneComponentSync::IsActive() const
```

Возвращает результат IsValidChecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает IsValidChecked(this)
```

<a id="sym-799182"></a>

## UDisplayClusterSceneComponentSync::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSync.cpp, строка 61 · function

```
FString UDisplayClusterSceneComponentSync::GenerateSyncId()
```

AST · строки 61–64

```
63 Возвращает FString::Printf(TEXT("S_%s"), *GetFullName())
```

<a id="sym-799183"></a>

## UDisplayClusterSceneComponentSync::SerializeDC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSync.cpp, строка 66 · function

```
void UDisplayClusterSceneComponentSync::SerializeDC(FArchive & Ar)
```

AST · строки 66–81

```
68 Объявляет — FTransform Transform;
70 Если (Ar.IsLoading())
72   Операция — Ar << Transform
73   Вызывает UE_LOGF(LogDisplayClusterGame, Verbose, "%ls: applying transform data <%ls>", *SyncId, *Transform.ToHumanReadableString())
74   Вызывает SetSyncTransform(Transform)
76 Иначе
78   Записывает в Transform значение GetSyncTransform()
79   Операция — Ar << Transform
```

<a id="sym-799184"></a>

## UDisplayClusterSceneComponentSyncParent::UDisplayClusterSceneComponentSyncParent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 10 · function

```
UDisplayClusterSceneComponentSyncParent::UDisplayClusterSceneComponentSyncParent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-799185"></a>

## UDisplayClusterSceneComponentSyncParent::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 19 · function

```
bool UDisplayClusterSceneComponentSyncParent::IsDirty() const
```

AST · строки 19–30

```
21 Объявляет — USceneComponent* const pParent = GetAttachParent();
22 Если (IsValid(pParent))
24   Объявляет — const bool bIsDirty = (LastSyncLoc != pParent->GetRelativeLocation() || LastSyncRot != pParent->GetRelativeRotation() || LastSyncScale != pParent->GetRelativeScale3D());
25   Вызывает UE_LOGF(LogDisplayClusterGame, Verbose, "SYNC_PARENT: %ls dirty state is %ls", *GetSyncId(), *DisplayClusterHelpers::str::BoolToStr(bIsDirty))
26   Возвращает bIsDirty
29 Возвращает false
```

<a id="sym-799186"></a>

## UDisplayClusterSceneComponentSyncParent::ClearDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 32 · function

```
void UDisplayClusterSceneComponentSyncParent::ClearDirty()
```

AST · строки 32–41

```
34 Объявляет — USceneComponent* const pParent = GetAttachParent();
35 Если (IsValid(pParent))
37   Записывает в LastSyncLoc значение pParent->GetRelativeLocation()
38   Записывает в LastSyncRot значение pParent->GetRelativeRotation()
39   Записывает в LastSyncScale значение pParent->GetRelativeScale3D()
```

<a id="sym-799187"></a>

## UDisplayClusterSceneComponentSyncParent::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 47 · function

```
FString UDisplayClusterSceneComponentSyncParent::GenerateSyncId()
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("SP_%s"), *GetAttachParent()->GetFullName())
```

<a id="sym-799188"></a>

## UDisplayClusterSceneComponentSyncParent::GetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 52 · function

```
FTransform UDisplayClusterSceneComponentSyncParent::GetSyncTransform() const
```

AST · строки 52–55

```
54 Возвращает GetAttachParent()->GetRelativeTransform()
```

<a id="sym-799189"></a>

## UDisplayClusterSceneComponentSyncParent::SetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncParent.cpp, строка 57 · function

```
void UDisplayClusterSceneComponentSyncParent::SetSyncTransform(const FTransform & t)
```

AST · строки 57–60

```
59 Вызывает GetAttachParent()->SetRelativeTransform(t)
```

<a id="sym-799190"></a>

## UDisplayClusterSceneComponentSyncThis::UDisplayClusterSceneComponentSyncThis

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 8 · function

```
UDisplayClusterSceneComponentSyncThis::UDisplayClusterSceneComponentSyncThis(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-799191"></a>

## UDisplayClusterSceneComponentSyncThis::IsDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 17 · function

```
bool UDisplayClusterSceneComponentSyncThis::IsDirty() const
```

AST · строки 17–20

```
19 Возвращает (LastSyncLoc != GetRelativeLocation() || LastSyncRot != GetRelativeRotation() || LastSyncScale != GetRelativeScale3D())
```

<a id="sym-799192"></a>

## UDisplayClusterSceneComponentSyncThis::ClearDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 22 · function

```
void UDisplayClusterSceneComponentSyncThis::ClearDirty()
```

AST · строки 22–27

```
24 Записывает в LastSyncLoc значение GetRelativeLocation()
25 Записывает в LastSyncRot значение GetRelativeRotation()
26 Записывает в LastSyncScale значение GetRelativeScale3D()
```

<a id="sym-799193"></a>

## UDisplayClusterSceneComponentSyncThis::GenerateSyncId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 33 · function

```
FString UDisplayClusterSceneComponentSyncThis::GenerateSyncId()
```

AST · строки 33–36

```
35 Возвращает FString::Printf(TEXT("ST_%s"), *GetFullName())
```

<a id="sym-799194"></a>

## UDisplayClusterSceneComponentSyncThis::GetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 38 · function

```
FTransform UDisplayClusterSceneComponentSyncThis::GetSyncTransform() const
```

Возвращает результат GetRelativeTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetRelativeTransform()
```

<a id="sym-799195"></a>

## UDisplayClusterSceneComponentSyncThis::SetSyncTransform

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSceneComponentSyncThis.cpp, строка 43 · function

```
void UDisplayClusterSceneComponentSyncThis::SetSyncTransform(const FTransform & t)
```

Передаёт управление SetRelativeTransform с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SetRelativeTransform(t)
```

<a id="sym-799196"></a>

## UDisplayClusterScreenComponent::UDisplayClusterScreenComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 15 · function

```
UDisplayClusterScreenComponent::UDisplayClusterScreenComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–40

```
16 Инициализирует — : Super(ObjectInitializer)
18 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ScreenMesh(TEXT("/nDisplay/Meshes/plane_hd_1x1"));
19 Вызывает SetStaticMesh(ScreenMesh.Object)
21 Вызывает SetMobility(EComponentMobility::Movable)
22 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
23 Вызывает SetVisibility(false)
24 Вызывает SetHiddenInGame(true)
25 Вызывает SetCastShadow(false)
27 Ветка препроцессора — #if WITH_EDITOR
28   Если (GIsEditor)
30     Вызывает SetVisibility(true)
34 Записывает в bVisibleInReflectionCaptures значение false
35 Записывает в bVisibleInRayTracing значение false
36 Записывает в bVisibleInRealTimeSkyCaptures значение false
39 Вызывает SetScreenSize(FVector2D(100.f, 56.25f))
```

<a id="sym-799197"></a>

## UDisplayClusterScreenComponent::GetScreenSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 42 · function

```
FVector2D UDisplayClusterScreenComponent::GetScreenSize() const
```

AST · строки 42–47

```
44 Объявляет — const FVector ComponentScale = GetRelativeScale3D();
45 Объявляет — const FVector2D ComponentScale2D(ComponentScale.Y, ComponentScale.Z);
46 Возвращает ComponentScale2D
```

<a id="sym-799198"></a>

## UDisplayClusterScreenComponent::SetScreenSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 49 · function

```
void UDisplayClusterScreenComponent::SetScreenSize(const FVector2D & InSize)
```

AST · строки 49–56

```
51 Вызывает SetRelativeScale3D(FVector(1.f, InSize.X, InSize.Y))
53 Ветка препроцессора — #if WITH_EDITOR
54   Записывает в Size значение InSize
```

<a id="sym-799199"></a>

## UDisplayClusterScreenComponent::Serialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 58 · function

```
void UDisplayClusterScreenComponent::Serialize(FArchive & Ar)
```

AST · строки 58–76

```
60 Вызывает Ar.UsingCustomVersion(FDisplayClusterCustomVersion::GUID)
61 Если (Ar.IsLoading() && Ar.CustomVer(FDisplayClusterCustomVersion::GUID) < FDisplayClusterCustomVersion::ComponentParentChange_4_27)
64   Вызывает USceneComponent::Serialize(Ar)
66   Ветка препроцессора — #if WITH_EDITOR
69     Вызывает SetScreenSize(Size * (GetOwner() ? 1.f : 100.f))
72 Иначе
74   Вызывает Super::Serialize(Ar)
```

<a id="sym-799200"></a>

## UDisplayClusterScreenComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 79 · function

```
void UDisplayClusterScreenComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 79–94

```
81 Если (PropertyChangedEvent.MemberProperty)
83   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterScreenComponent, Size))
85     Вызывает SetScreenSize(Size)
87   Иначе
87     Если (PropertyChangedEvent.MemberProperty->GetFName() == GetRelativeScale3DPropertyName())
89       Вызывает UpdateScreenSizeFromScale()
93 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-799201"></a>

## UDisplayClusterScreenComponent::UpdateScreenSizeFromScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterScreenComponent.cpp, строка 96 · function

```
void UDisplayClusterScreenComponent::UpdateScreenSizeFromScale()
```

AST · строки 96–124

```
99 Объявляет — const FVector2D ScreenSize = GetScreenSize();
100 Объявляет — const TSharedPtr<FStructOnScope> ScreenSizeStructHighPrecision = MakeShared<FStructOnScope>(TBaseStructure<FVector2D>::Get(), (uint8*)&ScreenSize);
103 Объявляет — const FStructProperty* SizeProperty = FindFieldChecked<FStructProperty>(UDisplayClusterScreenComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UDisplayClusterScreenComponent, Size));
105 Объявляет — uint8* SizePropAddr = SizeProperty->ContainerPtrToValuePtr<uint8>(this);
121 Объявляет — FString ScreenSizeStringLowPrecision;
122 Вызывает SizeProperty->ExportText_Direct(ScreenSizeStringLowPrecision, ScreenSizeStructHighPrecision->GetStructMemory(), ScreenSizeStructHighPrecision->GetStructMemory(), this, PPF_None)
123 Вызывает SizeProperty->ImportText_Direct(*ScreenSizeStringLowPrecision, SizePropAddr, this, PPF_SerializedAsImportText)
```

<a id="sym-799202"></a>

## UDisplayClusterStageActorComponent::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageActorComponent.cpp, строка 7 · function

```
void UDisplayClusterStageActorComponent::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

AST · строки 7–14

```
9 Ветка препроцессора — #if WITH_EDITOR
10   Вызывает Modify()
13 Записывает в RootActor значение InRootActor
```

<a id="sym-799203"></a>

## UDisplayClusterStageActorComponent::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageActorComponent.cpp, строка 16 · function

```
const TSoftObjectPtr<ADisplayClusterRootActor> & UDisplayClusterStageActorComponent::GetRootActor() const
```

Границы Ctags · строки 16–19

```
18 Возвращает RootActor
```

<a id="sym-799204"></a>

## UDisplayClusterStageGeometryComponent::UDisplayClusterStageGeometryComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 18 · function

```
UDisplayClusterStageGeometryComponent::UDisplayClusterStageGeometryComponent()
```

AST · строки 18–25

```
20 Вызывает SetActive(true)
21 Записывает в PrimaryComponentTick.bCanEverTick значение true
22 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
24 Записывает в Renderer значение MakeShared<FDisplayClusterMeshProjectionRenderer>()
```

<a id="sym-799205"></a>

## UDisplayClusterStageGeometryComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 27 · function

```
void UDisplayClusterStageGeometryComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 27–36

```
29 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
31 Если (bUpdateGeometryMap)
33   Вызывает RedrawGeometryMap()
34   Вызывает UpdateStageIsosphere()
```

<a id="sym-799206"></a>

## UDisplayClusterStageGeometryComponent::Invalidate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 38 · function

```
void UDisplayClusterStageGeometryComponent::Invalidate(bool bForceImmediateRedraw)
```

AST · строки 38–49

```
40 Если (bForceImmediateRedraw)
42   Вызывает RedrawGeometryMap()
43   Вызывает UpdateStageIsosphere()
45 Иначе
47   Записывает в bUpdateGeometryMap значение true
```

<a id="sym-799207"></a>

## UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 51 · function

```
bool UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal(const FVector & InDirection,float & OutDistance,FVector & OutNormal)
```

AST · строки 51–115

```
53 Если (bGeometryMapLoaded)
56   Объявляет — const bool bIsQueryingNorthernHemisphere = InDirection.Z > -0.001;
57   Объявляет — FDisplayClusterStageGeometryMap& GeometryMap = bIsQueryingNorthernHemisphere ? NorthGeometryMap : SouthGeometryMap;
59   Объявляет — auto GetPixel = [&GeometryMap](uint32 InX, uint32 InY) { const uint32 ClampedX = FMath::Clamp(InX, (uint32)0, GeometryMapSize - 1); const uint32 ClampedY = FMath::Clamp(InY, (uint32)0, GeometryMapSize - 1); const uint32 PixelIndex = ClampedY * GeometryMapSize + ClampedX; if (!GeometryMap.GeometryData.IsValidIndex(PixelIndex)) { // Deny access to a pixel that is out of range. return FLinearColor::Black; } return GeometryMap.GeometryData[PixelIndex].GetFloats(); };
75   Объявляет — const FVector ViewPos = GeometryMap.ViewMatrices.GetWorldToView().TransformVector(InDirection);
76   Объявляет — const FVector ProjectedViewPos = FDisplayClusterMeshProjectionRenderer::ProjectViewPosition(ViewPos, EDisplayClusterMeshProjectionType::Azimuthal);
78   Объявляет — const FVector4 ScreenPos = GeometryMap.ViewMatrices.GetViewToClip().TransformFVector4(FVector4(ProjectedViewPos, 1));
80   Если (ScreenPos.W != 0.0)
82     Объявляет — const float InvW = (ScreenPos.W > 0.0f ? 1.0f : -1.0f) / ScreenPos.W;
83     Объявляет — const float Y = (GProjectionSignY > 0.0f) ? ScreenPos.Y : 1.0f - ScreenPos.Y;
84     Объявляет — const FVector2D PixelPos = FVector2D((0.5f + ScreenPos.X * 0.5f * InvW) * GeometryMapSize, (0.5f - Y * 0.5f * InvW) * GeometryMapSize);
87     Объявляет — const uint32 PixelX = FMath::Floor(PixelPos.X - 0.5f);
88     Объявляет — const uint32 PixelY = FMath::Floor(PixelPos.Y - 0.5f);
89     Объявляет — const float PixelXFrac = FMath::Frac(PixelPos.X);
90     Объявляет — const float PixelYFrac = FMath::Frac(PixelPos.Y);
92     Объявляет — const FLinearColor NormalData = FMath::Lerp( FMath::Lerp(GetPixel(PixelX, PixelY), GetPixel(PixelX + 1, PixelY), PixelXFrac), FMath::Lerp(GetPixel(PixelX, PixelY + 1), GetPixel(PixelX + 1, PixelY + 1), PixelXFrac), PixelYFrac);
97     Объявляет — const FVector NormalVector = 2.f * FVector(NormalData.R, NormalData.G, NormalData.B) - 1.f;
98     Записывает в OutNormal значение NormalVector.GetSafeNormal()
101     Объявляет — const float Depth = FMath::Max(0.001f, NormalData.A);
103     Объявляет — FVector4 DepthPos = GeometryMap.ViewMatrices.GetClipToView().TransformFVector4(FVector4(ScreenPos.X * InvW, ScreenPos.Y * InvW, Depth, 1.0f));
104     Обновляет DepthPos операцией /= с DepthPos.W
106     Объявляет — const FVector UnprojectedDepthPos = FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition(DepthPos, EDisplayClusterMeshProjectionType::Azimuthal);
107     Записывает в OutDistance значение UnprojectedDepthPos.Length()
108     Возвращает true
112 Записывает в OutNormal значение FVector::ZeroVector
113 Записывает в OutDistance значение 0.0
114 Возвращает false
```

<a id="sym-799208"></a>

## UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal::__anon1b613b220102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 60 · function

```
UDisplayClusterStageGeometryComponent::GetStageDistanceAndNormal::__anon1b613b220102(uint32 InX, uint32 InY)
```

Лямбда AST · строки 60–72

```
59 Захват лямбды — [&GeometryMap]
61 Объявляет — const uint32 ClampedX = FMath::Clamp(InX, (uint32)0, GeometryMapSize - 1);
62 Объявляет — const uint32 ClampedY = FMath::Clamp(InY, (uint32)0, GeometryMapSize - 1);
64 Объявляет — const uint32 PixelIndex = ClampedY * GeometryMapSize + ClampedX;
65 Если (!GeometryMap.GeometryData.IsValidIndex(PixelIndex))
68   Возвращает FLinearColor::Black
71 Возвращает GeometryMap.GeometryData[PixelIndex].GetFloats()
```

<a id="sym-799209"></a>

## UDisplayClusterStageGeometryComponent::MorphProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 117 · function

```
bool UDisplayClusterStageGeometryComponent::MorphProceduralMesh(UProceduralMeshComponent * InProceduralMeshComponent,bool bSyncMeshLocation)
```

AST · строки 117–159

```
119 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDisplayClusterStageGeometryComponent::MorphProceduralMesh)
121 Если (bGeometryMapLoaded)
123   Если (USceneComponent* CommonViewPoint = GetCommonViewPoint())
125     Если (bSyncMeshLocation)
129       Вызывает InProceduralMeshComponent->SetWorldLocationAndRotation(CommonViewPoint->GetComponentLocation(), FRotator::ZeroRotator)
132     Если (FProcMeshSection* Section = InProceduralMeshComponent->GetProcMeshSection(0))
134       Цикл — for (int32 Index = 0; Index < Section->ProcVertexBuffer.Num(); ++Index)
136         Объявляет — FProcMeshVertex& Vertex = Section->ProcVertexBuffer[Index];
138         Объявляет — const FVector VertexDirection = Vertex.Position.GetSafeNormal();
139         Объявляет — float Distance;
140         Объявляет — FVector Normal;
141         Вызывает GetStageDistanceAndNormal(VertexDirection, Distance, Normal)
143         Записывает в Vertex.Position значение VertexDirection * Distance
145         Объявляет — const FMatrix RadialBasis = FRotationMatrix::MakeFromX(VertexDirection);
147         Объявляет — const FVector WorldNormal = RadialBasis.TransformVector(Normal);
148         Записывает в Vertex.Normal значение WorldNormal
151       Вызывает InProceduralMeshComponent->SetProcMeshSection(0, *Section)
153       Возвращает true
158 Возвращает false
```

<a id="sym-799210"></a>

## UDisplayClusterStageGeometryComponent::GetCommonViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 161 · function

```
USceneComponent * UDisplayClusterStageGeometryComponent::GetCommonViewPoint() const
```

AST · строки 161–169

```
163 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
165   Возвращает RootActor->GetCommonViewPoint()
168 Возвращает nullptr
```

<a id="sym-799211"></a>

## UDisplayClusterStageGeometryComponent::CreateRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 171 · function

```
UTextureRenderTarget2D * UDisplayClusterStageGeometryComponent::CreateRenderTarget()
```

AST · строки 171–178

```
173 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(this);
174 Вызывает RenderTarget->InitCustomFormat(GeometryMapSize, GeometryMapSize, EPixelFormat::PF_FloatRGBA, false)
175 Записывает в RenderTarget->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
177 Возвращает RenderTarget
```

<a id="sym-799212"></a>

## UDisplayClusterStageGeometryComponent::RedrawGeometryMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 180 · function

```
void UDisplayClusterStageGeometryComponent::RedrawGeometryMap()
```

AST · строки 180–195

```
182 Если (!bGeometryMapLoaded)
184   Записывает в NorthGeometryMap.RenderTarget значение CreateRenderTarget()
185   Записывает в SouthGeometryMap.RenderTarget значение CreateRenderTarget()
187   Записывает в bGeometryMapLoaded значение true
190 Вызывает UpdateStageGeometry()
191 Вызывает GenerateGeometryMap(true)
192 Вызывает GenerateGeometryMap(false)
194 Записывает в bUpdateGeometryMap значение false
```

<a id="sym-799213"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 197 · function

```
void UDisplayClusterStageGeometryComponent::UpdateStageGeometry()
```

AST · строки 197–238

```
199 Вызывает Renderer->ClearScene()
201 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
203   Объявляет — TArray<FString> ProjectionMeshNames;
205   Если (UDisplayClusterConfigurationData* Config = RootActor->GetConfigData())
207     Вызывает Config->GetReferencedMeshNames(ProjectionMeshNames)
210   Вызывает Renderer->AddActor(RootActor, [&ProjectionMeshNames](const UPrimitiveComponent* PrimitiveComponent) { // Filter out any primitive component that isn't a projection mesh (a static mesh that has a Mesh projection configured for it) or a screen component const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName()); const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>(); return bIsProjectionMesh || bIsScreen; })
219   Объявляет — FBox StageBoundingBox(ForceInit);
220   Вызывает RootActor->ForEachComponent<UPrimitiveComponent>(false, [&StageBoundingBox, &ProjectionMeshNames](const UPrimitiveComponent* PrimitiveComponent) { // Filter out any primitive component that isn't a projection mesh (a static mesh that has a Mesh projection configured for it) or a screen component const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName()); const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>(); if (PrimitiveComponent->IsRegistered() && (bIsProjectionMesh || bIsScreen)) { StageBoundingBox += PrimitiveComponent->Bounds.GetBox(); } })
233   Обновляет StageBoundingBox операцией += с RootActor->GetCommonViewPoint()->GetComponentLocation()
235   Записывает в StageBoundingBox значение StageBoundingBox.ShiftBy(-RootActor->GetActorLocation())
236   Записывает в StageBoundingRadius значение FMath::Max(StageBoundingBox.Min.Length(), StageBoundingBox.Max.Length())
```

<a id="sym-799214"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageGeometry::__anon1b613b220202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 211 · function

```
UDisplayClusterStageGeometryComponent::UpdateStageGeometry::__anon1b613b220202(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 211–216

```
210 Захват лямбды — [&ProjectionMeshNames]
213 Объявляет — const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName());
214 Объявляет — const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>();
215 Возвращает bIsProjectionMesh || bIsScreen
```

<a id="sym-799215"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageGeometry::__anon1b613b220302

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 221 · function

```
UDisplayClusterStageGeometryComponent::UpdateStageGeometry::__anon1b613b220302(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 221–230

```
220 Захват лямбды — [&StageBoundingBox, &ProjectionMeshNames]
223 Объявляет — const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName());
224 Объявляет — const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>();
226 Если (PrimitiveComponent->IsRegistered() && (bIsProjectionMesh || bIsScreen))
228   Обновляет StageBoundingBox операцией += с PrimitiveComponent->Bounds.GetBox()
```

<a id="sym-799216"></a>

## UDisplayClusterStageGeometryComponent::UpdateStageIsosphere

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 240 · function

```
void UDisplayClusterStageGeometryComponent::UpdateStageIsosphere()
```

AST · строки 240–250

```
242 Если (AActor* RootActor = GetOwner())
244   Если (UDisplayClusterStageIsosphereComponent* IsosphereComponent = RootActor->FindComponentByClass<UDisplayClusterStageIsosphereComponent>())
246     Вызывает IsosphereComponent->ResetIsosphere()
247     Вызывает MorphProceduralMesh(IsosphereComponent, true)
```

<a id="sym-799217"></a>

## UDisplayClusterStageGeometryComponent::GenerateGeometryMap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 252 · function

```
void UDisplayClusterStageGeometryComponent::GenerateGeometryMap(bool bIsNorthMap)
```

AST · строки 252–288

```
254 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
256   Объявляет — UWorld* World = RootActor->GetWorld();
257   Если (!World)
259     Завершает вызов без значения
262   Объявляет — FDisplayClusterStageGeometryMap& GeometryMap = bIsNorthMap ? NorthGeometryMap : SouthGeometryMap;
265   Объявляет — FRotator InverseRootRotation = RootActor->GetTransform().Rotator().GetInverse();
266   Объявляет — FVector NormalMapDirection = InverseRootRotation.RotateVector(bIsNorthMap ? FVector::UpVector : FVector::DownVector);
268   Объявляет — FDisplayClusterMeshProjectionRenderSettings RenderSettings;
269   Записывает в RenderSettings.RenderType значение EDisplayClusterMeshProjectionOutput::Normals
270   Записывает в RenderSettings.ProjectionType значение EDisplayClusterMeshProjectionType::Azimuthal
271   Записывает в RenderSettings.NormalCorrectionMatrix значение FMatrix44f(FRotationMatrix::Make(InverseRootRotation))
273   Вызывает GetSceneViewInitOptions(NormalMapDirection, RenderSettings.ViewInitOptions)
274   Записывает в GeometryMap.ViewMatrices значение FViewMatrices(RenderSettings.ViewInitOptions)
276   Объявляет — FTextureRenderTarget2DResource* TexResource = GeometryMap.RenderTarget ? (FTextureRenderTarget2DResource*)GeometryMap.RenderTarget->GetResource() : nullptr;
277   Если (TexResource)
279     Объявляет — FCanvas Canvas(TexResource, nullptr, World, World->Scene->GetFeatureLevel());
280     Вызывает Canvas.Clear(FLinearColor::Black)
282     Вызывает Renderer->Render(&Canvas, World->Scene, RenderSettings)
283     Вызывает Canvas.Flush_GameThread()
285     Вызывает TexResource->ReadFloat16Pixels(GeometryMap.GeometryData)
```

<a id="sym-799218"></a>

## UDisplayClusterStageGeometryComponent::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageGeometryComponent.cpp, строка 290 · function

```
void UDisplayClusterStageGeometryComponent::GetSceneViewInitOptions(const FVector & ViewDirection,FSceneViewInitOptions & OutViewInitOptions)
```

AST · строки 290–338

```
292 Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
294   Записывает в OutViewInitOptions.ViewLocation значение RootActor->GetCommonViewPoint()->GetComponentLocation()
295   Записывает в OutViewInitOptions.ViewRotation значение FRotator(RootActor->GetActorRotation().Quaternion() * ViewDirection.Rotation().Quaternion())
296   Записывает в OutViewInitOptions.ViewOrigin значение OutViewInitOptions.ViewLocation
298   Вызывает OutViewInitOptions.SetViewRectangle(FIntRect(0, 0, GeometryMapSize, GeometryMapSize))
300   Объявляет — AWorldSettings* WorldSettings = nullptr;
302   Если (RootActor->GetWorld())
304     Записывает в WorldSettings значение RootActor->GetWorld()->GetWorldSettings()
307   Если (WorldSettings != nullptr)
309     Записывает в OutViewInitOptions.WorldToMetersScale значение WorldSettings->WorldToMeters
313   Записывает в OutViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(OutViewInitOptions.ViewRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
319   Объявляет — const float MinZ = GNearClippingPlane;
320   Объявляет — const float MaxZ = FMath::Max(StageBoundingRadius, MinZ);
323   Объявляет — const float MatrixFOV = FMath::Max(0.001f, GeometryMapFOV) * (float)PI / 360.0f;
325   Объявляет — const float XAxisMultiplier = 1.0f;
326   Объявляет — const float YAxisMultiplier = 1.0f;
328   Записывает в OutViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( MatrixFOV, MatrixFOV, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ)
336   Записывает в OutViewInitOptions.FOV значение GeometryMapFOV
```

<a id="sym-799219"></a>

## UDisplayClusterStageIsosphereComponent::UDisplayClusterStageIsosphereComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageIsosphereComponent.cpp, строка 10 · function

```
UDisplayClusterStageIsosphereComponent::UDisplayClusterStageIsosphereComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–24

```
11 Инициализирует — : Super(ObjectInitializer)
13 Объявляет — ConstructorHelpers::FObjectFinder<UStaticMesh> IsosphereMeshFinder(TEXT("/nDisplay/Meshes/SM_IcoSphere.SM_IcoSphere"));
15 Записывает в IsosphereMesh значение IsosphereMeshFinder.Object
17 Вызывает BodyInstance.SetCollisionEnabled(ECollisionEnabled::QueryOnly)
18 Вызывает BodyInstance.SetObjectType(ECC_WorldDynamic)
19 Вызывает BodyInstance.SetResponseToAllChannels(ECR_Ignore)
20 Вызывает BodyInstance.SetResponseToChannel(ECC_Visibility, ECR_Block)
22 Вызывает SetHiddenInGame(true)
23 Вызывает SetVisibility(false)
```

<a id="sym-799220"></a>

## UDisplayClusterStageIsosphereComponent::OnComponentCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageIsosphereComponent.cpp, строка 26 · function

```
void UDisplayClusterStageIsosphereComponent::OnComponentCreated()
```

AST · строки 26–57

```
28 Вызывает Super::OnComponentCreated()
31 Если (IsIsosphereMeshValid())
33   Объявляет — const int32 NumSections = IsosphereMesh->GetNumSections(0);
34   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
36     Объявляет — TArray<FVector> Vertices;
37     Объявляет — TArray<int32> Triangles;
38     Объявляет — TArray<FVector> Normals;
39     Объявляет — TArray<FVector2D> UVs;
40     Объявляет — TArray<FProcMeshTangent> Tangents;
42     Вызывает UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(IsosphereMesh, 0, SectionIndex, Vertices, Triangles, Normals, UVs, Tangents)
44     Объявляет — TArray<FVector2D> EmptyUVs;
45     Объявляет — TArray<FLinearColor> EmptyColors;
46     Вызывает CreateMeshSection_LinearColor(SectionIndex, Vertices, Triangles, Normals, UVs, EmptyUVs, EmptyUVs, EmptyUVs, EmptyColors, Tangents, true)
48     Цикл — for (int32 Index = 0; Index < IsosphereMesh->GetStaticMaterials().Num(); ++Index)
50       Если (UMaterialInterface* MaterialInterface = IsosphereMesh->GetStaticMaterials()[Index].MaterialInterface)
52         Вызывает SetMaterial(Index, MaterialInterface)
```

<a id="sym-799221"></a>

## UDisplayClusterStageIsosphereComponent::ResetIsosphere

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageIsosphereComponent.cpp, строка 59 · function

```
void UDisplayClusterStageIsosphereComponent::ResetIsosphere()
```

AST · строки 59–94

```
61 Если (IsIsosphereMeshValid())
63   Объявляет — const int32 NumSections = IsosphereMesh->GetNumSections(0);
64   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
66     Объявляет — TArray<FVector> Vertices;
67     Объявляет — TArray<int32> Triangles;
68     Объявляет — TArray<FVector> Normals;
69     Объявляет — TArray<FVector2D> UVs;
70     Объявляет — TArray<FProcMeshTangent> Tangents;
72     Вызывает UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(IsosphereMesh, 0, SectionIndex, Vertices, Triangles, Normals, UVs, Tangents)
74     Если (FProcMeshSection* Section = GetProcMeshSection(SectionIndex))
76       Цикл — for (int32 Index = 0; Index < Vertices.Num(); ++Index)
78         Объявляет — FProcMeshVertex& Vertex = Section->ProcVertexBuffer[Index];
79         Записывает в Vertex.Position значение Vertices[Index]
80         Записывает в Vertex.Normal значение Normals[Index]
83       Вызывает SetProcMeshSection(SectionIndex, *Section)
88   Объявляет — const UBodySetup* IsosphereMeshBodySetup = IsosphereMesh->GetBodySetup();
89   Если (ProcMeshBodySetup && IsosphereMeshBodySetup)
91     Записывает в ProcMeshBodySetup->bDoubleSidedGeometry значение IsosphereMeshBodySetup->bDoubleSidedGeometry
```

<a id="sym-799222"></a>

## UDisplayClusterStageIsosphereComponent::IsIsosphereMeshValid

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterStageIsosphereComponent.cpp, строка 96 · function

```
bool UDisplayClusterStageIsosphereComponent::IsIsosphereMeshValid() const
```

AST · строки 96–101

```
98 Возвращает ensureMsgf(IsosphereMesh, TEXT("UDisplayClusterStageIsosphereComponent::IsosphereMesh was not properly loaded")) && ensureMsgf(IsosphereMesh->bAllowCPUAccess, TEXT("UDisplayClusterStageIsosphereComponent::IsosphereMesh does not have Allow CPUAccess enabled"))
```

<a id="sym-799223"></a>

## UDisplayClusterSyncTickComponent::UDisplayClusterSyncTickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSyncTickComponent.cpp, строка 11 · function

```
UDisplayClusterSyncTickComponent::UDisplayClusterSyncTickComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
16 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
17 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
18 Записывает в bAutoActivate значение true
```

<a id="sym-799224"></a>

## UDisplayClusterSyncTickComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterSyncTickComponent.cpp, строка 21 · function

```
void UDisplayClusterSyncTickComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 21–34

```
23 Если (GDisplayCluster->GetOperationMode() != EDisplayClusterOperationMode::Disabled)
27   Если (GDisplayCluster->GetGameMgr()->GetRootActor() == Cast<ADisplayClusterRootActor>(GetOwner()))
29     Вызывает GDisplayCluster->Tick(DeltaTime)
33 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-799225"></a>

## ADisplayClusterTestPatternsActor::ADisplayClusterTestPatternsActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 50 · function

```
ADisplayClusterTestPatternsActor::ADisplayClusterTestPatternsActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–66

```
51 Инициализирует — : Super(ObjectInitializer)
54 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
57 Записывает в PostProcessComponent значение CreateDefaultSubobject<UPostProcessComponent>(TEXT("PostProcessComponent"))
58 Записывает в PostProcessComponent->Priority значение 99999.f
59 Записывает в PostProcessComponent->bUnbound значение true
60 Записывает в PostProcessComponent->bEnabled значение false
63 Вызывает InitializeMaterials()
65 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-799226"></a>

## ADisplayClusterTestPatternsActor::BeginPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 68 · function

```
void ADisplayClusterTestPatternsActor::BeginPlay()
```

AST · строки 68–88

```
71 Записывает в OperationMode значение GDisplayCluster->GetOperationMode()
74 Вызывает OnClusterEvent.BindUObject(this, &ADisplayClusterTestPatternsActor::OnClusterEventHandler)
76 Вызывает IDisplayCluster::Get().GetClusterMgr()->AddClusterEventJsonListener(OnClusterEvent)
79 Записывает в PostProcessComponent->bEnabled значение (OperationMode != EDisplayClusterOperationMode::Cluster)
82 Вызывает CVarCalibrationPattern.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateUObject(this, &ADisplayClusterTestPatternsActor::OnConsoleVariableChangedPattern))
85 Вызывает InitializeInternals()
87 Вызывает Super::BeginPlay()
```

<a id="sym-799227"></a>

## ADisplayClusterTestPatternsActor::EndPlay

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 90 · function

```
void ADisplayClusterTestPatternsActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 90–96

```
93 Вызывает IDisplayCluster::Get().GetClusterMgr()->RemoveClusterEventJsonListener(OnClusterEvent)
95 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-799228"></a>

## ADisplayClusterTestPatternsActor::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 98 · function

```
void ADisplayClusterTestPatternsActor::Tick(float DeltaSeconds)
```

AST · строки 98–129

```
101 Если (OperationMode != EDisplayClusterOperationMode::Disabled)
104   Объявляет — static IDisplayClusterGameManager* const GameMgr = GDisplayCluster->GetGameMgr();
105   Объявляет — ADisplayClusterRootActor* RootActor = GameMgr->GetRootActor();
106   Если (RootActor)
108     Объявляет — const FString LocalNodeId = GDisplayCluster->GetConfigMgr()->GetLocalNodeId();
110     Цикл — for (auto it = ViewportPPSettings.CreateConstIterator(); it; ++it)
112       Если (RootActor->CurrentConfigData != nullptr)
114         Объявляет — UDisplayClusterConfigurationViewport* ViewportCfg = RootActor->CurrentConfigData->GetViewport(LocalNodeId, it->Key);
115         Если (ViewportCfg)
118           Объявляет — FDisplayClusterConfigurationViewport_CustomPostprocessSettings& DstPostProcess = ViewportCfg->RenderSettings.CustomPostprocess.Override;
119           Записывает в DstPostProcess.bIsEnabled значение true
120           Записывает в DstPostProcess.bIsOneFrame значение true
121           Записывает в DstPostProcess.PostProcessSettings значение it->Value
128 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-799229"></a>

## ADisplayClusterTestPatternsActor::InitializeInternals

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 131 · function

```
void ADisplayClusterTestPatternsActor::InitializeInternals()
```

AST · строки 131–150

```
134 Вызывает ViewportPPSettings.Emplace(GStrParamViewportAll, CreatePPSettings(nullptr))
137 Если (OperationMode != EDisplayClusterOperationMode::Disabled)
140   Объявляет — const UDisplayClusterConfigurationClusterNode* Node = GDisplayCluster->GetConfigMgr()->GetLocalNode();
141   Если (Node)
144     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& it : Node->Viewports)
146       Вызывает ViewportPPSettings.Emplace(it.Key, CreatePPSettings(nullptr))
```

<a id="sym-799230"></a>

## ADisplayClusterTestPatternsActor::InitializeMaterials

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 152 · function

```
void ADisplayClusterTestPatternsActor::InitializeMaterials()
```

AST · строки 152–198

```
155 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPSCircles(TEXT("Material'/nDisplay/TestPatterns/Statics/M_TPSCircles.M_TPSCircles'"));
156 Вызывает check(MatTPSCircles.Object)
157 Вызывает CalibrationPatterns.Emplace(FString("TPSCircles"), MatTPSCircles.Object)
160 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPSColoredBars(TEXT("Material'/nDisplay/TestPatterns/Statics/M_TPSColoredBars.M_TPSColoredBars'"));
161 Вызывает check(MatTPSColoredBars.Object)
162 Вызывает CalibrationPatterns.Emplace(FString("TPSColoredBars"), MatTPSColoredBars.Object)
165 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPSGrayBars(TEXT("Material'/nDisplay/TestPatterns/Statics/M_TPSGrayBars.M_TPSGrayBars'"));
166 Вызывает check(MatTPSGrayBars.Object)
167 Вызывает CalibrationPatterns.Emplace(FString("TPSGrayBars"), MatTPSGrayBars.Object)
170 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPSGridCircles(TEXT("Material'/nDisplay/TestPatterns/Statics/M_TPSGridCircles.M_TPSGridCircles'"));
171 Вызывает check(MatTPSGridCircles.Object)
172 Вызывает CalibrationPatterns.Emplace(FString("TPSGridCircles"), MatTPSGridCircles.Object)
175 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPAChevron(TEXT("Material'/nDisplay/TestPatterns/Animated/M_TPAChevron.M_TPAChevron'"));
176 Вызывает check(MatTPAChevron.Object)
177 Вызывает CalibrationPatterns.Emplace(FString("TPAChevron"), MatTPAChevron.Object)
180 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPAGrid(TEXT("Material'/nDisplay/TestPatterns/Animated/M_TPAGrid.M_TPAGrid'"));
181 Вызывает check(MatTPAGrid.Object)
182 Вызывает CalibrationPatterns.Emplace(FString("TPAGrid"), MatTPAGrid.Object)
185 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPAMirroredChevron(TEXT("Material'/nDisplay/TestPatterns/Animated/M_TPAMirroredChevron.M_TPAMirroredChevron'"));
186 Вызывает check(MatTPAMirroredChevron.Object)
187 Вызывает CalibrationPatterns.Emplace(FString("TPAMirroredChevron"), MatTPAMirroredChevron.Object)
190 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPARadar(TEXT("Material'/nDisplay/TestPatterns/Animated/M_TPARadar.M_TPARadar'"));
191 Вызывает check(MatTPARadar.Object)
192 Вызывает CalibrationPatterns.Emplace(FString("TPARadar"), MatTPARadar.Object)
195 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> MatTPAStrips(TEXT("Material'/nDisplay/TestPatterns/Animated/M_TPAStrips.M_TPAStrips'"));
196 Вызывает check(MatTPAStrips.Object)
197 Вызывает CalibrationPatterns.Emplace(FString("TPAStrips"), MatTPAStrips.Object)
```

<a id="sym-799231"></a>

## ADisplayClusterTestPatternsActor::UpdatePattern

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 200 · function

```
void ADisplayClusterTestPatternsActor::UpdatePattern(const TMap<FString,FString> & Params)
```

AST · строки 200–283

```
202 Объявляет — FScopeLock Lock(&InternalsSyncScope);
204 Объявляет — TArray<FString> ViewportIds;
205 Объявляет — FString PatternId;
206 Объявляет — TMap<FString, FMaterialParameter> MaterialParams;
209 Цикл — for (auto it = Params.CreateConstIterator(); it; ++it)
212   Если (it->Key.Equals(GStrParamPatternId))
214     Записывает в PatternId значение it->Value
217   Иначе
217     Если (it->Key.Equals(GStrParamViewportId))
219       Вызывает it->Value.ParseIntoArray(ViewportIds, TEXT(","))
222     Иначе
224       Объявляет — FString StrType;
225       Объявляет — FString StrValue;
228       Если (it->Value.Split(GStrMaterialParamSeparator, &StrType, &StrValue) && !StrType.IsEmpty() && !StrValue.IsEmpty())
231         Если (StrType.Equals(GStrMaterialParamTypeScalar, ESearchCase::IgnoreCase))
233           Вызывает MaterialParams.Emplace(it->Key, FMaterialParameter(EParamType::TypeScalar, StrValue))
236         Иначе
236           Если (StrType.Equals(GStrMaterialParamTypeColor, ESearchCase::IgnoreCase))
238             Вызывает MaterialParams.Emplace(it->Key, FMaterialParameter(EParamType::TypeVector, StrValue))
240           Иначе
242             Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Calibration: Unknown material parameter type: %ls", *StrType)
249 Если (OperationMode != EDisplayClusterOperationMode::Disabled && OperationMode != EDisplayClusterOperationMode::Editor)
251   Перебор — for (const FString& ViewportId : ViewportIds)
254     Если (!ViewportPPSettings.Contains(ViewportId))
256       Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Calibration: Viewport <%ls> not found", *ViewportId)
257       Переходит к следующей итерации — continue;
261     Объявляет — FPostProcessSettings& PPSettings = ViewportPPSettings[ViewportId];
262     Вызывает PPSettings.WeightedBlendables.Array.Empty()
263     Вызывает PPSettings.WeightedBlendables.Array.Add(CreateWeightedBlendable(PatternId))
264     Вызывает SetupMaterialParameters(Cast<UMaterialInstanceDynamic>(PPSettings.WeightedBlendables.Array[0].Object), MaterialParams)
267     Если (ViewportId.Equals(GStrParamViewportAll))
269       Цикл — for (auto it = ViewportPPSettings.CreateIterator(); it; ++it)
271         Записывает в it->Value.WeightedBlendables.Array значение ViewportPPSettings[ViewportId].WeightedBlendables.Array
277 Иначе
279   Вызывает PostProcessComponent->Settings.WeightedBlendables.Array.Empty()
280   Вызывает PostProcessComponent->Settings.WeightedBlendables.Array.Add(CreateWeightedBlendable(PatternId))
281   Вызывает SetupMaterialParameters(Cast<UMaterialInstanceDynamic>(PostProcessComponent->Settings.WeightedBlendables.Array[0].Object), MaterialParams)
```

<a id="sym-799232"></a>

## ADisplayClusterTestPatternsActor::SetupMaterialParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 285 · function

```
void ADisplayClusterTestPatternsActor::SetupMaterialParameters(UMaterialInstanceDynamic * DynamicMaterialInstance,const TMap<FString,FMaterialParameter> & Params) const
```

AST · строки 285–314

```
287 Если (!DynamicMaterialInstance)
289   Завершает вызов без значения
293 Цикл — for (auto it = Params.CreateConstIterator(); it; ++it)
295   Если (it->Value.Type == EParamType::TypeScalar)
297     Вызывает DynamicMaterialInstance->SetScalarParameterValue(FName(*it->Key), DisplayClusterTypesConverter::template FromString<float>(it->Value.Value))
299   Иначе
299     Если (it->Value.Type == EParamType::TypeVector)
301       Объявляет — FLinearColor Value;
303       Объявляет — TArray<FString> ValueComponents;
304       Вызывает it->Value.Value.ParseIntoArray(ValueComponents, TEXT(","))
306       Записывает в Value.R значение (ValueComponents.Num() > 0 ? DisplayClusterTypesConverter::FromString<float>(ValueComponents[0]) : 0.f)
307       Записывает в Value.G значение (ValueComponents.Num() > 1 ? DisplayClusterTypesConverter::FromString<float>(ValueComponents[1]) : 0.f)
308       Записывает в Value.B значение (ValueComponents.Num() > 2 ? DisplayClusterTypesConverter::FromString<float>(ValueComponents[2]) : 0.f)
309       Записывает в Value.A значение (ValueComponents.Num() > 3 ? DisplayClusterTypesConverter::FromString<float>(ValueComponents[3]) : 0.f)
311       Вызывает DynamicMaterialInstance->SetVectorParameterValue(FName(*it->Key), Value)
```

<a id="sym-799233"></a>

## ADisplayClusterTestPatternsActor::CreateMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 316 · function

```
UMaterialInstanceDynamic * ADisplayClusterTestPatternsActor::CreateMaterialInstance(const FString & PatternName)
```

AST · строки 316–330

```
318 Если (!CalibrationPatterns.Contains(PatternName))
320   Вызывает UE_LOGF(LogDisplayClusterGame, Warning, "Calibration: no pattern material found: %ls", *PatternName)
321   Возвращает nullptr
325 Объявляет — UMaterial* const SelectedMat = CalibrationPatterns[PatternName];
327 Объявляет — UMaterialInstanceDynamic* SelectedMatInstance = UMaterialInstanceDynamic::Create(SelectedMat, this);
329 Возвращает SelectedMatInstance
```

<a id="sym-799234"></a>

## ADisplayClusterTestPatternsActor::CreateWeightedBlendable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 332 · function

```
FWeightedBlendable ADisplayClusterTestPatternsActor::CreateWeightedBlendable(const FString & PatternId)
```

AST · строки 332–335

```
334 Возвращает CreateWeightedBlendable(CreateMaterialInstance(PatternId))
```

<a id="sym-799235"></a>

## ADisplayClusterTestPatternsActor::CreateWeightedBlendable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 337 · function

```
FWeightedBlendable ADisplayClusterTestPatternsActor::CreateWeightedBlendable(UMaterialInstanceDynamic * DynamicMaterialInstance)
```

AST · строки 337–343

```
339 Объявляет — FWeightedBlendable NewBlendable;
340 Записывает в NewBlendable.Weight значение 1.f
341 Записывает в NewBlendable.Object значение DynamicMaterialInstance
342 Возвращает NewBlendable
```

<a id="sym-799236"></a>

## ADisplayClusterTestPatternsActor::CreatePPSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 345 · function

```
FPostProcessSettings ADisplayClusterTestPatternsActor::CreatePPSettings(const FString & PatternName)
```

AST · строки 345–348

```
347 Возвращает CreatePPSettings(CreateMaterialInstance(PatternName))
```

<a id="sym-799237"></a>

## ADisplayClusterTestPatternsActor::CreatePPSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 350 · function

```
FPostProcessSettings ADisplayClusterTestPatternsActor::CreatePPSettings(UMaterialInstanceDynamic * DynamicMaterialInstance)
```

AST · строки 350–355

```
352 Объявляет — FPostProcessSettings PPSettings;
353 Вызывает PPSettings.WeightedBlendables.Array.Add(CreateWeightedBlendable(DynamicMaterialInstance))
354 Возвращает PPSettings
```

<a id="sym-799238"></a>

## ADisplayClusterTestPatternsActor::OnConsoleVariableChangedPattern

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 357 · function

```
void ADisplayClusterTestPatternsActor::OnConsoleVariableChangedPattern(IConsoleVariable * Var)
```

AST · строки 357–393

```
360 Объявляет — TArray<FString> ParamArray;
361 Вызывает Var->GetString().ParseIntoArray(ParamArray, TEXT(" "))
364 Объявляет — TMap<FString, FString> ParamMap;
365 Цикл — for (int i = 0; i < ParamArray.Num(); ++i)
368   Если (i == 0)
370     Вызывает ParamMap.Emplace(GStrParamPatternId, ParamArray[i])
373   Иначе
373     Если (i == 1)
375       Вызывает ParamMap.Emplace(GStrParamViewportId, ParamArray[i])
378     Иначе
380       Объявляет — FString MaterialParamName;
381       Объявляет — FString MaterialParamValue;
384       Если (ParamArray[i].Split(GStrMaterialParamSeparator, &MaterialParamName, &MaterialParamValue))
386         Вызывает ParamMap.Emplace(MaterialParamName, MaterialParamValue)
392 Вызывает UpdatePattern(ParamMap)
```

<a id="sym-799239"></a>

## ADisplayClusterTestPatternsActor::OnClusterEventHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterTestPatternsActor.cpp, строка 395 · function

```
void ADisplayClusterTestPatternsActor::OnClusterEventHandler(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 395–409

```
398 Если (Event.Category.Equals(GStrEventCategory, ESearchCase::IgnoreCase))
400   Если (Event.Type.Equals(GStrEventType, ESearchCase::IgnoreCase))
402     Если (Event.Name.Equals(GStrEventName, ESearchCase::IgnoreCase))
405       Вызывает UpdatePattern(Event.Parameters)
```

<a id="sym-799240"></a>

## FEditorWidgetBillboardProxy::GetTypeHash

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 26 · function

```
SIZE_T FEditorWidgetBillboardProxy::GetTypeHash() const
```

AST · строки 26–30

```
28 Объявляет — static size_t UniquePointer;
29 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-799241"></a>

## FEditorWidgetBillboardProxy::FEditorWidgetBillboardProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 33 · function

```
FEditorWidgetBillboardProxy::FEditorWidgetBillboardProxy(const UDisplayClusterWidgetComponent * InComponent)
```

AST · строки 33–64

```
34 Инициализирует — : FPrimitiveSceneProxy(InComponent) , VertexFactory(GetScene().GetFeatureLevel(), "FEditorWidgetBillboardProxy") , Component(InComponent)
38 Записывает в bWillEverBeLit значение false
41 Записывает в bSinglePassGDME значение true
43 Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.Init(1)
44 Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.Init(1, 1)
45 Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.Init(1)
47 Вызывает ENQUEUE_RENDER_COMMAND(FWidgetBillboardProxyInit)( [this](FRHICommandListImmediate& RHICmdList) { this->StaticMeshVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); this->StaticMeshVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; this->StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&this->VertexFactory, Data); this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&this->VertexFactory, Data); this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&this->VertexFactory, Data); this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(&this->VertexFactory, Data, 0); this->StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&this->VertexFactory, Data); this->VertexFactory.SetData(RHICmdList, Data); this->VertexFactory.InitResource(RHICmdList); })
```

<a id="sym-799242"></a>

## FEditorWidgetBillboardProxy::FEditorWidgetBillboardProxy::__anon764d1e460102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 49 · function

```
FEditorWidgetBillboardProxy::FEditorWidgetBillboardProxy::__anon764d1e460102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 49–63

```
48 Захват лямбды — [this]
50 Вызывает this->StaticMeshVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
51 Вызывает this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
52 Вызывает this->StaticMeshVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
54 Объявляет — FLocalVertexFactory::FDataType Data;
55 Вызывает this->StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&this->VertexFactory, Data)
56 Вызывает this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&this->VertexFactory, Data)
57 Вызывает this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&this->VertexFactory, Data)
58 Вызывает this->StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(&this->VertexFactory, Data, 0)
59 Вызывает this->StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&this->VertexFactory, Data)
60 Вызывает this->VertexFactory.SetData(RHICmdList, Data)
62 Вызывает this->VertexFactory.InitResource(RHICmdList)
```

<a id="sym-799243"></a>

## FEditorWidgetBillboardProxy::~FEditorWidgetBillboardProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 66 · function

```
FEditorWidgetBillboardProxy::~FEditorWidgetBillboardProxy()
```

AST · строки 66–72

```
68 Вызывает VertexFactory.ReleaseResource()
69 Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.ReleaseResource()
70 Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
71 Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.ReleaseResource()
```

<a id="sym-799244"></a>

## FEditorWidgetBillboardProxy::GetDynamicMeshElements

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 76 · function

```
void FEditorWidgetBillboardProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 76–190

```
78 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DisplayClusterWidgetComponent_GetDynamicMeshElements)
80 Объявляет — const int32 ElementStride = 4;
81 Объявляет — const int32 WorstCaseVertexBufferSize = ElementStride * Views.Num();
83 Если (!Component.IsValid() || WorstCaseVertexBufferSize <= 0)
85   Завершает вызов без значения
88 Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.Init(WorstCaseVertexBufferSize)
89 Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.Init(WorstCaseVertexBufferSize, 1)
90 Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.Init(WorstCaseVertexBufferSize)
92 Если (const UTextureRenderTarget2D* RenderTarget = Component->GetRenderTarget())
94   Если (const UMaterialInstanceDynamic* MaterialInstance = Component->GetMaterialInstance())
96     Если (const FMaterialRenderProxy* ParentMaterialProxy = MaterialInstance->GetRenderProxy())
98       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
100         Если (VisibilityMap & (1 << ViewIndex))
104           Объявляет — const FSceneView* View = Views[ViewIndex];
106           Объявляет — const FMatrix WorldToLocal = GetLocalToWorld().InverseFast();
107           Объявляет — const FMatrix ViewToLocal = View->ViewMatrices.GetViewToWorld() * WorldToLocal;
108           Объявляет — const FVector TangentX = -ViewToLocal.TransformVector(FVector(1.0f, 0.0f, 0.0f));
109           Объявляет — const FVector TangentY = -ViewToLocal.TransformVector(FVector(0.0f, 1.0f, 0.0f));
110           Объявляет — const FVector TangentZ = -ViewToLocal.TransformVector(FVector(0.0f, 0.0f, 1.0f));
113           Объявляет — const float SizeX = (RenderTarget->SizeX * Component->GetWidgetScale()) * 0.25f;
114           Объявляет — const float SizeY = (RenderTarget->SizeY * Component->GetWidgetScale()) * 0.25f;
116           Объявляет — const float WorldSizeX = SizeX;
117           Объявляет — const float WorldSizeY = SizeY;
119           Объявляет — FLinearColor Color = FLinearColor::White;
121           Объявляет — const int WriteOffset = ElementStride * ViewIndex;
122           Цикл — for (uint32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
124             Объявляет — const int WriteIndex = WriteOffset + VertexIndex;
125             Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(WriteIndex, static_cast<FVector3f>(-TangentX), static_cast<FVector3f>(TangentY), static_cast<FVector3f>(TangentZ))
129             Записывает в StaticMeshVertexBuffers.ColorVertexBuffer.VertexColor(WriteIndex) значение Color.ToFColor(true)
133           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 0) значение FVector3f(-WorldSizeX * TangentY + +WorldSizeY * TangentX)
134           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 1) значение FVector3f(+WorldSizeX * TangentY + +WorldSizeY * TangentX)
135           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 2) значение FVector3f(-WorldSizeX * TangentY + -WorldSizeY * TangentX)
136           Записывает в StaticMeshVertexBuffers.PositionVertexBuffer.VertexPosition(WriteOffset + 3) значение FVector3f(+WorldSizeX * TangentY + -WorldSizeY * TangentX)
138           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 0, 0, FVector2f(0, 0))
139           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 1, 0, FVector2f(0, 1))
140           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 2, 0, FVector2f(1, 0))
141           Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(WriteOffset + 3, 0, FVector2f(1, 1))
144           Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
146           Записывает в Mesh.VertexFactory значение &VertexFactory
147           Записывает в Mesh.MaterialRenderProxy значение ParentMaterialProxy
148           Записывает в Mesh.LCI значение nullptr
149           Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
150           Записывает в Mesh.CastShadow значение false
151           Записывает в Mesh.DepthPriorityGroup значение GetDepthPriorityGroup(View)
152           Записывает в Mesh.Type значение PT_TriangleStrip
153           Записывает в Mesh.bDisableBackfaceCulling значение true
156           Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
157           Записывает в BatchElement.IndexBuffer значение nullptr
158           Записывает в BatchElement.FirstIndex значение 0
159           Записывает в BatchElement.MinVertexIndex значение 0
160           Записывает в BatchElement.MaxVertexIndex значение 3
161           Записывает в BatchElement.NumPrimitives значение 2
162           Записывает в BatchElement.BaseVertexIndex значение WriteOffset
163           Записывает в BatchElement.bPreserveInstanceOrder значение false
165           Записывает в Mesh.bCanApplyViewModeOverrides значение true
166           Записывает в Mesh.bUseWireframeSelectionColoring значение IsSelected()
168           Вызывает Collector.AddMesh(ViewIndex, Mesh)
174   Объявляет — FLocalVertexFactory* VertexFactoryPtr = &VertexFactory;
175   Объявляет — FRHICommandListBase& RHICmdList = Collector.GetRHICommandList();
177   Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.UpdateRHI(RHICmdList)
178   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.UpdateRHI(RHICmdList)
179   Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.UpdateRHI(RHICmdList)
181   Объявляет — FLocalVertexFactory::FDataType Data;
182   Вызывает StaticMeshVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(VertexFactoryPtr, Data)
183   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactoryPtr, Data)
184   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data)
185   Вызывает StaticMeshVertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0)
186   Вызывает StaticMeshVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(VertexFactoryPtr, Data)
187   Вызывает VertexFactoryPtr->SetData(RHICmdList, Data)
188   Вызывает VertexFactoryPtr->UpdateRHI(RHICmdList)
```

<a id="sym-799245"></a>

## FEditorWidgetBillboardProxy::GetViewRelevance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 192 · function

```
FPrimitiveViewRelevance FEditorWidgetBillboardProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 192–206

```
194 Объявляет — FPrimitiveViewRelevance Result;
195 Если (Component.IsValid() && Component->GetMaterialInstance())
197   Вызывает Component->GetMaterialInstance()->GetRelevance_Concurrent(GetScene().GetShaderPlatform()).SetPrimitiveViewRelevance(Result)
200 Записывает в Result.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.WidgetComponents
201 Записывает в Result.bDynamicRelevance значение true
202 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
203 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
205 Возвращает Result
```

<a id="sym-799246"></a>

## FEditorWidgetBillboardProxy::CanBeOccluded

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 208 · function

```
bool FEditorWidgetBillboardProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–211

```
210 Возвращает false
```

<a id="sym-799247"></a>

## FEditorWidgetBillboardProxy::GetLightRelevance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 213 · function

```
void FEditorWidgetBillboardProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 213–219

```
215 Записывает в bDynamic значение false
216 Записывает в bRelevant значение false
217 Записывает в bLightMapped значение false
218 Записывает в bShadowMapped значение false
```

<a id="sym-799248"></a>

## FEditorWidgetBillboardProxy::GetMemoryFootprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 221 · function

```
uint32 FEditorWidgetBillboardProxy::GetMemoryFootprint(void) const
```

AST · строки 221–221

```
221 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-799249"></a>

## FEditorWidgetBillboardProxy::GetAllocatedSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 223 · function

```
uint32 FEditorWidgetBillboardProxy::GetAllocatedSize(void) const
```

AST · строки 223–223

```
223 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-799250"></a>

## UDisplayClusterWidgetComponent::UDisplayClusterWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 237 · function

```
UDisplayClusterWidgetComponent::UDisplayClusterWidgetComponent()
```

AST · строки 237–242

```
239 Ветка препроцессора — #if WITH_EDITOR
240   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UDisplayClusterWidgetComponent::OnWorldCleanup)
```

<a id="sym-799251"></a>

## UDisplayClusterWidgetComponent::~UDisplayClusterWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 244 · function

```
UDisplayClusterWidgetComponent::~UDisplayClusterWidgetComponent()
```

AST · строки 244–249

```
246 Ветка препроцессора — #if WITH_EDITOR
247   Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
```

<a id="sym-799252"></a>

## UDisplayClusterWidgetComponent::SetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 251 · function

```
void UDisplayClusterWidgetComponent::SetWidgetScale(float NewValue)
```

Выполняет присваивание WidgetScale из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в WidgetScale значение NewValue
```

<a id="sym-799253"></a>

## UDisplayClusterWidgetComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 256 · function

```
void UDisplayClusterWidgetComponent::OnRegister()
```

AST · строки 256–288

```
259 Записывает в CurrentDrawSize значение DrawSize
261 Вызывает UPrimitiveComponent::OnRegister()
263 Ветка препроцессора — #if !UE_SERVER
264   Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &ThisClass::OnLevelRemovedFromWorld)
266   Если ( !IsRunningDedicatedServer() )
268     Объявляет — const bool bIsGameWorld = GetWorld()->IsGameWorld();
269     Если ( Space != EWidgetSpace::Screen )
271       Если ( CanReceiveHardwareInput() && bIsGameWorld )
273         Объявляет — TSharedPtr<SViewport> GameViewportWidget = GEngine->GetGameViewportWidget();
274         Вызывает RegisterHitTesterWithViewport(GameViewportWidget)
277       Если ( !WidgetRenderer && !GUsingNullRHI )
279         Записывает в WidgetRenderer значение new FWidgetRenderer(bApplyGammaCorrection)
283     Записывает в BodySetup значение nullptr
```

<a id="sym-799254"></a>

## UDisplayClusterWidgetComponent::OnUnregister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 290 · function

```
void UDisplayClusterWidgetComponent::OnUnregister()
```

AST · строки 290–308

```
292 Ветка препроцессора — #if !UE_SERVER
293   Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
295   Если ( GetWorld()->IsGameWorld() )
297     Объявляет — TSharedPtr<SViewport> GameViewportWidget = GEngine->GetGameViewportWidget();
298     Если ( GameViewportWidget.IsValid() )
300       Вызывает UnregisterHitTesterWithViewport(GameViewportWidget)
307 Вызывает UPrimitiveComponent::OnUnregister()
```

<a id="sym-799255"></a>

## UDisplayClusterWidgetComponent::CreateSceneProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 310 · function

```
FPrimitiveSceneProxy * UDisplayClusterWidgetComponent::CreateSceneProxy()
```

AST · строки 310–327

```
312 Ветка препроцессора — #if WITH_EDITOR
313   Если (GEditor && !GetOwner()->HasAnyFlags(RF_Transient) && WidgetRenderer)
319     Вызывает RequestRenderUpdate()
320     Записывает в LastWidgetRenderTime значение 0
322     Возвращает new FEditorWidgetBillboardProxy(this)
326 Возвращает Super::CreateSceneProxy()
```

<a id="sym-799256"></a>

## UDisplayClusterWidgetComponent::OnWorldCleanup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.cpp, строка 330 · function

```
void UDisplayClusterWidgetComponent::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 330–342

```
332 Объявляет — const UWorld* World = GetWorld();
334 Если (World == InWorld && bCleanupResources && World != nullptr)
336   Если (!World->IsGameWorld())
339     Вызывает ReleaseResources()
```

<a id="sym-799257"></a>

## UDisplayClusterWidgetComponent::UDisplayClusterWidgetComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 17 · prototype

```
UDisplayClusterWidgetComponent::UDisplayClusterWidgetComponent()
```

[Разбор связанной реализации](symbols-0800.md#sym-799250)

<a id="sym-799258"></a>

## UDisplayClusterWidgetComponent::SetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 20 · prototype

```
void UDisplayClusterWidgetComponent::SetWidgetScale(float NewValue)
```

[Разбор связанной реализации](symbols-0800.md#sym-799252)

<a id="sym-799259"></a>

## UDisplayClusterWidgetComponent::GetWidgetScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 21 · function

```
float UDisplayClusterWidgetComponent::GetWidgetScale() const
```

AST · строки 21–21

```
21 Возвращает WidgetScale
```

<a id="sym-799260"></a>

## UDisplayClusterWidgetComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 23 · prototype

```
void UDisplayClusterWidgetComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0800.md#sym-799253)

<a id="sym-799261"></a>

## UDisplayClusterWidgetComponent::OnUnregister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 24 · prototype

```
void UDisplayClusterWidgetComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0800.md#sym-799254)

<a id="sym-799262"></a>

## UDisplayClusterWidgetComponent::CreateSceneProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 26 · prototype

```
FPrimitiveSceneProxy * UDisplayClusterWidgetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0800.md#sym-799255)

<a id="sym-799263"></a>

## UDisplayClusterWidgetComponent::OnWorldCleanup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterWidgetComponent.h, строка 29 · prototype

```
void UDisplayClusterWidgetComponent::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0800.md#sym-799256)

<a id="sym-799264"></a>

## UDisplayClusterXformComponent::UDisplayClusterXformComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 11 · function

```
UDisplayClusterXformComponent::UDisplayClusterXformComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–26

```
12 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITOR , bEnableGizmo(true) , BaseGizmoScale(0.5f, 0.5f, 0.5f) , GizmoScaleMultiplier(1.f)
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (GIsEditor && !IsRunningCommandlet())
22     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> ProxyMeshRef(TEXT("/nDisplay/Meshes/sm_nDisplayXform"));
23     Записывает в ProxyMesh значение ProxyMeshRef.Object
```

<a id="sym-799265"></a>

## UDisplayClusterXformComponent::SetVisualizationScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 29 · function

```
void UDisplayClusterXformComponent::SetVisualizationScale(float Scale)
```

AST · строки 29–33

```
31 Записывает в GizmoScaleMultiplier значение Scale
32 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799266"></a>

## UDisplayClusterXformComponent::SetVisualizationEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 35 · function

```
void UDisplayClusterXformComponent::SetVisualizationEnabled(bool bEnabled)
```

AST · строки 35–39

```
37 Записывает в bEnableGizmo значение bEnabled
38 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799267"></a>

## UDisplayClusterXformComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 43 · function

```
void UDisplayClusterXformComponent::OnRegister()
```

AST · строки 43–68

```
45 Ветка препроцессора — #if WITH_EDITOR
46   Если (GIsEditor && !IsRunningCommandlet())
48     Если (ProxyMeshComponent == nullptr)
50       Записывает в ProxyMeshComponent значение NewObject<UStaticMeshComponent>(this, NAME_None, RF_Transactional | RF_TextExportTransient)
51       Вызывает ProxyMeshComponent->SetupAttachment(this)
52       Вызывает ProxyMeshComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
53       Вызывает ProxyMeshComponent->SetMobility(EComponentMobility::Movable)
54       Вызывает ProxyMeshComponent->SetIsVisualizationComponent(true)
55       Вызывает ProxyMeshComponent->SetStaticMesh(ProxyMesh)
56       Вызывает ProxyMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
57       Записывает в ProxyMeshComponent->bHiddenInGame значение true
58       Записывает в ProxyMeshComponent->CastShadow значение false
59       Записывает в ProxyMeshComponent->CreationMethod значение CreationMethod
60       Вызывает ProxyMeshComponent->RegisterComponentWithWorld(GetWorld())
64   Вызывает RefreshVisualRepresentation()
67 Вызывает Super::OnRegister()
```

<a id="sym-799268"></a>

## UDisplayClusterXformComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 71 · function

```
void UDisplayClusterXformComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 71–76

```
73 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
75 Вызывает RefreshVisualRepresentation()
```

<a id="sym-799269"></a>

## UDisplayClusterXformComponent::RefreshVisualRepresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/EngineClasses/Scene/DisplayClusterXformComponent.cpp, строка 78 · function

```
void UDisplayClusterXformComponent::RefreshVisualRepresentation()
```

AST · строки 78–95

```
81 Если (ProxyMeshComponent && ProxyMeshComponent->GetStaticMesh() != ProxyMesh)
83   Вызывает ProxyMeshComponent->SetStaticMesh(ProxyMesh)
85   Записывает в bEnableGizmo значение true
86   Записывает в BaseGizmoScale значение FVector::OneVector
87   Записывает в GizmoScaleMultiplier значение 1.f
90 Если (ProxyMeshComponent)
92   Вызывает ProxyMeshComponent->SetVisibility(bEnableGizmo)
93   Вызывает ProxyMeshComponent->SetWorldScale3D(BaseGizmoScale * GizmoScaleMultiplier)
```

<a id="sym-799270"></a>

## IPDisplayClusterGameManager::~IPDisplayClusterGameManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Game/IPDisplayClusterGameManager.h, строка 17 · prototype

```
IPDisplayClusterGameManager::~IPDisplayClusterGameManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799271"></a>

## FDisplayClusterAppExit::ExitApplication

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterAppExit.cpp, строка 15 · function

```
void FDisplayClusterAppExit::ExitApplication(const FString & Msg,EExitType ExitType)
```

AST · строки 15–61

```
17 Если (GEngine && GEngine->IsEditor())
19   Ветка препроцессора — #if WITH_EDITOR
20     Вызывает UE_LOGF(LogDisplayClusterModule, Log, "PIE end requested - %ls", *Msg)
21     Вызывает GUnrealEd->RequestEndPlayMap()
24 Иначе
26   Если (ExitType == EExitType::Normal)
28     Если (!IsEngineExitRequested())
30       Вызывает UE_LOGF(LogDisplayClusterModule, Log, "Exit requested - %ls", *Msg)
32       Если (IsInGameThread())
34         Вызывает FPlatformMisc::RequestExit(false)
36       Иначе
41         Вызывает AsyncTask(ENamedThreads::GameThread, []() { FPlatformMisc::RequestExit(false); })
48   Иначе
48     Если (ExitType == EExitType::KillImmediately)
50       Вызывает UE_LOGF(LogDisplayClusterModule, Error, "KillImmediately requested - %ls", *Msg)
53       Ветка препроцессора — #if PLATFORM_LINUX
54         Вызывает ExitApplication(Msg, EExitType::Normal)
55         Ветка препроцессора — #else
56           Объявляет — FProcHandle hProc = FPlatformProcess::OpenProcess(FPlatformProcess::GetCurrentProcessId());
57           Вызывает FPlatformProcess::TerminateProc(hProc, true)
```

<a id="sym-799272"></a>

## FDisplayClusterAppExit::ExitApplication::__anon39fbfe0c0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterAppExit.cpp, строка 42 · function

```
FDisplayClusterAppExit::ExitApplication::__anon39fbfe0c0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Вызывает FPlatformMisc::RequestExit(false)
```

<a id="sym-799273"></a>

## FDisplayClusterAppExit::ExitApplication

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterAppExit.h, строка 23 · prototype

```
void FDisplayClusterAppExit::ExitApplication(const FString & Msg,EExitType ExitType=FDisplayClusterAppExit::EExitType::Normal)
```

[Разбор связанной реализации](symbols-0800.md#sym-799271)

<a id="sym-799274"></a>

## FDisplayClusterConsoleExec::Exec

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterConsoleExec.cpp, строка 12 · function

```
bool FDisplayClusterConsoleExec::Exec(const FDisplayClusterClusterEventJson & InEvent)
```

AST · строки 12–29

```
15 Объявляет — const FString* const ExecString = InEvent.Parameters.Find("ExecString");
16 Если (!ExecString || ExecString->IsEmpty())
18   Вызывает UE_LOGF(LogDisplayClusterModule, Warning, "ConsoleExec ignoring cluster event with no ExecString")
19   Возвращает false
23 Объявляет — const FString* const RequestedExecutor = InEvent.Parameters.Find("Executor");
25 Вызывает UE_LOGF(LogDisplayClusterModule, Verbose, "ConsoleExec cluster event: Executor='%ls', ExecString='%ls'", RequestedExecutor ? **RequestedExecutor : TEXT(""), **ExecString)
28 Возвращает Exec(RequestedExecutor ? **RequestedExecutor : FString(), *ExecString)
```

<a id="sym-799275"></a>

## FDisplayClusterConsoleExec::Exec

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterConsoleExec.cpp, строка 31 · function

```
bool FDisplayClusterConsoleExec::Exec(const FString & InExecutorName,const FString & InExecCommand)
```

AST · строки 31–75

```
33 Если (InExecCommand.IsEmpty())
35   Возвращает false
38 Вызывает UE_LOGF(LogDisplayClusterModule, Log, "ConsoleExec command: Executor='%ls', ExecString='%ls'", *InExecutorName, *InExecCommand)
40 Если (!InExecutorName.IsEmpty())
42   Объявляет — const FName FeatureName = IConsoleCommandExecutor::ModularFeatureName();
43   Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = IModularFeatures::Get().GetModularFeatureImplementations<IConsoleCommandExecutor>(FeatureName);
45   Объявляет — const FName ExecutorName = *InExecutorName;
46   Перебор — for (IConsoleCommandExecutor* CommandExecutor : CommandExecutors)
48     Если (CommandExecutor->GetName() == ExecutorName)
50       Возвращает CommandExecutor->Exec(*InExecCommand)
54   Вызывает UE_LOGF(LogDisplayClusterModule, Warning, "ConsoleExec couldn't find requested executor: %ls", *InExecutorName)
55   Возвращает false
57 Иначе
61   Если (GEngine)
63     Если (ULocalPlayer* const Player = GEngine->GetDebugLocalPlayer())
65       Возвращает Player->Exec(Player->GetWorld(), *InExecCommand, *GLog)
67     Иначе
69       Возвращает GEngine->Exec(nullptr, *InExecCommand, *GLog)
74 Возвращает false
```

<a id="sym-799276"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterBarrier)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-799277"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterBarrierGP)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799278"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799279"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterCluster)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799280"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799281"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799282"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterFailover)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799283"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterGame)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799284"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterModule)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799285"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterNetwork)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799286"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterRender)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799287"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterRenderSync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799288"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterViewport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-799289"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterBarrier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-799290"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterBarrierGP,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799291"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799292"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterCluster,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799293"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799294"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799295"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterFailover,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799296"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterGame,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799297"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799298"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterNetwork,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799299"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterRender,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799300"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterRenderSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799301"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterLog.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterViewport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-799302"></a>

## FDisplayClusterSceneComponentRef::GetOrFindSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterObjectRef.cpp, строка 5 · function

```
USceneComponent * FDisplayClusterSceneComponentRef::GetOrFindSceneComponent() const
```

AST · строки 5–39

```
7 Объявляет — FScopeLock lock(&DataGuard);
9 Если (!IsDefinedSceneComponent())
11   Возвращает nullptr
14 Если (!IsSceneComponentValid())
16   Вызывает ComponentPtr.Reset()
18   Объявляет — AActor* Actor = GetOrFindSceneActor();
19   Если (Actor)
21     Перебор — for (UActorComponent* ItActorComponent : Actor->GetComponents())
24       Если (ItActorComponent && ItActorComponent->GetFName() == ComponentName)
26         Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(ItActorComponent);
27         Если (SceneComponent)
29           Записывает в ComponentPtr значение TWeakObjectPtr<USceneComponent>(SceneComponent)
30           Возвращает SceneComponent
38 Возвращает ComponentPtr.Get()
```

<a id="sym-799303"></a>

## FDisplayClusterTickableGameObject::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterTickableGameObject.cpp, строка 5 · function

```
void FDisplayClusterTickableGameObject::Tick(float DeltaTime)
```

AST · строки 5–11

```
7 Если (TickEvent.IsBound())
9   Вызывает TickEvent.Broadcast(DeltaTime)
```

<a id="sym-799304"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterTypesConverterPrivate.h, строка 14 · function

```
FString DisplayClusterTypesConverter::ToString(const EDisplayClusterCommResult & From)
```

Границы Ctags · строки 14–35

```
16 Выбор ветви — switch (From)
18   Ветка EDisplayClusterCommResult::Ok
19     Возвращает FString("Ok")
20   Ветка EDisplayClusterCommResult::WrongRequestData
21     Возвращает FString("WrongRequestData")
22   Ветка EDisplayClusterCommResult::WrongResponseData
23     Возвращает FString("WrongResponseData")
24   Ветка EDisplayClusterCommResult::NetworkError
25     Возвращает FString("NetworkError")
26   Ветка EDisplayClusterCommResult::NotImplemented
27     Возвращает FString("NotImplemented")
28   Ветка EDisplayClusterCommResult::NotAllowed
29     Возвращает FString("NotAllowed")
30   Ветка EDisplayClusterCommResult::InternalError
31     Возвращает FString("InternalError")
32   Ветка default
33     Возвращает FString("Unknown")
```

<a id="sym-799305"></a>

## DisplayClusterTypesConverter::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterTypesConverterPrivate.h, строка 37 · function

```
FString DisplayClusterTypesConverter::ToString(const EDisplayClusterBarrierWaitResult & From)
```

Границы Ctags · строки 37–52

```
39 Выбор ветви — switch (From)
41   Ветка EDisplayClusterBarrierWaitResult::Ok
42     Возвращает FString("Ok")
43   Ветка EDisplayClusterBarrierWaitResult::NotActive
44     Возвращает FString("NotActive")
45   Ветка EDisplayClusterBarrierWaitResult::TimeOut
46     Возвращает FString("TimeOut")
47   Ветка EDisplayClusterBarrierWaitResult::NotAllowed
48     Возвращает FString("NotAllowed")
49   Ветка default
50     Возвращает FString("Unknown")
```

<a id="sym-799306"></a>

## FDisplayClusterWatchdogTimer::FDisplayClusterWatchdogTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 9 · function

```
FDisplayClusterWatchdogTimer::FDisplayClusterWatchdogTimer(const FString & InTimerName)
```

AST · строки 9–13

```
10 Инициализирует — : TimerName(InTimerName)
12 Вызывает ThreadObj.Reset(FRunnableThread::Create(this, *(TimerName + FString("_thread")), 128 * 1024, TPri_Normal))
```

<a id="sym-799307"></a>

## FDisplayClusterWatchdogTimer::~FDisplayClusterWatchdogTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 15 · function

```
FDisplayClusterWatchdogTimer::~FDisplayClusterWatchdogTimer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
18 Вызывает Stop()
```

<a id="sym-799308"></a>

## FDisplayClusterWatchdogTimer::SetTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 22 · function

```
bool FDisplayClusterWatchdogTimer::SetTimer(const uint32 InTimeout)
```

AST · строки 22–40

```
24 Объявляет — FScopeLock Lock(&InternalsCS);
27 Если (bIsTimerSet)
29   Возвращает false
33 Записывает в bIsTimerSet значение true
34 Записывает в Timeout значение InTimeout
37 Вызывает EvtStartTimer->Trigger()
39 Возвращает true
```

<a id="sym-799309"></a>

## FDisplayClusterWatchdogTimer::ResetTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 42 · function

```
void FDisplayClusterWatchdogTimer::ResetTimer()
```

AST · строки 42–54

```
44 Объявляет — FScopeLock Lock(&InternalsCS);
47 Если (bIsTimerSet)
50   Записывает в bTimerWasReset значение true
52   Вызывает EvtWaitableObject->Trigger()
```

<a id="sym-799310"></a>

## FDisplayClusterWatchdogTimer::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 56 · function

```
uint32 FDisplayClusterWatchdogTimer::Run()
```

AST · строки 56–108

```
58 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Watchdog %ls: working thread started", *TimerName)
60 Цикл с условием — while (!bThreadExitRequested)
63   Вызывает EvtStartTimer->Wait()
66   Если (bThreadExitRequested)
68     Выходит из ближайшего цикла или switch — break;
71   Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Watchdog %ls: timer set - %u ms", *TimerName, Timeout)
74   Вызывает EvtWaitableObject->Wait(Timeout)
77   Если (bThreadExitRequested)
79     Выходит из ближайшего цикла или switch — break;
83   Объявляет — FScopeLock Lock(&InternalsCS);
86   Если (!bTimerWasReset)
88     Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Watchdog %ls: timeout!", *TimerName)
89     Вызывает OnWatchdogTimeOut().Broadcast()
91   Иначе
93     Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Watchdog %ls: timer reset", *TimerName)
97   Записывает в bIsTimerSet значение false
98   Записывает в bTimerWasReset значение false
100   Вызывает EvtStartTimer->Reset()
101   Вызывает EvtWaitableObject->Reset()
105 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Watchdog %ls: working thread finished", *TimerName)
107 Возвращает 0
```

<a id="sym-799311"></a>

## FDisplayClusterWatchdogTimer::Stop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.cpp, строка 110 · function

```
void FDisplayClusterWatchdogTimer::Stop()
```

AST · строки 110–124

```
113 Записывает в bThreadExitRequested значение true
116 Вызывает EvtStartTimer->Trigger()
117 Вызывает EvtWaitableObject->Trigger()
120 Если (ThreadObj)
122   Вызывает ThreadObj->WaitForCompletion()
```

<a id="sym-799312"></a>

## FDisplayClusterWatchdogTimer::FDisplayClusterWatchdogTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 19 · prototype

```
FDisplayClusterWatchdogTimer::FDisplayClusterWatchdogTimer(const FString & InTimerName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799306)

<a id="sym-799313"></a>

## FDisplayClusterWatchdogTimer::~FDisplayClusterWatchdogTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 20 · prototype

```
FDisplayClusterWatchdogTimer::~FDisplayClusterWatchdogTimer()
```

[Разбор связанной реализации](symbols-0800.md#sym-799307)

<a id="sym-799314"></a>

## FDisplayClusterWatchdogTimer::SetTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 24 · prototype

```
bool FDisplayClusterWatchdogTimer::SetTimer(const uint32 InTimeout)
```

[Разбор связанной реализации](symbols-0800.md#sym-799308)

Комментарий исходника

```
Start watchdog timer with specified timeout duration (ms)
```

<a id="sym-799315"></a>

## FDisplayClusterWatchdogTimer::ResetTimer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 26 · prototype

```
void FDisplayClusterWatchdogTimer::ResetTimer()
```

[Разбор связанной реализации](symbols-0800.md#sym-799309)

Комментарий исходника

```
Reset timer before it's timed out
```

<a id="sym-799316"></a>

## FDisplayClusterWatchdogTimer::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 29 · function

```
const FString & FDisplayClusterWatchdogTimer::GetName() const
```

Границы Ctags · строки 29–32

```
31 Возвращает TimerName
```

<a id="sym-799317"></a>

## FDisplayClusterWatchdogTimer::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 35 · prototype

```
FDisplayClusterWatchdogTimer::DECLARE_EVENT(FDisplayClusterWatchdogTimer,FWatchdogTimeoutEvent)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (FDisplayClusterWatchdogTimer,FWatchdogTimeoutEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-799318"></a>

## FDisplayClusterWatchdogTimer::OnWatchdogTimeOut

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 36 · function

```
FWatchdogTimeoutEvent & FDisplayClusterWatchdogTimer::OnWatchdogTimeOut()
```

Границы Ctags · строки 36–39

```
38 Возвращает WatchdogTimeOutEvent
```

<a id="sym-799319"></a>

## FDisplayClusterWatchdogTimer::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 45 · prototype

```
uint32 FDisplayClusterWatchdogTimer::Run()
```

[Разбор связанной реализации](symbols-0800.md#sym-799310)

Комментарий исходника

```

FRunnable
```

<a id="sym-799320"></a>

## FDisplayClusterWatchdogTimer::Stop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Misc/DisplayClusterWatchdogTimer.h, строка 46 · prototype

```
void FDisplayClusterWatchdogTimer::Stop()
```

[Разбор связанной реализации](symbols-0800.md#sym-799311)

<a id="sym-799321"></a>

## FDisplayClusterBarrier::FDisplayClusterBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 9 · function

```
FDisplayClusterBarrier::FDisplayClusterBarrier(const FString & InName,const TSet<FString> & InCallersAllowed,const uint32 InTimeout)
```

AST · строки 9–25

```
10 Инициализирует — : Name(InName) , CallersAllowed(InCallersAllowed) , Timeout(InTimeout) , WatchdogTimer(InName + TEXT("_watchdog"))
15 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Initialized barrier '%ls' with timeout %u ms and threads limit: %u", *Name, Timeout, CallersAllowed.Num())
17 Объявляет — int32 Idx = 0;
18 Перебор — for (const FString& CallerId : CallersAllowed)
20   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': client (%d): '%ls'", *Name, Idx++, *CallerId)
24 Вызывает WatchdogTimer.OnWatchdogTimeOut().AddRaw(this, &FDisplayClusterBarrier::HandleBarrierTimeout)
```

<a id="sym-799322"></a>

## FDisplayClusterBarrier::~FDisplayClusterBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 27 · function

```
FDisplayClusterBarrier::~FDisplayClusterBarrier()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает Deactivate()
```

<a id="sym-799323"></a>

## FDisplayClusterBarrier::Activate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 34 · function

```
bool FDisplayClusterBarrier::Activate()
```

AST · строки 34–52

```
36 Объявляет — FScopeLock Lock(&DataCS);
38 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': activating...", *Name)
40 Если (!bActive)
42   Записывает в bActive значение true
43   Вызывает CallersAwaiting.Reset()
46   Вызывает EventOutputGateOpen->Reset()
48   Вызывает EventInputGateOpen->Trigger()
51 Возвращает true
```

<a id="sym-799324"></a>

## FDisplayClusterBarrier::Deactivate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 54 · function

```
void FDisplayClusterBarrier::Deactivate()
```

AST · строки 54–74

```
56 Объявляет — FScopeLock Lock(&DataCS);
58 Если (bActive)
60   Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': deactivating...", *Name)
62   Записывает в bActive значение false
65   Вызывает EventInputGateOpen->Trigger()
66   Вызывает EventOutputGateOpen->Trigger()
69   Вызывает CallersAwaiting.Reset()
72   Вызывает WatchdogTimer.ResetTimer()
```

<a id="sym-799325"></a>

## FDisplayClusterBarrier::IsActivated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 76 · function

```
bool FDisplayClusterBarrier::IsActivated() const
```

AST · строки 76–80

```
78 Объявляет — FScopeLock Lock(&DataCS);
79 Возвращает bActive
```

<a id="sym-799326"></a>

## FDisplayClusterBarrier::Wait

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 83 · function

```
EDisplayClusterBarrierWaitResult FDisplayClusterBarrier::Wait(const FString & CallerId,double * ThreadWaitTime,double * BarrierWaitTime)
```

AST · строки 83–227

```
85 Вызывает UE_LOGF(LogDisplayClusterBarrier, VeryVerbose, "Barrier '%ls': caller arrived '%ls'", *Name, *CallerId)
87 Объявляет — double ThreadWaitTimeStart = 0;
90 Объявляет — FScopeLock LockEntrance(&EntranceCS);
95 Вызывает EventInputGateOpen->Wait()
98 Объявляет — FScopeLock LockData(&DataCS);
101 Если (CallersTimedout.Contains(CallerId))
103   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': caller '%ls' not allowed to join, it has been timed out previously", *Name, *CallerId)
104   Возвращает EDisplayClusterBarrierWaitResult::TimeOut
108 Если (!bActive)
110   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': not active", *Name)
111   Возвращает EDisplayClusterBarrierWaitResult::NotActive
115 Если (!CallersAllowed.Contains(CallerId))
117   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': caller '%ls' not allowed to join, no permission", *Name, *CallerId)
118   Возвращает EDisplayClusterBarrierWaitResult::NotAllowed
122 Вызывает CallersAwaiting.Add(CallerId)
125 Если (bActive)
128   Записывает в ThreadWaitTimeStart значение FPlatformTime::Seconds()
133   Если (CallersAwaiting.Num() == 1)
135     Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': sync start, cycle %llu", *Name, SyncCycleCounter)
138     Вызывает HandleBarrierPreSyncStart()
140     Записывает в BarrierWaitTimeStart значение ThreadWaitTimeStart
141     Вызывает WatchdogTimer.SetTimer(Timeout)
144   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': awaiting threads amount - %d", *Name, CallersAwaiting.Num())
151   Если (CallersAwaiting.Num() == CallersAllowed.Num())
153     Записывает в BarrierWaitTimeFinish значение FPlatformTime::Seconds()
154     Записывает в BarrierWaitTimeOverall значение BarrierWaitTimeFinish - BarrierWaitTimeStart
156     Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': sync end, cycle %llu, barrier wait time %f", *Name, SyncCycleCounter, BarrierWaitTimeOverall)
159     Операция — ++SyncCycleCounter
162     Вызывает WatchdogTimer.ResetTimer()
165     Вызывает HandleBarrierPreSyncEnd()
168     Вызывает EventInputGateOpen->Reset()
169     Вызывает EventOutputGateOpen->Trigger()
176 Вызывает EventOutputGateOpen->Wait()
179 Объявляет — const double ThreadWaitTimeFinish = FPlatformTime::Seconds();
182 Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': caller '%ls' is leaving the barrier", *Name, *CallerId)
185 Объявляет — FScopeLock LockData(&DataCS);
189 Если (!CallersToForget.IsEmpty())
191   Записывает в CallersAwaiting значение CallersAwaiting.Difference(CallersToForget)
192   Записывает в CallersAllowed значение CallersAllowed.Difference(CallersToForget)
193   Вызывает CallersToForget.Reset()
197 Вызывает CallersAwaiting.Remove(CallerId)
200 Если (bActive)
203   Если (CallersAwaiting.IsEmpty())
205     Вызывает EventOutputGateOpen->Reset()
206     Вызывает EventInputGateOpen->Trigger()
213 Если (BarrierWaitTime)
215   Записывает в *BarrierWaitTime значение BarrierWaitTimeOverall
219 Если (ThreadWaitTime)
221   Записывает в *ThreadWaitTime значение ThreadWaitTimeFinish - ThreadWaitTimeStart
224 Вызывает UE_LOGF(LogDisplayClusterBarrier, VeryVerbose, "Barrier '%ls': caller left '%ls'", *Name, *CallerId)
226 Возвращает EDisplayClusterBarrierWaitResult::Ok
```

<a id="sym-799327"></a>

## FDisplayClusterBarrier::WaitWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 229 · function

```
EDisplayClusterBarrierWaitResult FDisplayClusterBarrier::WaitWithData(const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,double * OutThreadWaitTime,double * OutBarrierWaitTime)
```

AST · строки 229–251

```
232 Объявляет — FScopeLock Lock(&CommDataCS);
234 Вызывает ClientsRequestData.Emplace(CallerId, RequestData)
238 Объявляет — const EDisplayClusterBarrierWaitResult WaitResult = Wait(CallerId, OutThreadWaitTime, OutBarrierWaitTime);
241 Объявляет — FScopeLock Lock(&CommDataCS);
243 Если (TArray<uint8>* const FoundThreadResponseData = ClientsResponseData.Find(CallerId))
245   Записывает в OutResponseData значение MoveTemp(*FoundThreadResponseData)
246   Вызывает ClientsResponseData.Remove(CallerId)
250 Возвращает WaitResult
```

<a id="sym-799328"></a>

## FDisplayClusterBarrier::UnregisterSyncCaller

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 253 · function

```
void FDisplayClusterBarrier::UnregisterSyncCaller(const FString & CallerId)
```

AST · строки 253–306

```
255 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': unregistering caller '%ls'...", *Name, *CallerId)
257 Объявляет — FScopeLock Lock(&DataCS);
260 Если (CallersDropped.Contains(CallerId))
262   Завершает вызов без значения
264 Иначе
266   Вызывает CallersDropped.Add(CallerId)
270 Если (CallersAwaiting.IsEmpty())
272   Вызывает CallersAllowed.Remove(CallerId)
273   Завершает вызов без значения
276 Иначе
278   Вызывает CallersAwaiting.Add(CallerId)
279   Вызывает CallersToForget.Add(CallerId)
283 Если (CallersAwaiting.Num() == CallersAllowed.Num())
287   Если (!CallersToForget.IsEmpty())
289     Записывает в CallersAwaiting значение CallersAwaiting.Difference(CallersToForget)
290     Записывает в CallersAllowed значение CallersAllowed.Difference(CallersToForget)
291     Вызывает CallersToForget.Reset()
294   Записывает в BarrierWaitTimeFinish значение FPlatformTime::Seconds()
295   Записывает в BarrierWaitTimeOverall значение BarrierWaitTimeFinish - BarrierWaitTimeStart
297   Вызывает UE_LOGF(LogDisplayClusterBarrier, Verbose, "Barrier '%ls': sync end, barrier wait time %f", *Name, BarrierWaitTimeOverall)
300   Вызывает WatchdogTimer.ResetTimer()
303   Вызывает EventInputGateOpen->Reset()
304   Вызывает EventOutputGateOpen->Trigger()
```

<a id="sym-799329"></a>

## FDisplayClusterBarrier::HandleBarrierPreSyncStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 308 · function

```
void FDisplayClusterBarrier::HandleBarrierPreSyncStart()
```

AST · строки 308–310

```
309 Пустое тело функции.
```

<a id="sym-799330"></a>

## FDisplayClusterBarrier::HandleBarrierPreSyncEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 312 · function

```
void FDisplayClusterBarrier::HandleBarrierPreSyncEnd()
```

AST · строки 312–320

```
315 Объявляет — FDisplayClusterBarrierPreSyncEndDelegateData PreSyncEndCallbackData{ Name, ClientsRequestData, ClientsResponseData };
316 Вызывает BarrierPreSyncEndDelegate.ExecuteIfBound(PreSyncEndCallbackData)
319 Вызывает ClientsRequestData.Empty(CallersAllowed.Num())
```

<a id="sym-799331"></a>

## FDisplayClusterBarrier::HandleBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.cpp, строка 322 · function

```
void FDisplayClusterBarrier::HandleBarrierTimeout()
```

AST · строки 322–357

```
327 Объявляет — FScopeLock Lock(&DataCS);
329 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': Time out! %d callers missing", *Name, CallersAllowed.Num() - CallersAwaiting.Num())
332 Записывает в BarrierWaitTimeFinish значение FPlatformTime::Seconds()
333 Записывает в BarrierWaitTimeOverall значение BarrierWaitTimeFinish - BarrierWaitTimeStart
336 Объявляет — const TSet<FString> CallersTimedOutOnLastSync = CallersAllowed.Difference(CallersAwaiting);
337 Перебор — for (const FString& CallerId : CallersTimedOutOnLastSync)
339   Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': caller '%ls' was moved to the 'TimedOut' list", *Name, *CallerId)
343 Вызывает CallersTimedout.Append(CallersTimedOutOnLastSync)
344 Вызывает CallersDropped.Append(CallersTimedOutOnLastSync)
347 Записывает в CallersAllowed значение CallersAwaiting
349 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Barrier '%ls': new threads limit %d", *Name, CallersAllowed.Num())
352 Вызывает OnBarrierTimeout().Broadcast(Name, CallersTimedOutOnLastSync)
355 Вызывает EventInputGateOpen->Reset()
356 Вызывает EventOutputGateOpen->Trigger()
```

<a id="sym-799332"></a>

## FDisplayClusterBarrier::FDisplayClusterBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 18 · prototype

```
FDisplayClusterBarrier::FDisplayClusterBarrier(const FString & Name,const TSet<FString> & CallersAllowed,const uint32 Timeout)
```

[Разбор связанной реализации](symbols-0800.md#sym-799321)

<a id="sym-799333"></a>

## FDisplayClusterBarrier::~FDisplayClusterBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 19 · prototype

```
FDisplayClusterBarrier::~FDisplayClusterBarrier()
```

[Разбор связанной реализации](symbols-0800.md#sym-799322)

<a id="sym-799334"></a>

## FDisplayClusterBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 23 · function

```
const FString & FDisplayClusterBarrier::GetName() const
```

Границы Ctags · строки 23–26

```
25 Возвращает Name
```

<a id="sym-799335"></a>

## FDisplayClusterBarrier::Activate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 29 · prototype

```
bool FDisplayClusterBarrier::Activate()
```

[Разбор связанной реализации](symbols-0800.md#sym-799323)

Комментарий исходника

```
Activate barrier
```

<a id="sym-799336"></a>

## FDisplayClusterBarrier::Deactivate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 31 · prototype

```
void FDisplayClusterBarrier::Deactivate()
```

[Разбор связанной реализации](symbols-0800.md#sym-799324)

Комментарий исходника

```
Deactivate barrier, no threads will be blocked
```

<a id="sym-799337"></a>

## FDisplayClusterBarrier::IsActivated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 33 · prototype

```
bool FDisplayClusterBarrier::IsActivated() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799325)

Комментарий исходника

```
Returns true if the barrier has been activated
```

<a id="sym-799338"></a>

## FDisplayClusterBarrier::Wait

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 36 · prototype

```
EDisplayClusterBarrierWaitResult FDisplayClusterBarrier::Wait(const FString & CallerId,double * OutThreadWaitTime=nullptr,double * OutBarrierWaitTime=nullptr)
```

[Разбор связанной реализации](symbols-0800.md#sym-799326)

Комментарий исходника

```
Wait until all caller threads arrived
```

<a id="sym-799339"></a>

## FDisplayClusterBarrier::WaitWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 39 · prototype

```
EDisplayClusterBarrierWaitResult FDisplayClusterBarrier::WaitWithData(const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,double * OutThreadWaitTime=nullptr,double * OutBarrierWaitTime=nullptr)
```

[Разбор связанной реализации](symbols-0800.md#sym-799327)

Комментарий исходника

```
Wait until all threads arrive (with data)
```

<a id="sym-799340"></a>

## FDisplayClusterBarrier::UnregisterSyncCaller

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 42 · prototype

```
void FDisplayClusterBarrier::UnregisterSyncCaller(const FString & CallerId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799328)

Комментарий исходника

```
Remove specified caller from the sync pipeline
```

<a id="sym-799341"></a>

## FDisplayClusterBarrier::GetPreSyncEndDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 45 · function

```
FDisplayClusterBarrierPreSyncEndDelegate & FDisplayClusterBarrier::GetPreSyncEndDelegate()
```

Границы Ctags · строки 45–48

```
47 Возвращает BarrierPreSyncEndDelegate
```

<a id="sym-799342"></a>

## FDisplayClusterBarrier::OnBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 51 · function

```
FDisplayClusterBarrierTimeoutEvent & FDisplayClusterBarrier::OnBarrierTimeout()
```

Границы Ctags · строки 51–54

```
53 Возвращает BarrierTimeoutEvent
```

<a id="sym-799343"></a>

## FDisplayClusterBarrier::HandleBarrierPreSyncStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 58 · prototype

```
void FDisplayClusterBarrier::HandleBarrierPreSyncStart()
```

[Разбор связанной реализации](symbols-0800.md#sym-799329)

Комментарий исходника

```
Do some job before starting new sync iteration (opening the entrance gate)
```

<a id="sym-799344"></a>

## FDisplayClusterBarrier::HandleBarrierPreSyncEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 61 · prototype

```
void FDisplayClusterBarrier::HandleBarrierPreSyncEnd()
```

[Разбор связанной реализации](symbols-0800.md#sym-799330)

Комментарий исходника

```
Do some job before opening the exit gate
```

<a id="sym-799345"></a>

## FDisplayClusterBarrier::HandleBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrier.h, строка 64 · prototype

```
void FDisplayClusterBarrier::HandleBarrierTimeout()
```

[Разбор связанной реализации](symbols-0800.md#sym-799331)

Комментарий исходника

```
Handler for barrier timouts
```

<a id="sym-799346"></a>

## FDisplayClusterBarrierFactory::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrierFactory.cpp, строка 9 · function

```
IDisplayClusterBarrier * FDisplayClusterBarrierFactory::CreateBarrier(const FString & BarrierId,const TSet<FString> & CallerIds,const uint32 Timeout)
```

AST · строки 9–13

```
11 Вызывает UE_LOGF(LogDisplayClusterBarrier, Log, "Instantiating unique barrier '%ls': Threads=%d, Timeout=%u ms", *BarrierId, CallerIds.Num(), Timeout)
12 Возвращает new FDisplayClusterBarrier(BarrierId, CallerIds, Timeout)
```

<a id="sym-799347"></a>

## FDisplayClusterBarrierFactory::FDisplayClusterBarrierFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrierFactory.h, строка 17 · prototype

```
FDisplayClusterBarrierFactory::FDisplayClusterBarrierFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-799348"></a>

## FDisplayClusterBarrierFactory::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/DisplayClusterBarrierFactory.h, строка 22 · prototype

```
IDisplayClusterBarrier * FDisplayClusterBarrierFactory::CreateBarrier(const FString & BarrierId,const TSet<FString> & CallerIds,const uint32 Timeout)
```

[Разбор связанной реализации](symbols-0800.md#sym-799346)

Комментарий исходника

```
Factory method to instantiate a barrier based on the user settings
```

<a id="sym-799349"></a>

## IDisplayClusterBarrier::~IDisplayClusterBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 45 · prototype

```
IDisplayClusterBarrier::~IDisplayClusterBarrier()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799350"></a>

## IDisplayClusterBarrier::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 50 · prototype

```
const FString & IDisplayClusterBarrier::GetName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799351"></a>

## IDisplayClusterBarrier::Activate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 53 · prototype

```
bool IDisplayClusterBarrier::Activate()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799352"></a>

## IDisplayClusterBarrier::Deactivate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 56 · prototype

```
void IDisplayClusterBarrier::Deactivate()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799353"></a>

## IDisplayClusterBarrier::IsActivated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 59 · prototype

```
bool IDisplayClusterBarrier::IsActivated() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799354"></a>

## IDisplayClusterBarrier::Wait

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 62 · prototype

```
EDisplayClusterBarrierWaitResult IDisplayClusterBarrier::Wait(const FString & CallerId,double * OutThreadWaitTime=nullptr,double * OutBarrierWaitTime=nullptr)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799355"></a>

## IDisplayClusterBarrier::WaitWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 65 · prototype

```
EDisplayClusterBarrierWaitResult IDisplayClusterBarrier::WaitWithData(const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,double * OutThreadWaitTime=nullptr,double * OutBarrierWaitTime=nullptr)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799356"></a>

## IDisplayClusterBarrier::UnregisterSyncCaller

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 68 · prototype

```
void IDisplayClusterBarrier::UnregisterSyncCaller(const FString & CallerId)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799357"></a>

## IDisplayClusterBarrier::DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 71 · prototype

```
IDisplayClusterBarrier::DECLARE_DELEGATE_OneParam(FDisplayClusterBarrierPreSyncEndDelegate,FDisplayClusterBarrierPreSyncEndDelegateData &)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FDisplayClusterBarrierPreSyncEndDelegate,FDisplayClusterBarrierPreSyncEndDelegateData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-799358"></a>

## IDisplayClusterBarrier::GetPreSyncEndDelegate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 72 · prototype

```
FDisplayClusterBarrierPreSyncEndDelegate & IDisplayClusterBarrier::GetPreSyncEndDelegate()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799359"></a>

## IDisplayClusterBarrier::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 75 · prototype

```
IDisplayClusterBarrier::DECLARE_EVENT_TwoParams(IDisplayClusterBarrier,FDisplayClusterBarrierTimeoutEvent,const FString &,const TSet<FString> &)
```

Явное объявление · строки 75–75

```
Объявляет событие. Аргументы объявления — (IDisplayClusterBarrier,FDisplayClusterBarrierTimeoutEvent,const FString &,const TSet<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-799360"></a>

## IDisplayClusterBarrier::OnBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Barrier/IDisplayClusterBarrier.h, строка 76 · prototype

```
FDisplayClusterBarrierTimeoutEvent & IDisplayClusterBarrier::OnBarrierTimeout()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799361"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsFromInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 21 · function

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsFromInternalPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Packet,TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & JsonEvents)
```

AST · строки 21–35

```
23 Объявляет — TArray<TArray<uint8>> BinaryObjects;
24 Вызывает Packet->GetBinObjects(DisplayClusterClusterSyncStrings::ArgumentsJsonEvents, BinaryObjects, false)
26 Перебор — for (const TArray<uint8>& BinaryObject : BinaryObjects)
28   Объявляет — TSharedPtr<FDisplayClusterClusterEventJson, ESPMode::ThreadSafe> JsonEvent = MakeShared<FDisplayClusterClusterEventJson, ESPMode::ThreadSafe>();
30   Объявляет — FMemoryReader MemoryReader(BinaryObject);
31   Вызывает JsonEvent->Serialize(MemoryReader)
33   Вызывает JsonEvents.Add(JsonEvent)
```

<a id="sym-799362"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsToInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 37 · function

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsToInternalPacket(const TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & JsonEvents,TSharedPtr<FDisplayClusterPacketInternal> & Packet)
```

AST · строки 37–47

```
39 Перебор — for (const TSharedPtr<FDisplayClusterClusterEventJson, ESPMode::ThreadSafe>& JsonEvent : JsonEvents)
41   Объявляет — TArray<uint8> BinaryObject;
42   Объявляет — FMemoryWriter MemoryWriter(BinaryObject);
43   Вызывает JsonEvent->Serialize(MemoryWriter)
45   Вызывает Packet->AddBinObject(DisplayClusterClusterSyncStrings::ArgumentsJsonEvents, BinaryObject)
```

<a id="sym-799363"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsFromInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 49 · function

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsFromInternalPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Packet,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & BinaryEvents)
```

AST · строки 49–63

```
51 Объявляет — TArray<TArray<uint8>> BinaryObjects;
52 Вызывает Packet->GetBinObjects(DisplayClusterClusterSyncStrings::ArgumentsBinaryEvents, BinaryObjects, false)
54 Перебор — for (const TArray<uint8>& BinaryObject : BinaryObjects)
56   Объявляет — TSharedPtr<FDisplayClusterClusterEventBinary, ESPMode::ThreadSafe> BinaryEvent = MakeShared<FDisplayClusterClusterEventBinary, ESPMode::ThreadSafe>();
58   Объявляет — FMemoryReader MemoryReader(BinaryObject);
59   Вызывает BinaryEvent->Serialize(MemoryReader)
61   Вызывает BinaryEvents.Add(BinaryEvent)
```

<a id="sym-799364"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsToInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 65 · function

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsToInternalPacket(const TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & BinaryEvents,TSharedPtr<FDisplayClusterPacketInternal> & Packet)
```

AST · строки 65–75

```
67 Перебор — for (const TSharedPtr<FDisplayClusterClusterEventBinary, ESPMode::ThreadSafe>& BinaryEvent : BinaryEvents)
69   Объявляет — TArray<uint8> BinaryObject;
70   Объявляет — FMemoryWriter MemoryWriter(BinaryObject);
71   Вызывает BinaryEvent->Serialize(MemoryWriter)
73   Вызывает Packet->AddBinObject(DisplayClusterClusterSyncStrings::ArgumentsBinaryEvents, BinaryObject)
```

<a id="sym-799365"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonPacketToJsonEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 77 · function

```
bool UE::nDisplay::DisplayClusterNetworkDataConversion::JsonPacketToJsonEvent(const TSharedPtr<FDisplayClusterPacketJson> & Packet,FDisplayClusterClusterEventJson & OutBinaryEvent)
```

AST · строки 77–80

```
79 Возвращает FJsonObjectConverter::JsonObjectToUStruct(Packet->GetJsonData().ToSharedRef(), &OutBinaryEvent)
```

<a id="sym-799366"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventToJsonPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 82 · function

```
TSharedPtr<FDisplayClusterPacketJson> UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventToJsonPacket(const FDisplayClusterClusterEventJson & JsonEvent)
```

AST · строки 82–94

```
84 Объявляет — TSharedPtr<FDisplayClusterPacketJson> Packet;
86 Объявляет — TSharedPtr<FJsonObject> JsonObject = FJsonObjectConverter::UStructToJsonObject(JsonEvent);
87 Если (JsonObject)
89   Записывает в Packet значение MakeShared<FDisplayClusterPacketJson>()
90   Вызывает Packet->SetJsonData(JsonObject)
93 Возвращает Packet
```

<a id="sym-799367"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryPacketToBinaryEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 96 · function

```
bool UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryPacketToBinaryEvent(const TSharedPtr<FDisplayClusterPacketBinary> & Packet,FDisplayClusterClusterEventBinary & OutBinaryEvent)
```

AST · строки 96–100

```
98 Объявляет — const TArray<uint8>& Buffer = Packet->GetPacketData();
99 Возвращает OutBinaryEvent.DeserializeFromByteArray(Buffer)
```

<a id="sym-799368"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventToBinaryPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.cpp, строка 102 · function

```
TSharedPtr<FDisplayClusterPacketBinary> UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventToBinaryPacket(FDisplayClusterClusterEventBinary & BinaryEvent)
```

AST · строки 102–108

```
104 Объявляет — TSharedPtr<FDisplayClusterPacketBinary> Packet = MakeShared<FDisplayClusterPacketBinary>();
105 Объявляет — TArray<uint8>& Buffer = Packet->GetPacketData();
106 Вызывает BinaryEvent.SerializeToByteArray(Buffer)
107 Возвращает Packet
```

<a id="sym-799369"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsFromInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 20 · prototype

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsFromInternalPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Packet,TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & JsonEvents)
```

[Разбор связанной реализации](symbols-0800.md#sym-799361)

Комментарий исходника

```
[Internal] Extracts JSON events from binary objects (internal in-cluster replication only)
```

<a id="sym-799370"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsToInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 23 · prototype

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsToInternalPacket(const TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & JsonEvents,TSharedPtr<FDisplayClusterPacketInternal> & Packet)
```

[Разбор связанной реализации](symbols-0800.md#sym-799362)

Комментарий исходника

```
[Internal] Converts JSON events into binary objects (internal in-cluster replication only)
```

<a id="sym-799371"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsFromInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 26 · prototype

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsFromInternalPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Packet,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & BinaryEvents)
```

[Разбор связанной реализации](symbols-0800.md#sym-799363)

Комментарий исходника

```
[Internal] Extracts Binary events from binary objects (internal in-cluster replication only)
```

<a id="sym-799372"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsToInternalPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 29 · prototype

```
void UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsToInternalPacket(const TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & BinaryEvents,TSharedPtr<FDisplayClusterPacketInternal> & Packet)
```

[Разбор связанной реализации](symbols-0800.md#sym-799364)

Комментарий исходника

```
[Internal] Converts Binary events into binary objects (internal in-cluster replication only)
```

<a id="sym-799373"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonPacketToJsonEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 33 · prototype

```
bool UE::nDisplay::DisplayClusterNetworkDataConversion::JsonPacketToJsonEvent(const TSharedPtr<FDisplayClusterPacketJson> & Packet,FDisplayClusterClusterEventJson & OutBinaryEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799365)

Комментарий исходника

```
[External] Extracts JSON event data from an external JSON packet
```

<a id="sym-799374"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventToJsonPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 36 · prototype

```
TSharedPtr<FDisplayClusterPacketJson> UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventToJsonPacket(const FDisplayClusterClusterEventJson & BinaryEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799366)

Комментарий исходника

```
[External] Creates an external JSON packet with a specific JSON event set
```

<a id="sym-799375"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryPacketToBinaryEvent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 39 · prototype

```
bool UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryPacketToBinaryEvent(const TSharedPtr<FDisplayClusterPacketBinary> & Packet,FDisplayClusterClusterEventBinary & OutBinaryEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799367)

Комментарий исходника

```
[External] Extracts Binary event data from an external Binary packet
```

<a id="sym-799376"></a>

## UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventToBinaryPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Conversion/DisplayClusterNetworkDataConversion.h, строка 42 · prototype

```
TSharedPtr<FDisplayClusterPacketBinary> UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventToBinaryPacket(FDisplayClusterClusterEventBinary & BinaryEvent)
```

[Разбор связанной реализации](symbols-0800.md#sym-799368)

Комментарий исходника

```
[External] Creates an external Binary packet with a specific Binary event set
```

<a id="sym-799377"></a>

## FDisplayClusterClientBase::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.cpp, строка 11 · function

```
bool FDisplayClusterClientBase::Connect(const FString & InAddr,const uint16 InPort,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 11–44

```
13 Объявляет — FScopeLock Lock(&GetSyncObj());
16 Объявляет — FIPv4Address IPAddr;
17 Если (!FIPv4Address::Parse(InAddr, IPAddr))
19   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls couldn't parse the address: %ls", *GetName(), *InAddr)
20   Возвращает false
24 Объявляет — TSharedRef<FInternetAddr> InternetAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
25 Вызывает InternetAddr->SetIp(IPAddr.Value)
26 Вызывает InternetAddr->SetPort(InPort)
29 Объявляет — uint32 TryIdx = 0;
30 Цикл с условием — while(ConnectSocket(*InternetAddr) == false)
32   Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls couldn't connect to the server %ls [%d]", *GetName(), *(InternetAddr->ToString(true)), TryIdx)
33   Если (ConnectRetriesAmount > 0 && ++TryIdx >= ConnectRetriesAmount)
35     Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls connection attempts limit reached", *GetName())
36     Возвращает false
40   Вызывает FPlatformProcess::Sleep(ConnectRetryDelay / 1000.f)
43 Возвращает IsOpen()
```

<a id="sym-799378"></a>

## FDisplayClusterClientBase::Disconnect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.cpp, строка 46 · function

```
void FDisplayClusterClientBase::Disconnect()
```

AST · строки 46–51

```
48 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls disconnecting...", *GetName())
50 Вызывает CloseSocket()
```

<a id="sym-799379"></a>

## FDisplayClusterClientBase::CreateSocket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.cpp, строка 53 · function

```
FSocket * FDisplayClusterClientBase::CreateSocket(const FString & InName,int32 LingerTime)
```

AST · строки 53–62

```
55 Объявляет — FSocket* NewSocket = FTcpSocketBuilder(*InName).AsBlocking().Lingering(LingerTime);
56 Вызывает check(NewSocket)
59 Вызывает NewSocket->SetNoDelay(true)
61 Возвращает NewSocket
```

<a id="sym-799380"></a>

## FDisplayClusterClientBase::FDisplayClusterClientBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 20 · function

```
FDisplayClusterClientBase::FDisplayClusterClientBase(const FString & InName,int32 InLingerTime=0)
```

AST · строки 20–22

```
21 Инициализирует — : FDisplayClusterSocketOperations(CreateSocket(InName, InLingerTime), UE::nDisplay::Network::Configuration::PacketBufferSize, InName)
22 Пустое тело функции.
```

<a id="sym-799381"></a>

## FDisplayClusterClientBase::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 27 · prototype

```
bool FDisplayClusterClientBase::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799377)

Комментарий исходника

```
Connects to a server
```

<a id="sym-799382"></a>

## FDisplayClusterClientBase::Disconnect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 30 · prototype

```
void FDisplayClusterClientBase::Disconnect()
```

[Разбор связанной реализации](symbols-0800.md#sym-799378)

Комментарий исходника

```
Terminates current connection
```

<a id="sym-799383"></a>

## FDisplayClusterClientBase::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 33 · function

```
FString FDisplayClusterClientBase::GetName() const
```

Возвращает результат GetConnectionName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetConnectionName()
```

<a id="sym-799384"></a>

## FDisplayClusterClientBase::IsConnected

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 39 · function

```
bool FDisplayClusterClientBase::IsConnected() const
```

Возвращает результат IsOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает IsOpen()
```

<a id="sym-799385"></a>

## FDisplayClusterClientBase::CreateSocket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 47 · prototype

```
FSocket * FDisplayClusterClientBase::CreateSocket(const FString & InName,int32 LingerTime)
```

[Разбор связанной реализации](symbols-0800.md#sym-799379)

Комментарий исходника

```
Creates client socket
```

<a id="sym-799386"></a>

## FDisplayClusterClient::FDisplayClusterClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterClient.h, строка 57 · function

```
FDisplayClusterClient::FDisplayClusterClient(const FString & InName,int32 InLingerTime=0)
```

AST · строки 57–60

```
58 Инициализирует — : FDisplayClusterClientBase(InName, InLingerTime) , FDisplayClusterSocketOperationsHelper<TPacketType>(*this, InName)
60 Пустое тело функции.
```

<a id="sym-799387"></a>

## FDisplayClusterSessionInfo::IsTerminatedByServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterNetworkTypes.h, строка 48 · function

```
bool FDisplayClusterSessionInfo::IsTerminatedByServer() const
```

AST · строки 48–51

```
50 Возвращает bTerminatedByServer
```

<a id="sym-799388"></a>

## FDisplayClusterSessionInfo::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterNetworkTypes.h, строка 58 · function

```
FString FDisplayClusterSessionInfo::ToString() const
```

AST · строки 58–61

```
60 Возвращает FString::Printf(TEXT("%llu:%s:%s:%s:%s"), SessionId, *Protocol, *Endpoint.ToString(), *SessionName, *NodeId.Get(FString()))
```

<a id="sym-799389"></a>

## FDisplayClusterServer::FDisplayClusterServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 23 · function

```
FDisplayClusterServer::FDisplayClusterServer(const FString & InInstanceName)
```

AST · строки 23–29

```
24 Инициализирует — : InstanceName(InInstanceName)
27 Вызывает OnSessionOpened().AddRaw(this, &FDisplayClusterServer::ProcessSessionOpened)
28 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterServer::ProcessSessionClosed)
```

<a id="sym-799390"></a>

## FDisplayClusterServer::~FDisplayClusterServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 31 · function

```
FDisplayClusterServer::~FDisplayClusterServer()
```

AST · строки 31–38

```
34 Вызывает OnSessionOpened().RemoveAll(this)
35 Вызывает OnSessionClosed().RemoveAll(this)
37 Вызывает ShutdownImpl()
```

<a id="sym-799391"></a>

## FDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 41 · function

```
bool FDisplayClusterServer::Start(const FString & Address,const uint16 Port)
```

AST · строки 41–68

```
43 Объявляет — FScopeLock Lock(&ServerStateCritSec);
46 Если (bIsRunning)
48   Возвращает true
51 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls starting...", *InstanceName)
54 Записывает в Listener значение MakeShared<FDisplayClusterTcpListener>(false, InstanceName + FString(TEXT("_listener")))
56 Вызывает Listener->OnConnectionAccepted().BindRaw(this, &FDisplayClusterServer::ConnectionHandler)
58 Если (!Listener->StartListening(Address, Port))
60   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls couldn't start connection listener [%ls:%d]", *InstanceName, *Address, Port)
61   Возвращает false
65 Записывает в bIsRunning значение true
67 Возвращает bIsRunning
```

<a id="sym-799392"></a>

## FDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 70 · function

```
bool FDisplayClusterServer::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

AST · строки 70–91

```
72 Объявляет — FScopeLock Lock(&ServerStateCritSec);
75 Объявляет — const FString ProtocolName = GetProtocolName();
76 Вызывает ExternalListener->OnConnectionAccepted(ProtocolName).BindRaw(this, &FDisplayClusterServer::ConnectionHandler)
79 Если (bIsRunning)
81   Возвращает true
85 Записывает в Listener значение ExternalListener
88 Записывает в bIsRunning значение true
90 Возвращает bIsRunning
```

<a id="sym-799393"></a>

## FDisplayClusterServer::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 93 · function

```
void FDisplayClusterServer::Shutdown()
```

Передаёт управление ShutdownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает ShutdownImpl()
```

<a id="sym-799394"></a>

## FDisplayClusterServer::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 98 · function

```
bool FDisplayClusterServer::IsRunning() const
```

AST · строки 98–102

```
100 Объявляет — FScopeLock Lock(&ServerStateCritSec);
101 Возвращает bIsRunning
```

<a id="sym-799395"></a>

## FDisplayClusterServer::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 104 · function

```
FString FDisplayClusterServer::GetAddress() const
```

AST · строки 104–108

```
106 Объявляет — FScopeLock Lock(&SessionsCritSec);
107 Возвращает IsRunning() ? Listener->GetListeningHost() : FString()
```

<a id="sym-799396"></a>

## FDisplayClusterServer::GetPort

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 111 · function

```
uint16 FDisplayClusterServer::GetPort() const
```

AST · строки 111–115

```
113 Объявляет — FScopeLock Lock(&SessionsCritSec);
114 Возвращает IsRunning() ? Listener->GetListeningPort() : 0
```

<a id="sym-799397"></a>

## FDisplayClusterServer::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 117 · function

```
void FDisplayClusterServer::KillSession(const FString & NodeId)
```

AST · строки 117–140

```
119 Объявляет — FScopeLock Lock(&SessionsCritSec);
121 Если (IsRunning())
124   Перебор — for (TPair<uint64, TSharedPtr<IDisplayClusterSession>>& SessionIt : ActiveSessions)
127     Объявляет — const FString SessionNodeId = SessionIt.Value->GetSessionInfo().NodeId.Get(FString());
128     Если (!SessionNodeId.IsEmpty())
131       Если (SessionNodeId.Equals(NodeId, ESearchCase::IgnoreCase))
135         Вызывает SessionIt.Value->StopSession(false)
```

<a id="sym-799398"></a>

## FDisplayClusterServer::ConnectionHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 142 · function

```
bool FDisplayClusterServer::ConnectionHandler(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 142–180

```
144 Вызывает check(SessionInfo.Socket)
146 Объявляет — FScopeLock Lock(&SessionsCritSec);
148 Если (IsRunning() && (IsConnectionAllowedDelegate.IsBound() ? IsConnectionAllowedDelegate.Execute(SessionInfo) : true))
150   Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Connection %ls is allowed %ls", *SessionInfo.ToString(), IsConnectionAllowedDelegate.IsBound() ? TEXT("by a validator") : TEXT("(no validation)"))
155   Вызывает SessionInfo.Socket->SetNoDelay(true)
156   Вызывает SessionInfo.Socket->SetLinger(true, 0)
157   Вызывает SessionInfo.Socket->SetNonBlocking(false)
158   Вызывает SessionInfo.Socket->SetReuseAddr(false)
160   Записывает в SessionInfo.Protocol значение GetProtocolName()
161   Записывает в SessionInfo.SessionId значение IncrementalSessionId++
164   Объявляет — TSharedPtr<IDisplayClusterSession> Session = CreateSession(SessionInfo);
165   Вызывает check(Session.IsValid())
166   Если (Session)
169     Вызывает PendingSessions.Emplace(SessionInfo.SessionId, Session)
171     Возвращает Session->StartSession()
174 Иначе
176   Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Connection request %ls has been rejected", *SessionInfo.ToString())
179 Возвращает false
```

<a id="sym-799399"></a>

## FDisplayClusterServer::ProcessSessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 182 · function

```
void FDisplayClusterServer::ProcessSessionOpened(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 182–197

```
184 Объявляет — FScopeLock Lock(&SessionsCritSec);
186 Если (IsRunning())
188   Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Session start: %ls", *SessionInfo.SessionName)
191   Объявляет — TSharedPtr<IDisplayClusterSession> Session;
192   Если (PendingSessions.RemoveAndCopyValue(SessionInfo.SessionId, Session))
194     Вызывает ActiveSessions.Emplace(SessionInfo.SessionId, Session)
```

<a id="sym-799400"></a>

## FDisplayClusterServer::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 199 · function

```
void FDisplayClusterServer::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 199–217

```
201 Объявляет — FScopeLock Lock(&SessionsCritSec);
203 Если (IsRunning())
205   Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Session end: %ls", *SessionInfo.SessionName)
208   Объявляет — TSharedPtr<IDisplayClusterSession> Session;
209   Если (ActiveSessions.RemoveAndCopyValue(SessionInfo.SessionId, Session))
211     Вызывает PendingKillSessions.Emplace(SessionInfo.SessionId, Session)
215   Вызывает CleanPendingKillSessions()
```

<a id="sym-799401"></a>

## FDisplayClusterServer::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 219 · function

```
void FDisplayClusterServer::ShutdownImpl()
```

AST · строки 219–265

```
222 Объявляет — TArray<TSharedPtr<IDisplayClusterSession>> ActiveSessionsToWait;
225 Объявляет — FScopeLock Lock(&ServerStateCritSec);
228 Если (!IsRunning())
230   Завершает вызов без значения
233 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls stopping...", *InstanceName)
236 Записывает в bIsRunning значение false
238 Вызывает Listener.Reset()
241 Вызывает ActiveSessions.GenerateValueArray(ActiveSessionsToWait)
244 Цикл — for (auto It = ActiveSessions.CreateIterator(); It; ++It)
246   Вызывает It->Value->StopSession(false)
252 Перебор — for (TSharedPtr<IDisplayClusterSession>& Session : ActiveSessionsToWait)
254   Вызывает Session->WaitForCompletion()
258 Объявляет — FScopeLock Lock(&ServerStateCritSec);
261 Вызывает ActiveSessions.Reset()
262 Вызывает PendingSessions.Reset()
263 Вызывает PendingKillSessions.Reset()
```

<a id="sym-799402"></a>

## FDisplayClusterServer::CleanPendingKillSessions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.cpp, строка 267 · function

```
void FDisplayClusterServer::CleanPendingKillSessions()
```

AST · строки 267–282

```
269 Объявляет — FScopeLock Lock(&SessionsCritSec);
271 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
274 Цикл — for (auto SessionIt = PendingKillSessions.CreateIterator(); SessionIt; ++SessionIt)
276   Если ((CurrentTime - SessionIt->Value->GetSessionInfo().TimeEnd) > FDisplayClusterServer::CleanSessionResourcesSafePeriod)
278     Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - cleaning session resources, SessionId=%llu...", *InstanceName, SessionIt->Key)
279     Вызывает SessionIt.RemoveCurrent()
```

<a id="sym-799403"></a>

## FDisplayClusterServer::FDisplayClusterServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 27 · prototype

```
FDisplayClusterServer::FDisplayClusterServer(const FString & InstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799389)

<a id="sym-799404"></a>

## FDisplayClusterServer::~FDisplayClusterServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 28 · prototype

```
FDisplayClusterServer::~FDisplayClusterServer()
```

[Разбор связанной реализации](symbols-0800.md#sym-799390)

<a id="sym-799405"></a>

## FDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 35 · prototype

```
bool FDisplayClusterServer::Start(const FString & Address,const uint16 Port)
```

[Разбор связанной реализации](symbols-0800.md#sym-799391)

Комментарий исходника

```
Start server on a specific socket
```

<a id="sym-799406"></a>

## FDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 38 · prototype

```
bool FDisplayClusterServer::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

[Разбор связанной реализации](symbols-0800.md#sym-799392)

Комментарий исходника

```
Start server with a specified listener
```

<a id="sym-799407"></a>

## FDisplayClusterServer::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 41 · prototype

```
void FDisplayClusterServer::Shutdown()
```

[Разбор связанной реализации](symbols-0800.md#sym-799393)

Комментарий исходника

```
Stop server
```

<a id="sym-799408"></a>

## FDisplayClusterServer::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 44 · prototype

```
bool FDisplayClusterServer::IsRunning() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799394)

Комментарий исходника

```
Returns current server state
```

<a id="sym-799409"></a>

## FDisplayClusterServer::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 47 · function

```
FString FDisplayClusterServer::GetName() const
```

AST · строки 47–50

```
49 Возвращает InstanceName
```

<a id="sym-799410"></a>

## FDisplayClusterServer::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 53 · prototype

```
FString FDisplayClusterServer::GetAddress() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799395)

Комментарий исходника

```
Server address
```

<a id="sym-799411"></a>

## FDisplayClusterServer::GetPort

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 56 · prototype

```
uint16 FDisplayClusterServer::GetPort() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799396)

Комментарий исходника

```
Server port
```

<a id="sym-799412"></a>

## FDisplayClusterServer::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 59 · prototype

```
void FDisplayClusterServer::KillSession(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799397)

Комментарий исходника

```
Kills all sessions of a specified cluster node
```

<a id="sym-799413"></a>

## FDisplayClusterServer::OnIsConnectionAllowed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 62 · function

```
FIsConnectionAllowedDelegate & FDisplayClusterServer::OnIsConnectionAllowed()
```

Границы Ctags · строки 62–65

```
64 Возвращает IsConnectionAllowedDelegate
```

<a id="sym-799414"></a>

## FDisplayClusterServer::OnSessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 68 · function

```
FSessionOpenedEvent & FDisplayClusterServer::OnSessionOpened()
```

Границы Ctags · строки 68–71

```
70 Возвращает SessionOpenedEvent
```

<a id="sym-799415"></a>

## FDisplayClusterServer::OnSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 74 · function

```
FSessionClosedEvent & FDisplayClusterServer::OnSessionClosed()
```

Границы Ctags · строки 74–77

```
76 Возвращает SessionClosedEvent
```

<a id="sym-799416"></a>

## FDisplayClusterServer::NotifySessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 80 · function

```
void FDisplayClusterServer::NotifySessionOpened(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 80–84

```
82 Объявляет — FScopeLock Lock(&SessionNotifyCritSec);
83 Вызывает OnSessionOpened().Broadcast(SessionInfo)
```

<a id="sym-799417"></a>

## FDisplayClusterServer::NotifySessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 87 · function

```
void FDisplayClusterServer::NotifySessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 87–91

```
89 Объявляет — FScopeLock Lock(&SessionNotifyCritSec);
90 Вызывает OnSessionClosed().Broadcast(SessionInfo)
```

<a id="sym-799418"></a>

## FDisplayClusterServer::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 98 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterServer::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799419"></a>

## FDisplayClusterServer::ConnectionHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 103 · prototype

```
bool FDisplayClusterServer::ConnectionHandler(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799398)

Комментарий исходника

```
Handle incoming connections
```

<a id="sym-799420"></a>

## FDisplayClusterServer::ProcessSessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 106 · prototype

```
void FDisplayClusterServer::ProcessSessionOpened(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799399)

Комментарий исходника

```
Callback on session opened
```

<a id="sym-799421"></a>

## FDisplayClusterServer::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 109 · prototype

```
void FDisplayClusterServer::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799400)

Комментарий исходника

```
Callback on session closed
```

<a id="sym-799422"></a>

## FDisplayClusterServer::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 112 · prototype

```
void FDisplayClusterServer::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0800.md#sym-799401)

Комментарий исходника

```
Non-virtual shutdown implementation
```

<a id="sym-799423"></a>

## FDisplayClusterServer::CleanPendingKillSessions

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/DisplayClusterServer.h, строка 115 · prototype

```
void FDisplayClusterServer::CleanPendingKillSessions()
```

[Разбор связанной реализации](symbols-0800.md#sym-799402)

Комментарий исходника

```
Free resources of the sessions that already finished their job
```

<a id="sym-799424"></a>

## IDisplayClusterClient::~IDisplayClusterClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterClient.h, строка 14 · prototype

```
IDisplayClusterClient::~IDisplayClusterClient()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799425"></a>

## IDisplayClusterClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterClient.h, строка 19 · prototype

```
bool IDisplayClusterClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799426"></a>

## IDisplayClusterClient::Disconnect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterClient.h, строка 22 · prototype

```
void IDisplayClusterClient::Disconnect()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799427"></a>

## IDisplayClusterClient::IsConnected

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterClient.h, строка 25 · prototype

```
bool IDisplayClusterClient::IsConnected() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799428"></a>

## IDisplayClusterClient::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterClient.h, строка 28 · prototype

```
FString IDisplayClusterClient::GetName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799429"></a>

## IDisplayClusterServer::~IDisplayClusterServer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 17 · prototype

```
IDisplayClusterServer::~IDisplayClusterServer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799430"></a>

## IDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 22 · prototype

```
bool IDisplayClusterServer::Start(const FString & Address,const uint16 Port)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799431"></a>

## IDisplayClusterServer::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 25 · prototype

```
bool IDisplayClusterServer::Start(TSharedRef<FDisplayClusterTcpListener> & Listener)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799432"></a>

## IDisplayClusterServer::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 28 · prototype

```
void IDisplayClusterServer::Shutdown()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799433"></a>

## IDisplayClusterServer::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 31 · prototype

```
bool IDisplayClusterServer::IsRunning() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799434"></a>

## IDisplayClusterServer::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 34 · prototype

```
FString IDisplayClusterServer::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799435"></a>

## IDisplayClusterServer::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 37 · prototype

```
FString IDisplayClusterServer::GetAddress() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799436"></a>

## IDisplayClusterServer::GetPort

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 40 · prototype

```
uint16 IDisplayClusterServer::GetPort() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799437"></a>

## IDisplayClusterServer::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 43 · prototype

```
FString IDisplayClusterServer::GetProtocolName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799438"></a>

## IDisplayClusterServer::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 46 · prototype

```
void IDisplayClusterServer::KillSession(const FString & NodeId)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799439"></a>

## IDisplayClusterServer::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 51 · prototype

```
IDisplayClusterServer::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsConnectionAllowedDelegate,const FDisplayClusterSessionInfo &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsConnectionAllowedDelegate,const FDisplayClusterSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-799440"></a>

## IDisplayClusterServer::OnIsConnectionAllowed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 52 · prototype

```
FIsConnectionAllowedDelegate & IDisplayClusterServer::OnIsConnectionAllowed()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799441"></a>

## IDisplayClusterServer::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 55 · prototype

```
IDisplayClusterServer::DECLARE_EVENT_OneParam(IDisplayClusterServer,FSessionOpenedEvent,const FDisplayClusterSessionInfo &)
```

Явное объявление · строки 55–55

```
Объявляет событие. Аргументы объявления — (IDisplayClusterServer,FSessionOpenedEvent,const FDisplayClusterSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-799442"></a>

## IDisplayClusterServer::OnSessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 56 · prototype

```
FSessionOpenedEvent & IDisplayClusterServer::OnSessionOpened()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799443"></a>

## IDisplayClusterServer::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 59 · prototype

```
IDisplayClusterServer::DECLARE_EVENT_OneParam(IDisplayClusterServer,FSessionClosedEvent,const FDisplayClusterSessionInfo &)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IDisplayClusterServer,FSessionClosedEvent,const FDisplayClusterSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-799444"></a>

## IDisplayClusterServer::OnSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 60 · prototype

```
FSessionClosedEvent & IDisplayClusterServer::OnSessionClosed()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799445"></a>

## IDisplayClusterServer::NotifySessionOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 63 · prototype

```
void IDisplayClusterServer::NotifySessionOpened(const FDisplayClusterSessionInfo & SessionInfo)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799446"></a>

## IDisplayClusterServer::NotifySessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/IDisplayClusterServer.h, строка 66 · prototype

```
void IDisplayClusterServer::NotifySessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799447"></a>

## FDisplayClusterTcpListener::FDisplayClusterTcpListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 17 · function

```
FDisplayClusterTcpListener::FDisplayClusterTcpListener(bool bIsShared,const FString & InName)
```

AST · строки 17–28

```
18 Инициализирует — : Name(InName)
22 Если (bIsShared)
26   Вызывает OnConnectionAccepted().BindRaw(this, &FDisplayClusterTcpListener::ProcessIncomingConnection)
```

<a id="sym-799448"></a>

## FDisplayClusterTcpListener::~FDisplayClusterTcpListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 30 · function

```
FDisplayClusterTcpListener::~FDisplayClusterTcpListener()
```

Передаёт управление StopListening с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает StopListening(true)
```

<a id="sym-799449"></a>

## FDisplayClusterTcpListener::StartListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 36 · function

```
bool FDisplayClusterTcpListener::StartListening(const FString & InAddr,const uint16 InPort)
```

AST · строки 36–52

```
38 Объявляет — FScopeLock Lock(&InternalsCS);
40 Если (IsListening())
42   Возвращает true
45 Объявляет — FIPv4Endpoint EP;
46 Если (!GenIPv4Endpoint(InAddr, InPort, EP))
48   Возвращает false
51 Возвращает StartListening(EP)
```

<a id="sym-799450"></a>

## FDisplayClusterTcpListener::StartListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 54 · function

```
bool FDisplayClusterTcpListener::StartListening(const FIPv4Endpoint & InEndpoint)
```

AST · строки 54–74

```
56 Объявляет — FScopeLock Lock(&InternalsCS);
58 Если (IsListening())
60   Возвращает true
64 Записывает в Endpoint значение InEndpoint
67 Вызывает ThreadObj.Reset(FRunnableThread::Create(this, *(Name + FString("_thread")), 128 * 1024, TPri_Normal))
68 Вызывает ensure(ThreadObj)
73 Возвращает bIsListening
```

<a id="sym-799451"></a>

## FDisplayClusterTcpListener::StopListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 76 · function

```
void FDisplayClusterTcpListener::StopListening(bool bWaitForCompletion)
```

AST · строки 76–99

```
78 Объявляет — FScopeLock Lock(&InternalsCS);
80 Если (!IsListening())
82   Завершает вызов без значения
85 Объявляет — FString ListeningAddr;
86 Объявляет — uint16 ListeningPort = 0;
87 Вызывает GetListeningParams(ListeningAddr, ListeningPort)
90 Вызывает Stop()
93 Если (bWaitForCompletion)
95   Вызывает WaitForCompletion()
98 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "TCP listener %ls: stopped listening to %ls:%d...", *Name, *ListeningAddr, ListeningPort)
```

<a id="sym-799452"></a>

## FDisplayClusterTcpListener::WaitForCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 101 · function

```
void FDisplayClusterTcpListener::WaitForCompletion()
```

AST · строки 101–110

```
103 Объявляет — FScopeLock Lock(&InternalsCS);
106 Если (ThreadObj)
108   Вызывает ThreadObj->WaitForCompletion()
```

<a id="sym-799453"></a>

## FDisplayClusterTcpListener::GetListeningParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 112 · function

```
bool FDisplayClusterTcpListener::GetListeningParams(FString & OutAddr,uint16 & OutPort)
```

AST · строки 112–123

```
114 Если (!IsListening())
116   Возвращает false
119 Записывает в OutAddr значение GetListeningHost()
120 Записывает в OutPort значение GetListeningPort()
122 Возвращает true
```

<a id="sym-799454"></a>

## FDisplayClusterTcpListener::GetListeningHost

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 125 · function

```
FString FDisplayClusterTcpListener::GetListeningHost() const
```

AST · строки 125–142

```
127 Если (IsListening() && SocketObj)
129   Объявляет — TSharedRef<FInternetAddr> ListeningAddress = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
130   Вызывает SocketObj->GetAddress(*ListeningAddress)
132   Объявляет — uint32 IpAddrAsNum = 0;
133   Вызывает ListeningAddress->GetIp(IpAddrAsNum)
135   Объявляет — FIPv4Address IpAddress(IpAddrAsNum);
136   Объявляет — const FString IpAddrAsString = IpAddress.ToString();
138   Возвращает IpAddrAsString
141 Возвращает FString()
```

<a id="sym-799455"></a>

## FDisplayClusterTcpListener::GetListeningPort

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 144 · function

```
uint16 FDisplayClusterTcpListener::GetListeningPort() const
```

AST · строки 144–155

```
146 Если (IsListening() && SocketObj)
148   Объявляет — const int32 PortNum32 = SocketObj->GetPortNo();
149   Вызывает check(PortNum32 > 0 && PortNum32 <= TNumericLimits<uint16>::Max())
150   Объявляет — const uint16 PortNum16 = static_cast<uint16>(PortNum32 & TNumericLimits<uint16>::Max());
151   Возвращает PortNum16
154 Возвращает 0
```

<a id="sym-799456"></a>

## FDisplayClusterTcpListener::OnConnectionAccepted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 157 · function

```
FDisplayClusterTcpListener::FConnectionAcceptedDelegate & FDisplayClusterTcpListener::OnConnectionAccepted(const FString & ProtocolName)
```

Границы Ctags · строки 157–169

```
159 Объявляет — FScopeLock Lock(&InternalsCS);
162 Объявляет — FConnectionAcceptedDelegate* Delegate = ProtocolDispatchingMap.Find(ProtocolName);
163 Если (!Delegate)
165   Записывает в Delegate значение &ProtocolDispatchingMap.Emplace(ProtocolName)
168 Возвращает *Delegate
```

<a id="sym-799457"></a>

## FDisplayClusterTcpListener::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 171 · function

```
bool FDisplayClusterTcpListener::Init()
```

AST · строки 171–194

```
174 Записывает в SocketObj значение FTcpSocketBuilder(*Name) .AsBlocking() .Lingering(0) .AsReusable(false) .Listening(128) .BoundToEndpoint(Endpoint)
181 Если (SocketObj)
184   Вызывает SocketObj->SetNoDelay(true)
185   Вызывает SocketObj->SetNonBlocking(false)
186   Вызывает SocketObj->SetLinger(true, 0)
187   Вызывает SocketObj->SetReuseAddr(false)
190   Записывает в bIsListening значение true
193 Возвращает SocketObj != nullptr
```

<a id="sym-799458"></a>

## FDisplayClusterTcpListener::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 196 · function

```
uint32 FDisplayClusterTcpListener::Run()
```

AST · строки 196–242

```
198 Объявляет — TSharedRef<FInternetAddr> RemoteAddress = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
201 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
203 Если (SocketObj)
205   Объявляет — FString ListeningAddr;
206   Объявляет — uint16 ListeningPort = 0;
207   Вызывает GetListeningParams(ListeningAddr, ListeningPort)
209   Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "TCP listener %ls: started listening to %ls:%d...", *Name, *ListeningAddr, ListeningPort)
211   Цикл с условием — while (FSocket* NewSock = SocketObj->Accept(*RemoteAddress, TEXT("DisplayCluster session")))
213     Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "TCP listener %ls: New incoming connection: %ls", *Name, *RemoteAddress->ToString(true))
215     Если (NewSock)
218       Объявляет — FDisplayClusterSessionInfo SessionInfo;
219       Записывает в SessionInfo.Socket значение NewSock
220       Записывает в SessionInfo.Endpoint значение FIPv4Endpoint(RemoteAddress)
223       Если (ConnectionAcceptedDelegate.IsBound() && ConnectionAcceptedDelegate.Execute(SessionInfo))
225         Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "TCP listener %ls: New incoming connection accepted: %ls", *Name, *RemoteAddress->ToString(true))
227       Иначе
229         Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "TCP listener %ls: New incoming connection declined or handler is not bound: %ls", *Name, *RemoteAddress->ToString(true))
230         Вызывает NewSock->Close()
231         Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(NewSock)
236 Иначе
238   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Socket %ls is not initialized", *Name)
241 Возвращает 0
```

<a id="sym-799459"></a>

## FDisplayClusterTcpListener::Stop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 244 · function

```
void FDisplayClusterTcpListener::Stop()
```

AST · строки 244–251

```
247 Если (SocketObj)
249   Вызывает SocketObj->Close()
```

<a id="sym-799460"></a>

## FDisplayClusterTcpListener::Exit

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 253 · function

```
void FDisplayClusterTcpListener::Exit()
```

AST · строки 253–261

```
256 Если (SocketObj)
258   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(SocketObj)
259   Записывает в SocketObj значение nullptr
```

<a id="sym-799461"></a>

## FDisplayClusterTcpListener::GenIPv4Endpoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 263 · function

```
bool FDisplayClusterTcpListener::GenIPv4Endpoint(const FString & Addr,const uint16 Port,FIPv4Endpoint & EP) const
```

AST · строки 263–273

```
265 Объявляет — FIPv4Address IPv4Addr;
266 Если (!FIPv4Address::Parse(Addr, IPv4Addr))
268   Возвращает false
271 Записывает в EP значение FIPv4Endpoint(IPv4Addr, Port)
272 Возвращает true
```

<a id="sym-799462"></a>

## FDisplayClusterTcpListener::ProcessIncomingConnection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.cpp, строка 275 · function

```
bool FDisplayClusterTcpListener::ProcessIncomingConnection(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 275–330

```
277 Объявляет — FScopeLock Lock(&InternalsCS);
280 Объявляет — TUniquePtr<FDisplayClusterSocketOperations> SocketOps = MakeUnique<FDisplayClusterSocketOperations>(SessionInfo.Socket, 1024, FString("awaiting_for_hello_packet"), false);
281 Вызывает check(SocketOps)
284 Объявляет — TUniquePtr<FDisplayClusterSocketOperationsHelper<FDisplayClusterPacketInternal>> SocketOpsHelper = MakeUnique<FDisplayClusterSocketOperationsHelper<FDisplayClusterPacketInternal>>(*SocketOps.Get());
285 Вызывает check(SocketOpsHelper)
288 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloPacket = SocketOpsHelper->ReceivePacket();
289 Если (!HelloPacket)
291   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - Couldn't receive 'hello' packet", *SocketOps->GetConnectionName())
292   Возвращает false
296 Объявляет — FString MsgNodeId;
297 Объявляет — const FString MsgProtocol = HelloPacket->GetProtocol();
298 Если (HelloPacket->GetName().Equals(DisplayClusterHelloMessageStrings::Hello::Name, ESearchCase::IgnoreCase) && HelloPacket->GetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, MsgNodeId) && !MsgNodeId.IsEmpty() && !MsgProtocol.IsEmpty())
303   Записывает в SessionInfo.Protocol значение MsgProtocol
304   Записывает в SessionInfo.NodeId значение MsgNodeId
306 Иначе
308   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't parse the 'hello' message: %ls", *HelloPacket->ToLogString())
309   Возвращает false
313 Объявляет — FConnectionAcceptedDelegate* const Handler = ProtocolDispatchingMap.Find(SessionInfo.Protocol);
314 Если (!Handler)
316   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "No responsible service found for protocol: %ls", *SessionInfo.Protocol)
317   Возвращает false
322 Если (!Handler->Execute(SessionInfo))
324   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't transfer session ownership to a responsible server: %ls", *SessionInfo.ToString())
325   Возвращает false
329 Возвращает true
```

<a id="sym-799463"></a>

## FDisplayClusterTcpListener::FDisplayClusterTcpListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 25 · prototype

```
FDisplayClusterTcpListener::FDisplayClusterTcpListener(bool bIsShared,const FString & InName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799447)

<a id="sym-799464"></a>

## FDisplayClusterTcpListener::~FDisplayClusterTcpListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 26 · prototype

```
FDisplayClusterTcpListener::~FDisplayClusterTcpListener()
```

[Разбор связанной реализации](symbols-0800.md#sym-799448)

<a id="sym-799465"></a>

## FDisplayClusterTcpListener::StartListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 31 · prototype

```
bool FDisplayClusterTcpListener::StartListening(const FString & InAddr,const uint16 InPort)
```

[Разбор связанной реализации](symbols-0800.md#sym-799449)

Комментарий исходника

```
Start listening to address:port
```

<a id="sym-799466"></a>

## FDisplayClusterTcpListener::StartListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 34 · prototype

```
bool FDisplayClusterTcpListener::StartListening(const FIPv4Endpoint & Endpoint)
```

[Разбор связанной реализации](symbols-0800.md#sym-799450)

Комментарий исходника

```
Start listening to an endpoint
```

<a id="sym-799467"></a>

## FDisplayClusterTcpListener::StopListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 37 · prototype

```
void FDisplayClusterTcpListener::StopListening(bool bWaitForCompletion)
```

[Разбор связанной реализации](symbols-0800.md#sym-799451)

Комментарий исходника

```
Stop listening
```

<a id="sym-799468"></a>

## FDisplayClusterTcpListener::WaitForCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 40 · prototype

```
void FDisplayClusterTcpListener::WaitForCompletion()
```

[Разбор связанной реализации](symbols-0800.md#sym-799452)

Комментарий исходника

```
Wait unless working thread is finished
```

<a id="sym-799469"></a>

## FDisplayClusterTcpListener::IsListening

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 43 · function

```
bool FDisplayClusterTcpListener::IsListening() const
```

AST · строки 43–46

```
45 Возвращает bIsListening
```

<a id="sym-799470"></a>

## FDisplayClusterTcpListener::GetListeningParams

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 49 · prototype

```
bool FDisplayClusterTcpListener::GetListeningParams(FString & OutAddr,uint16 & OutPort)
```

[Разбор связанной реализации](symbols-0800.md#sym-799453)

Комментарий исходника

```
Returns listenting address & port
```

<a id="sym-799471"></a>

## FDisplayClusterTcpListener::GetListeningHost

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 52 · prototype

```
FString FDisplayClusterTcpListener::GetListeningHost() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799454)

Комментарий исходника

```
Returns listening host
```

<a id="sym-799472"></a>

## FDisplayClusterTcpListener::GetListeningPort

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 55 · prototype

```
uint16 FDisplayClusterTcpListener::GetListeningPort() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799455)

Комментарий исходника

```
Returns listening port
```

<a id="sym-799473"></a>

## FDisplayClusterTcpListener::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 58 · prototype

```
FDisplayClusterTcpListener::DECLARE_DELEGATE_RetVal_OneParam(bool,FConnectionAcceptedDelegate,FDisplayClusterSessionInfo &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FConnectionAcceptedDelegate,FDisplayClusterSessionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-799474"></a>

## FDisplayClusterTcpListener::OnConnectionAccepted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 61 · function

```
FConnectionAcceptedDelegate & FDisplayClusterTcpListener::OnConnectionAccepted()
```

Границы Ctags · строки 61–64

```
63 Возвращает ConnectionAcceptedDelegate
```

<a id="sym-799475"></a>

## FDisplayClusterTcpListener::OnConnectionAccepted

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 67 · prototype

```
FConnectionAcceptedDelegate & FDisplayClusterTcpListener::OnConnectionAccepted(const FString & ProtocolName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799456)

Комментарий исходника

```
Returns protocol - bound delegate
```

<a id="sym-799476"></a>

## FDisplayClusterTcpListener::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 72 · prototype

```
bool FDisplayClusterTcpListener::Init()
```

[Разбор связанной реализации](symbols-0800.md#sym-799457)

Комментарий исходника

```
~Begin FRunnable
```

<a id="sym-799477"></a>

## FDisplayClusterTcpListener::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 73 · prototype

```
uint32 FDisplayClusterTcpListener::Run()
```

[Разбор связанной реализации](symbols-0800.md#sym-799458)

<a id="sym-799478"></a>

## FDisplayClusterTcpListener::Stop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 74 · prototype

```
void FDisplayClusterTcpListener::Stop()
```

[Разбор связанной реализации](symbols-0800.md#sym-799459)

<a id="sym-799479"></a>

## FDisplayClusterTcpListener::Exit

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 75 · prototype

```
void FDisplayClusterTcpListener::Exit()
```

[Разбор связанной реализации](symbols-0800.md#sym-799460)

<a id="sym-799480"></a>

## FDisplayClusterTcpListener::GenIPv4Endpoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 81 · prototype

```
bool FDisplayClusterTcpListener::GenIPv4Endpoint(const FString & Addr,const uint16 Port,FIPv4Endpoint & EP) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799461)

Комментарий исходника

```
Fills endpoint data with given address and port
```

<a id="sym-799481"></a>

## FDisplayClusterTcpListener::ProcessIncomingConnection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Listener/DisplayClusterTcpListener.h, строка 106 · prototype

```
bool FDisplayClusterTcpListener::ProcessIncomingConnection(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799462)

Комментарий исходника

```
Handles incoming connections
```

<a id="sym-799482"></a>

## FDisplayClusterPacketBinary::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.cpp, строка 10 · function

```
bool FDisplayClusterPacketBinary::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 10–49

```
12 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
14 Если (!SocketOps.IsOpen())
16   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls not connected", *SocketOps.GetConnectionName())
17   Возвращает false
20 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - sending binary...", *SocketOps.GetConnectionName())
23 Объявляет — TArray<uint8>& DataBuffer = SocketOps.GetPersistentBuffer();
24 Вызывает DataBuffer.Reset()
27 Объявляет — uint32 WriteOffset = 0;
30 Объявляет — FPacketHeader PacketHeader;
31 Записывает в PacketHeader.PacketBodyLength значение static_cast<uint32>(PacketData.Num())
32 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Outgoing packet body length %d", *SocketOps.GetConnectionName(), PacketHeader.PacketBodyLength)
33 Вызывает FMemory::Memcpy(DataBuffer.GetData() + WriteOffset, &PacketHeader, sizeof(FPacketHeader))
34 Обновляет WriteOffset операцией += с sizeof(FPacketHeader)
37 Вызывает FMemory::Memcpy(DataBuffer.GetData() + WriteOffset, PacketData.GetData(), PacketData.Num())
38 Обновляет WriteOffset операцией += с PacketData.Num()
41 Если (!SocketOps.SendChunk(DataBuffer, WriteOffset, FString("send-binary")))
43   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - couldn't send binary data", *SocketOps.GetConnectionName())
44   Возвращает false
47 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Binary packet sent", *SocketOps.GetConnectionName())
48 Возвращает true
```

<a id="sym-799483"></a>

## FDisplayClusterPacketBinary::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.cpp, строка 51 · function

```
bool FDisplayClusterPacketBinary::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 51–89

```
53 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
55 Если (!SocketOps.IsOpen())
57   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - not connected", *SocketOps.GetConnectionName())
58   Возвращает false
62 Объявляет — TArray<uint8>& DataBuffer = SocketOps.GetPersistentBuffer();
65 Вызывает DataBuffer.Reset()
66 Если (!SocketOps.RecvChunk(DataBuffer, sizeof(FPacketHeader), FString("recv-binary-chunk-header")))
68   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - couldn't receive binary packet header. Remote host has disconnected.", *SocketOps.GetConnectionName())
69   Возвращает false
73 Объявляет — FPacketHeader PacketHeader;
74 Вызывает FMemory::Memcpy(&PacketHeader, DataBuffer.GetData(), sizeof(FPacketHeader))
75 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - binary header received: %ls", *SocketOps.GetConnectionName(), *PacketHeader.ToString())
76 Вызывает check(PacketHeader.PacketBodyLength > 0)
79 Вызывает DataBuffer.Reset()
80 Если (!SocketOps.RecvChunk(PacketData, PacketHeader.PacketBodyLength, FString("recv-binary-chunk-data")))
82   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - couldn't receive binary packet body", *SocketOps.GetConnectionName())
83   Возвращает false
86 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - binary body received", *SocketOps.GetConnectionName())
88 Возвращает true
```

<a id="sym-799484"></a>

## FDisplayClusterPacketBinary::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.cpp, строка 91 · function

```
FString FDisplayClusterPacketBinary::ToLogString(bool bDetailed) const
```

AST · строки 91–113

```
93 Если (bDetailed)
95   Объявляет — const int32 LogRange = 16;
97   Если (PacketData.Num() > (LogRange * 2))
99     Возвращает FString::Printf(TEXT("<length=%d, body=[%s...%s]>"), PacketData.Num(), *BytesToHex(PacketData.GetData(), LogRange), *BytesToHex(PacketData.GetData() + PacketData.Num() - LogRange, LogRange))
104   Иначе
106     Возвращает FString::Printf(TEXT("<length=%d, body=%s>"), PacketData.Num(), *BytesToHex(PacketData.GetData(), PacketData.Num()))
109 Иначе
111   Возвращает FString::Printf(TEXT("<length=%d>"), PacketData.Num())
```

<a id="sym-799485"></a>

## FDisplayClusterPacketBinary::GetPacketData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 15 · function

```
TArray<uint8> & FDisplayClusterPacketBinary::GetPacketData()
```

Границы Ctags · строки 15–18

```
17 Возвращает PacketData
```

<a id="sym-799486"></a>

## FDisplayClusterPacketBinary::GetPacketData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 20 · function

```
const TArray<uint8> & FDisplayClusterPacketBinary::GetPacketData() const
```

Границы Ctags · строки 20–23

```
22 Возвращает PacketData
```

<a id="sym-799487"></a>

## FDisplayClusterPacketBinary::SetEventData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 25 · function

```
void FDisplayClusterPacketBinary::SetEventData(const TArray<uint8> & InPacketData)
```

Выполняет присваивание PacketData из InPacketData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в PacketData значение InPacketData
```

<a id="sym-799488"></a>

## FDisplayClusterPacketBinary::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 34 · prototype

```
bool FDisplayClusterPacketBinary::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799482)

Комментарий исходника

```

IDisplayClusterPacket
```

<a id="sym-799489"></a>

## FDisplayClusterPacketBinary::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 35 · prototype

```
bool FDisplayClusterPacketBinary::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799483)

<a id="sym-799490"></a>

## FDisplayClusterPacketBinary::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 36 · prototype

```
FString FDisplayClusterPacketBinary::ToLogString(bool bDetailed=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799484)

<a id="sym-799491"></a>

## FDisplayClusterPacketBinary::FPacketHeader::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketBinary.h, строка 43 · function

```
FString FDisplayClusterPacketBinary::FPacketHeader::ToString()
```

AST · строки 43–46

```
45 Возвращает FString::Printf(TEXT("<length=%u>"), PacketBodyLength)
```

<a id="sym-799492"></a>

## FDisplayClusterPacketInternal::SerializeDC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 12 · function

```
void FDisplayClusterPacketInternal::SerializeDC(FArchive & Ar)
```

AST · строки 12–29

```
15 Операция — Ar << Name
16 Операция — Ar << Type
17 Операция — Ar << Protocol
20 Операция — Ar << CommResult
23 Операция — Ar << TextArguments
24 Операция — Ar << BinaryArguments
27 Операция — Ar << TextObjects
28 Операция — Ar << BinaryObjects
```

<a id="sym-799493"></a>

## FDisplayClusterPacketInternal::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 31 · function

```
FString FDisplayClusterPacketInternal::ToString() const
```

AST · строки 31–35

```
33 Возвращает FString::Printf(TEXT("<Protocol=%s, Type=%s, Name=%s, CommErr=%d Args={%s} Text_Objects=%d Bin_Objects=%d>"), *GetProtocol(), *GetType(), *GetName(), EnumToUnderlyingType(CommResult), *ArgsToString(), TextObjects.Num(), BinaryObjects.Num())
```

<a id="sym-799494"></a>

## FDisplayClusterPacketInternal::ArgsToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 37 · function

```
FString FDisplayClusterPacketInternal::ArgsToString() const
```

AST · строки 37–55

```
39 Объявляет — FString TmpStr;
40 Вызывает TmpStr.Reserve(512)
42 Перебор — for (const auto& Category : TextArguments)
44   Обновляет TmpStr операцией += с FString::Printf(TEXT("%s=["), *Category.Key)
46   Перебор — for (const auto& Argument : Category.Value)
48     Обновляет TmpStr операцией += с FString::Printf(TEXT("%s=%s "), *Argument.Key, *Argument.Value)
51   Обновляет TmpStr операцией += с FString("] ")
54 Возвращает TmpStr
```

<a id="sym-799495"></a>

## FDisplayClusterPacketInternal::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 57 · function

```
bool FDisplayClusterPacketInternal::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 57–97

```
59 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
61 Если (!SocketOps.IsOpen())
63   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls not connected", *SocketOps.GetConnectionName())
64   Возвращает false
67 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - sending internal packet...", *SocketOps.GetConnectionName())
69 Объявляет — TArray<uint8> DataBuffer;
70 Объявляет — FMemoryWriter MemoryWriter(DataBuffer);
73 Вызывает MemoryWriter.Seek(sizeof(FPacketHeader))
76 Вызывает SerializeDC(MemoryWriter)
79 Объявляет — FPacketHeader PacketHeader;
80 Записывает в PacketHeader.PacketBodyLength значение static_cast<uint32>(DataBuffer.Num() - sizeof(FPacketHeader))
81 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Outgoing packet header: %ls", *SocketOps.GetConnectionName(), *PacketHeader.ToString())
84 Вызывает FMemory::Memcpy(DataBuffer.GetData(), &PacketHeader, sizeof(FPacketHeader))
87 Объявляет — static const FString SendMsgLogStr(TEXT("send-internal-msg"));
88 Если (!SocketOps.SendChunk(DataBuffer, DataBuffer.Num(), SendMsgLogStr))
90   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - Couldn't send a packet", *SocketOps.GetConnectionName())
91   Возвращает false
94 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Packet sent", *SocketOps.GetConnectionName())
96 Возвращает true
```

<a id="sym-799496"></a>

## FDisplayClusterPacketInternal::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 99 · function

```
bool FDisplayClusterPacketInternal::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 99–148

```
101 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
103 Если (!SocketOps.IsOpen())
105   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - not connected", *SocketOps.GetConnectionName())
106   Возвращает false
110 Объявляет — TArray<uint8>& DataBuffer = SocketOps.GetPersistentBuffer();
113 Вызывает DataBuffer.Reset()
114 Объявляет — static const FString RecvChunkHeaderLogStr(TEXT("recv-internal-chunk-header"));
115 Если (!SocketOps.RecvChunk(DataBuffer, sizeof(FPacketHeader), RecvChunkHeaderLogStr))
117   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls couldn't receive packet header", *SocketOps.GetConnectionName())
118   Возвращает false
122 Объявляет — FPacketHeader PacketHeader;
123 Вызывает FMemory::Memcpy(&PacketHeader, DataBuffer.GetData(), sizeof(FPacketHeader))
124 Вызывает DataBuffer.Reset()
126 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - packet header received: %ls", *SocketOps.GetConnectionName(), *PacketHeader.ToString())
127 Вызывает check(PacketHeader.PacketBodyLength > 0)
130 Объявляет — static const FString RecvChunkBodyLogStr(TEXT("recv-internal-chunk-body"));
131 Если (!SocketOps.RecvChunk(DataBuffer, PacketHeader.PacketBodyLength, RecvChunkBodyLogStr))
133   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls couldn't receive packet body", *SocketOps.GetConnectionName())
134   Возвращает false
138 Вызывает DataBuffer.SetNumUninitialized(PacketHeader.PacketBodyLength, EAllowShrinking::No)
140 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - packet body received", *SocketOps.GetConnectionName())
143 Объявляет — FMemoryReader MemoryReader(DataBuffer);
144 Вызывает SerializeDC(MemoryReader)
147 Возвращает true
```

<a id="sym-799497"></a>

## FDisplayClusterPacketInternal::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.cpp, строка 150 · function

```
FString FDisplayClusterPacketInternal::ToLogString(bool bDetailed) const
```

AST · строки 150–153

```
152 Возвращает bDetailed ? ToString() : FString::Printf(TEXT("<Protocol=%s, Type=%s, Name=%s, CommErr=%d>"), *Protocol, *Type, *Name, EnumToUnderlyingType(CommResult))
```

<a id="sym-799498"></a>

## FDisplayClusterPacketInternal::FDisplayClusterPacketInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 23 · function

```
FDisplayClusterPacketInternal::FDisplayClusterPacketInternal()
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-799499"></a>

## FDisplayClusterPacketInternal::FDisplayClusterPacketInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 26 · function

```
FDisplayClusterPacketInternal::FDisplayClusterPacketInternal(const FString & InName,const FString & InType,const FString & InProtocol)
```

AST · строки 26–31

```
27 Инициализирует — : Name(InName) , Type(InType) , Protocol(InProtocol) , CommResult(EDisplayClusterCommResult::Ok)
31 Пустое тело функции.
```

<a id="sym-799500"></a>

## FDisplayClusterPacketInternal::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 35 · function

```
const FString & FDisplayClusterPacketInternal::GetName() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Name
```

<a id="sym-799501"></a>

## FDisplayClusterPacketInternal::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 41 · function

```
const FString & FDisplayClusterPacketInternal::GetType() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Type
```

<a id="sym-799502"></a>

## FDisplayClusterPacketInternal::GetProtocol

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 47 · function

```
const FString & FDisplayClusterPacketInternal::GetProtocol() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Protocol
```

<a id="sym-799503"></a>

## FDisplayClusterPacketInternal::GetCommResult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 52 · function

```
EDisplayClusterCommResult FDisplayClusterPacketInternal::GetCommResult() const
```

AST · строки 52–55

```
54 Возвращает CommResult
```

<a id="sym-799504"></a>

## FDisplayClusterPacketInternal::SetCommResult

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 57 · function

```
void FDisplayClusterPacketInternal::SetCommResult(EDisplayClusterCommResult InCommResult)
```

Выполняет присваивание CommResult из InCommResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в CommResult значение InCommResult
```

<a id="sym-799505"></a>

## FDisplayClusterPacketInternal::GetTextArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 65 · function

```
bool FDisplayClusterPacketInternal::GetTextArg(const FString & SectionName,const FString & ArgName,ValType & ArgVal) const
```

AST · строки 65–81

```
67 Объявляет — const TMap<FString, FString>* Section = TextArguments.Find(SectionName);
68 Если (!Section)
70   Возвращает false
73 Объявляет — const FString* Value = Section->Find(ArgName);
74 Если (!Value)
76   Возвращает false
79 Записывает в ArgVal значение DisplayClusterTypesConverter::template FromString<ValType>(*Value)
80 Возвращает true
```

<a id="sym-799506"></a>

## FDisplayClusterPacketInternal::SetTextArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 85 · function

```
void FDisplayClusterPacketInternal::SetTextArg(const FString & SectionName,const FString & ArgName,const ValType & ArgVal)
```

AST · строки 85–94

```
87 Объявляет — TMap<FString, FString>* Section = TextArguments.Find(SectionName);
88 Если (!Section)
90   Записывает в Section значение &TextArguments.Emplace(SectionName)
93 Вызывает Section->Emplace(ArgName, DisplayClusterTypesConverter::template ToString<ValType>(ArgVal))
```

<a id="sym-799507"></a>

## FDisplayClusterPacketInternal::RemoveTextArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 97 · function

```
void FDisplayClusterPacketInternal::RemoveTextArg(const FString & SectionName,const FString & ArgName)
```

AST · строки 97–104

```
99 Объявляет — TMap<FString, FString>* Section = TextArguments.Find(SectionName);
100 Если (Section)
102   Вызывает Section->Remove(ArgName)
```

<a id="sym-799508"></a>

## FDisplayClusterPacketInternal::GetTextArgs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 107 · function

```
const TMap<FString,FString> FDisplayClusterPacketInternal::GetTextArgs(const FString & SectionName) const
```

AST · строки 107–111

```
109 Объявляет — const TMap<FString, FString>* Section = TextArguments.Find(SectionName);
110 Возвращает Section ? *Section : TMap<FString, FString>()
```

<a id="sym-799509"></a>

## FDisplayClusterPacketInternal::SetTextArgs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 114 · function

```
void FDisplayClusterPacketInternal::SetTextArgs(const FString & SectionName,TMap<FString,FString> Data)
```

AST · строки 114–117

```
116 Вызывает TextArguments.Emplace(SectionName, MoveTemp(Data))
```

<a id="sym-799510"></a>

## FDisplayClusterPacketInternal::GetBinArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 121 · function

```
bool FDisplayClusterPacketInternal::GetBinArg(const FString & SectionName,const FString & ArgName,TArray<uint8> & ArgVal,bool bKeepData=false)
```

AST · строки 121–139

```
123 Объявляет — TMap<FString, TArray<uint8>>* Section = BinaryArguments.Find(SectionName);
124 Если (!Section)
126   Возвращает false
129 Если (bKeepData)
131   Объявляет — const TArray<uint8>* Value = Section->Find(ArgName);
132   Записывает в ArgVal значение Value ? *Value : TArray<uint8>()
133   Возвращает Value != nullptr
135 Иначе
137   Возвращает Section->RemoveAndCopyValue(ArgName, ArgVal)
```

<a id="sym-799511"></a>

## FDisplayClusterPacketInternal::SetBinArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 142 · function

```
void FDisplayClusterPacketInternal::SetBinArg(const FString & SectionName,const FString & ArgName,TArray<uint8> ArgVal)
```

AST · строки 142–145

```
144 Вызывает BinaryArguments.FindOrAdd(SectionName).Emplace(ArgName, MoveTemp(ArgVal))
```

<a id="sym-799512"></a>

## FDisplayClusterPacketInternal::RemoveBinArg

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 148 · function

```
void FDisplayClusterPacketInternal::RemoveBinArg(const FString & SectionName,const FString & ArgName)
```

AST · строки 148–155

```
150 Объявляет — TMap<FString, TArray<uint8>>* Section = BinaryArguments.Find(SectionName);
151 Если (Section)
153   Вызывает Section->Remove(ArgName)
```

<a id="sym-799513"></a>

## FDisplayClusterPacketInternal::GetBinArgs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 158 · function

```
TMap<FString,TArray<uint8>> FDisplayClusterPacketInternal::GetBinArgs(const FString & SectionName,bool bKeepData=false)
```

AST · строки 158–171

```
160 Если (bKeepData)
162   Объявляет — TMap<FString, TArray<uint8>>* Section = BinaryArguments.Find(SectionName);
163   Возвращает Section ? *Section : TMap<FString, TArray<uint8>>()
165 Иначе
167   Объявляет — TMap<FString, TArray<uint8>> SectionData;
168   Вызывает BinaryArguments.RemoveAndCopyValue(SectionName, SectionData)
169   Возвращает MoveTemp(SectionData)
```

<a id="sym-799514"></a>

## FDisplayClusterPacketInternal::SetBinArgs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 174 · function

```
void FDisplayClusterPacketInternal::SetBinArgs(const FString & SectionName,TMap<FString,TArray<uint8>> Data)
```

AST · строки 174–177

```
176 Вызывает BinaryArguments.Emplace(SectionName, MoveTemp(Data))
```

<a id="sym-799515"></a>

## FDisplayClusterPacketInternal::AddTextObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 181 · function

```
void FDisplayClusterPacketInternal::AddTextObject(const FString & SectionName,const FString & Object)
```

AST · строки 181–190

```
183 Объявляет — TArray<FString>* Section = TextObjects.Find(SectionName);
184 Если (!Section)
186   Записывает в Section значение &TextObjects.Emplace(SectionName)
189 Вызывает Section->Add(Object)
```

<a id="sym-799516"></a>

## FDisplayClusterPacketInternal::GetTextObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 193 · function

```
void FDisplayClusterPacketInternal::GetTextObjects(const FString & SectionName,TArray<FString> & OutObjects,bool bKeepData=false)
```

AST · строки 193–204

```
195 Если (bKeepData)
197   Объявляет — const TArray<FString>* Objects = TextObjects.Find(SectionName);
198   Записывает в OutObjects значение (Objects ? *Objects : TArray<FString>())
200 Иначе
202   Вызывает TextObjects.RemoveAndCopyValue(SectionName, OutObjects)
```

<a id="sym-799517"></a>

## FDisplayClusterPacketInternal::AddBinObject

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 208 · function

```
void FDisplayClusterPacketInternal::AddBinObject(const FString & SectionName,TArray<uint8> Object)
```

AST · строки 208–211

```
210 Вызывает BinaryObjects.FindOrAdd(SectionName).Add(MoveTemp(Object))
```

<a id="sym-799518"></a>

## FDisplayClusterPacketInternal::GetBinObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 214 · function

```
void FDisplayClusterPacketInternal::GetBinObjects(const FString & SectionName,TArray<TArray<uint8>> & OutObjects,bool bKeepData=false)
```

AST · строки 214–225

```
216 Если (bKeepData)
218   Объявляет — const TArray<TArray<uint8>>* Objects = BinaryObjects.Find(SectionName);
219   Записывает в OutObjects значение (Objects ? *Objects : TArray<TArray<uint8>>())
221 Иначе
223   Вызывает BinaryObjects.RemoveAndCopyValue(SectionName, OutObjects)
```

<a id="sym-799519"></a>

## FDisplayClusterPacketInternal::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 230 · prototype

```
bool FDisplayClusterPacketInternal::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799495)

Комментарий исходника

```
~ Begin IDisplayClusterPacket
```

<a id="sym-799520"></a>

## FDisplayClusterPacketInternal::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 231 · prototype

```
bool FDisplayClusterPacketInternal::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799496)

<a id="sym-799521"></a>

## FDisplayClusterPacketInternal::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 232 · prototype

```
FString FDisplayClusterPacketInternal::ToLogString(bool bDetailed=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799497)

<a id="sym-799522"></a>

## FDisplayClusterPacketInternal::SerializeDC

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 238 · prototype

```
void FDisplayClusterPacketInternal::SerializeDC(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0800.md#sym-799492)

Комментарий исходника

```
~ Begin IDisplayClusterSerializable
```

<a id="sym-799523"></a>

## FDisplayClusterPacketInternal::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 244 · prototype

```
FString FDisplayClusterPacketInternal::ToString() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799493)

Комментарий исходника

```
Text representation of the whole meessage
```

<a id="sym-799524"></a>

## FDisplayClusterPacketInternal::ArgsToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 245 · prototype

```
FString FDisplayClusterPacketInternal::ArgsToString() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799494)

<a id="sym-799525"></a>

## FDisplayClusterPacketInternal::FPacketHeader::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketInternal.h, строка 252 · function

```
FString FDisplayClusterPacketInternal::FPacketHeader::ToString()
```

AST · строки 252–255

```
254 Возвращает FString::Printf(TEXT("<length=%u>"), PacketBodyLength)
```

<a id="sym-799526"></a>

## FDisplayClusterPacketJson::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.cpp, строка 16 · function

```
bool FDisplayClusterPacketJson::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 16–65

```
18 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
20 Если (!SocketOps.IsOpen())
22   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls not connected", *SocketOps.GetConnectionName())
23   Возвращает false
26 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - sending json...", *SocketOps.GetConnectionName())
29 Объявляет — TArray<uint8>& DataBuffer = SocketOps.GetPersistentBuffer();
30 Вызывает DataBuffer.Reset()
33 Объявляет — FString OutputString;
34 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutputString);
35 Если (!FJsonSerializer::Serialize(JsonData.ToSharedRef(), JsonWriter))
37   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Couldn't serialize json data", *SocketOps.GetConnectionName())
38   Возвращает false
41 Объявляет — uint32 WriteOffset = 0;
44 Объявляет — FPacketHeader PacketHeader;
45 Записывает в PacketHeader.PacketBodyLength значение OutputString.Len()
46 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Outgoing packet header: %ls", *SocketOps.GetConnectionName(), *PacketHeader.ToString())
49 Вызывает FMemory::Memcpy(DataBuffer.GetData() + WriteOffset, &PacketHeader, sizeof(FPacketHeader))
50 Обновляет WriteOffset операцией += с sizeof(FPacketHeader)
53 Вызывает FMemory::Memcpy(DataBuffer.GetData() + WriteOffset, TCHAR_TO_ANSI(*OutputString), PacketHeader.PacketBodyLength)
54 Обновляет WriteOffset операцией += с PacketHeader.PacketBodyLength
57 Если (!SocketOps.SendChunk(DataBuffer, WriteOffset, FString("send-json")))
59   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - Couldn't send json", *SocketOps.GetConnectionName())
60   Возвращает false
63 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - Json sent", *SocketOps.GetConnectionName())
64 Возвращает true
```

<a id="sym-799527"></a>

## FDisplayClusterPacketJson::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.cpp, строка 67 · function

```
bool FDisplayClusterPacketJson::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

AST · строки 67–121

```
69 Объявляет — FScopeLock Lock(&SocketOps.GetSyncObj());
71 Если (!SocketOps.IsOpen())
73   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - not connected", *SocketOps.GetConnectionName())
74   Возвращает false
78 Объявляет — TArray<uint8>& DataBuffer = SocketOps.GetPersistentBuffer();
81 Объявляет — FPacketHeader PacketHeader;
82 Вызывает DataBuffer.Reset()
83 Если (!SocketOps.RecvChunk(DataBuffer, sizeof(FPacketHeader), FString("recv-json-chunk-header")))
85   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - couldn't receive packet header. Remote host has disconnected.", *SocketOps.GetConnectionName())
86   Возвращает false
90 Вызывает FMemory::Memcpy(&PacketHeader, DataBuffer.GetData(), sizeof(FPacketHeader))
91 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - json header received: %ls", *SocketOps.GetConnectionName(), *PacketHeader.ToString())
92 Вызывает check(PacketHeader.PacketBodyLength > 0)
95 Вызывает DataBuffer.Reset()
96 Если (!SocketOps.RecvChunk(DataBuffer, PacketHeader.PacketBodyLength, FString("recv-json-chunk-body")))
98   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - couldn't receive packet body", *SocketOps.GetConnectionName())
99   Возвращает false
102 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - json body received", *SocketOps.GetConnectionName())
105 Записывает в DataBuffer.GetData()[PacketHeader.PacketBodyLength] значение 0
106 Вызывает DataBuffer.AddUninitialized(PacketHeader.PacketBodyLength + 1)
108 Объявляет — const FString JsonString(reinterpret_cast<char*>(DataBuffer.GetData()));
109 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
112 Если (!FJsonSerializer::Deserialize(JsonReader, JsonData))
114   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls couldn't deserialize json packet", *SocketOps.GetConnectionName())
115   Возвращает false
119 Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - received json packet: %ls", *SocketOps.GetConnectionName(), *JsonString)
120 Возвращает true
```

<a id="sym-799528"></a>

## FDisplayClusterPacketJson::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.cpp, строка 123 · function

```
FString FDisplayClusterPacketJson::ToLogString(bool bDetailed) const
```

AST · строки 123–137

```
125 Если (bDetailed)
127   Объявляет — FString JsonString;
128   Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
129   Вызывает FJsonSerializer::Serialize(JsonData.ToSharedRef(), Writer)
131   Возвращает FString::Printf(TEXT("<%s>"), *JsonString)
133 Иначе
135   Возвращает FString("JsonObject")
```

<a id="sym-799529"></a>

## FDisplayClusterPacketJson::FDisplayClusterPacketJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 16 · function

```
FDisplayClusterPacketJson::FDisplayClusterPacketJson()
```

AST · строки 16–18

```
17 Инициализирует — : JsonData(new FJsonObject)
18 Пустое тело функции.
```

<a id="sym-799530"></a>

## FDisplayClusterPacketJson::GetJsonData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 21 · function

```
const TSharedPtr<FJsonObject> FDisplayClusterPacketJson::GetJsonData() const
```

AST · строки 21–24

```
23 Возвращает JsonData
```

<a id="sym-799531"></a>

## FDisplayClusterPacketJson::SetJsonData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 26 · function

```
void FDisplayClusterPacketJson::SetJsonData(TSharedPtr<FJsonObject> InJsonData)
```

Выполняет присваивание JsonData из InJsonData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в JsonData значение InJsonData
```

<a id="sym-799532"></a>

## FDisplayClusterPacketJson::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 35 · prototype

```
bool FDisplayClusterPacketJson::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799526)

Комментарий исходника

```

IDisplayClusterPacket
```

<a id="sym-799533"></a>

## FDisplayClusterPacketJson::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 36 · prototype

```
bool FDisplayClusterPacketJson::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

[Разбор связанной реализации](symbols-0800.md#sym-799527)

<a id="sym-799534"></a>

## FDisplayClusterPacketJson::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 37 · prototype

```
FString FDisplayClusterPacketJson::ToLogString(bool bDetailed=false) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799528)

<a id="sym-799535"></a>

## FDisplayClusterPacketJson::FPacketHeader::ToString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/DisplayClusterPacketJson.h, строка 44 · function

```
FString FDisplayClusterPacketJson::FPacketHeader::ToString()
```

AST · строки 44–47

```
46 Возвращает FString::Printf(TEXT("<length=%u>"), PacketBodyLength)
```

<a id="sym-799536"></a>

## IDisplayClusterPacket::~IDisplayClusterPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/IDisplayClusterPacket.h, строка 16 · prototype

```
IDisplayClusterPacket::~IDisplayClusterPacket()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799537"></a>

## IDisplayClusterPacket::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/IDisplayClusterPacket.h, строка 19 · prototype

```
bool IDisplayClusterPacket::SendPacket(FDisplayClusterSocketOperations & SocketOps)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799538"></a>

## IDisplayClusterPacket::RecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/IDisplayClusterPacket.h, строка 20 · prototype

```
bool IDisplayClusterPacket::RecvPacket(FDisplayClusterSocketOperations & SocketOps)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799539"></a>

## IDisplayClusterPacket::ToLogString

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Packet/IDisplayClusterPacket.h, строка 21 · prototype

```
FString IDisplayClusterPacket::ToLogString(bool bDetailed=false) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799540"></a>

## IDisplayClusterProtocolClusterSync::~IDisplayClusterProtocolClusterSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 23 · prototype

```
IDisplayClusterProtocolClusterSync::~IDisplayClusterProtocolClusterSync()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799541"></a>

## IDisplayClusterProtocolClusterSync::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 28 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::WaitForGameStart()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799542"></a>

## IDisplayClusterProtocolClusterSync::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 31 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::WaitForFrameStart()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799543"></a>

## IDisplayClusterProtocolClusterSync::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 34 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::WaitForFrameEnd()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799544"></a>

## IDisplayClusterProtocolClusterSync::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 37 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799545"></a>

## IDisplayClusterProtocolClusterSync::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 40 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799546"></a>

## IDisplayClusterProtocolClusterSync::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 43 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & OutBinaryEvents)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799547"></a>

## IDisplayClusterProtocolClusterSync::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 46 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799548"></a>

## IDisplayClusterProtocolClusterSync::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolClusterSync.h, строка 49 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolClusterSync::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799549"></a>

## IDisplayClusterProtocolEventsBinary::~IDisplayClusterProtocolEventsBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolEventsBinary.h, строка 17 · prototype

```
IDisplayClusterProtocolEventsBinary::~IDisplayClusterProtocolEventsBinary()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799550"></a>

## IDisplayClusterProtocolEventsBinary::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolEventsBinary.h, строка 22 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolEventsBinary::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799551"></a>

## IDisplayClusterProtocolEventsJson::~IDisplayClusterProtocolEventsJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolEventsJson.h, строка 17 · prototype

```
IDisplayClusterProtocolEventsJson::~IDisplayClusterProtocolEventsJson()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799552"></a>

## IDisplayClusterProtocolEventsJson::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolEventsJson.h, строка 22 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolEventsJson::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799553"></a>

## IDisplayClusterProtocolGenericBarrier::~IDisplayClusterProtocolGenericBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 16 · prototype

```
IDisplayClusterProtocolGenericBarrier::~IDisplayClusterProtocolGenericBarrier()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799554"></a>

## IDisplayClusterProtocolGenericBarrier::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 36 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,EBarrierControlResult & Result)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799555"></a>

## IDisplayClusterProtocolGenericBarrier::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 39 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::WaitUntilBarrierIsCreated(const FString & BarrierId,EBarrierControlResult & Result)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799556"></a>

## IDisplayClusterProtocolGenericBarrier::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 42 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::IsBarrierAvailable(const FString & BarrierId,EBarrierControlResult & Result)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799557"></a>

## IDisplayClusterProtocolGenericBarrier::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 45 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::ReleaseBarrier(const FString & BarrierId,EBarrierControlResult & Result)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799558"></a>

## IDisplayClusterProtocolGenericBarrier::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 48 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,EBarrierControlResult & Result)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799559"></a>

## IDisplayClusterProtocolGenericBarrier::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolGenericBarrier.h, строка 51 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolGenericBarrier::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,EBarrierControlResult & Result)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799560"></a>

## IDisplayClusterProtocolInternalComm::~IDisplayClusterProtocolInternalComm

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolInternalComm.h, строка 16 · prototype

```
IDisplayClusterProtocolInternalComm::~IDisplayClusterProtocolInternalComm()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799561"></a>

## IDisplayClusterProtocolInternalComm::operator <<

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolInternalComm.h, строка 36 · function

```
FArchive & IDisplayClusterProtocolInternalComm::operator <<(FArchive & Ar,FNodeServicesHostingInfo & Struct)
```

Границы Ctags · строки 36–43

```
38 Операция — Ar << Struct.ClusterSyncPort
39 Операция — Ar << Struct.BinaryEventsPort
40 Операция — Ar << Struct.JsonEventsPort
42 Возвращает Ar
```

<a id="sym-799562"></a>

## IDisplayClusterProtocolInternalComm::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolInternalComm.h, строка 58 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolInternalComm::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799563"></a>

## IDisplayClusterProtocolInternalComm::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolInternalComm.h, строка 61 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolInternalComm::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799564"></a>

## IDisplayClusterProtocolInternalComm::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolInternalComm.h, строка 64 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolInternalComm::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799565"></a>

## IDisplayClusterProtocolRenderSync::~IDisplayClusterProtocolRenderSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolRenderSync.h, строка 16 · prototype

```
IDisplayClusterProtocolRenderSync::~IDisplayClusterProtocolRenderSync()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799566"></a>

## IDisplayClusterProtocolRenderSync::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Protocol/IDisplayClusterProtocolRenderSync.h, строка 21 · prototype

```
EDisplayClusterCommResult IDisplayClusterProtocolRenderSync::SynchronizeOnBarrier()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799567"></a>

## FDisplayClusterClusterEventsBinaryClient::FDisplayClusterClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.cpp, строка 18 · function

```
FDisplayClusterClusterEventsBinaryClient::FDisplayClusterClusterEventsBinaryClient(const FName & InName,bool bIsInternal)
```

AST · строки 18–22

```
19 Инициализирует — : FDisplayClusterClient(InName.ToString(), 1) , bIsInternalClient(bIsInternal)
21 Пустое тело функции.
```

<a id="sym-799568"></a>

## FDisplayClusterClusterEventsBinaryClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.cpp, строка 28 · function

```
bool FDisplayClusterClusterEventsBinaryClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 28–55

```
31 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
33   Возвращает false
37 Если (bIsInternalClient)
40   Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterClusterEventsBinaryStrings::ProtocolName );
47   Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
48   Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
51   Возвращает SendPacket(HelloMsg)
54 Возвращает true
```

<a id="sym-799569"></a>

## FDisplayClusterClusterEventsBinaryClient::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.cpp, строка 61 · function

```
EDisplayClusterCommResult FDisplayClusterClusterEventsBinaryClient::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 61–86

```
64 Объявляет — TSharedPtr<FDisplayClusterPacketBinary> Request = UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventToBinaryPacket(const_cast<FDisplayClusterClusterEventBinary&>(Event));
65 Если (!Request)
67   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't convert binary cluster event data to net packet")
68   Возвращает EDisplayClusterCommResult::WrongRequestData
71 Объявляет — bool bResult = false;
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CEB::EmitClusterEventBinary)
76 Записывает в bResult значение SendPacket(Request)
79 Если (!bResult)
81   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't send binary cluster event")
82   Возвращает EDisplayClusterCommResult::NetworkError
85 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799570"></a>

## FDisplayClusterClusterEventsBinaryClient::FDisplayClusterClusterEventsBinaryClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.h, строка 21 · prototype

```
FDisplayClusterClusterEventsBinaryClient::FDisplayClusterClusterEventsBinaryClient(const FName & InName,bool bIsInternal=true)
```

[Разбор связанной реализации](symbols-0800.md#sym-799567)

<a id="sym-799571"></a>

## FDisplayClusterClusterEventsBinaryClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.h, строка 26 · prototype

```
bool FDisplayClusterClusterEventsBinaryClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799568)

Комментарий исходника

```
~ Begin IDisplayClusterClient
```

<a id="sym-799572"></a>

## FDisplayClusterClusterEventsBinaryClient::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryClient.h, строка 32 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterEventsBinaryClient::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0800.md#sym-799569)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-799573"></a>

## FDisplayClusterClusterEventsBinaryService::FDisplayClusterClusterEventsBinaryService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 18 · function

```
FDisplayClusterClusterEventsBinaryService::FDisplayClusterClusterEventsBinaryService(const FName & InInstanceName)
```

AST · строки 18–23

```
19 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
22 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterClusterEventsBinaryService::ProcessSessionClosed)
```

<a id="sym-799574"></a>

## FDisplayClusterClusterEventsBinaryService::~FDisplayClusterClusterEventsBinaryService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 25 · function

```
FDisplayClusterClusterEventsBinaryService::~FDisplayClusterClusterEventsBinaryService()
```

AST · строки 25–29

```
28 Вызывает OnSessionClosed().RemoveAll(this)
```

<a id="sym-799575"></a>

## FDisplayClusterClusterEventsBinaryService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 32 · function

```
FString FDisplayClusterClusterEventsBinaryService::GetProtocolName() const
```

AST · строки 32–35

```
34 Возвращает DisplayClusterClusterEventsBinaryStrings::ProtocolName
```

<a id="sym-799576"></a>

## FDisplayClusterClusterEventsBinaryService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 37 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterEventsBinaryService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 37–47

```
39 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
46 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketBinary, false>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799577"></a>

## FDisplayClusterClusterEventsBinaryService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 49 · function

```
void FDisplayClusterClusterEventsBinaryService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 49–65

```
51 Если (!SessionInfo.IsTerminatedByServer())
54   Если (SessionInfo.NodeId.IsSet())
57     Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
58     Записывает в EventInfo.NodeFailed значение SessionInfo.NodeId
59     Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::ConnectionLost
62     Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799578"></a>

## FDisplayClusterClusterEventsBinaryService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 70 · function

```
IDisplayClusterSessionPacketHandler<FDisplayClusterPacketBinary,false>::ReturnType FDisplayClusterClusterEventsBinaryService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketBinary> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST с фрагментами · строки 70–92

```
73 Если (!Request.IsValid())
75   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
76   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketBinary, false>::ReturnType()
80 Объявляет — FDisplayClusterClusterEventBinary ClusterEvent;
81 Если (!UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryPacketToBinaryEvent(Request, ClusterEvent))
83   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - couldn't translate net packet data to binary event", *GetName())
84   Возвращает typename IDisplayClusterSessionPacketHandler<FDisplayClusterPacketBinary, false>::ReturnType()
88 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - re-emitting cluster event for internal replication...", *GetName())
89 Вызывает EmitClusterEventBinary(ClusterEvent)
91 Возвращает typename IDisplayClusterSessionPacketHandler<FDisplayClusterPacketBinary, false>::ReturnType()
```

<a id="sym-799579"></a>

## FDisplayClusterClusterEventsBinaryService::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.cpp, строка 98 · function

```
EDisplayClusterCommResult FDisplayClusterClusterEventsBinaryService::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 98–104

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CEB::EmitClusterEventBinary)
102 Вызывает GDisplayCluster->GetPrivateClusterMgr()->EmitClusterEventBinary(Event, true)
103 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799580"></a>

## FDisplayClusterClusterEventsBinaryService::FDisplayClusterClusterEventsBinaryService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 21 · prototype

```
FDisplayClusterClusterEventsBinaryService::FDisplayClusterClusterEventsBinaryService(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799573)

<a id="sym-799581"></a>

## FDisplayClusterClusterEventsBinaryService::~FDisplayClusterClusterEventsBinaryService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 23 · prototype

```
FDisplayClusterClusterEventsBinaryService::~FDisplayClusterClusterEventsBinaryService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799574)

<a id="sym-799582"></a>

## FDisplayClusterClusterEventsBinaryService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 28 · prototype

```
FString FDisplayClusterClusterEventsBinaryService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799575)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799583"></a>

## FDisplayClusterClusterEventsBinaryService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 34 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterEventsBinaryService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799576)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799584"></a>

## FDisplayClusterClusterEventsBinaryService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 37 · prototype

```
void FDisplayClusterClusterEventsBinaryService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799577)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799585"></a>

## FDisplayClusterClusterEventsBinaryService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 42 · prototype

```
IDisplayClusterSessionPacketHandler<FDisplayClusterPacketBinary,false>::ReturnType FDisplayClusterClusterEventsBinaryService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketBinary> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799578)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799586"></a>

## FDisplayClusterClusterEventsBinaryService::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsBinary/DisplayClusterClusterEventsBinaryService.h, строка 48 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterEventsBinaryService::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0800.md#sym-799579)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-799587"></a>

## FDisplayClusterClusterEventsJsonClient::FDisplayClusterClusterEventsJsonClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.cpp, строка 18 · function

```
FDisplayClusterClusterEventsJsonClient::FDisplayClusterClusterEventsJsonClient(const FName & InName,bool bIsInternal)
```

AST · строки 18–22

```
19 Инициализирует — : FDisplayClusterClient(InName.ToString(), 1) , bIsInternalClient(bIsInternal)
21 Пустое тело функции.
```

<a id="sym-799588"></a>

## FDisplayClusterClusterEventsJsonClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.cpp, строка 28 · function

```
bool FDisplayClusterClusterEventsJsonClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 28–55

```
31 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
33   Возвращает false
37 Если (bIsInternalClient)
40   Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterClusterEventsJsonStrings::ProtocolName );
47   Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
48   Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
51   Возвращает SendPacket(HelloMsg)
54 Возвращает true
```

<a id="sym-799589"></a>

## FDisplayClusterClusterEventsJsonClient::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.cpp, строка 61 · function

```
EDisplayClusterCommResult FDisplayClusterClusterEventsJsonClient::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 61–86

```
64 Объявляет — TSharedPtr<FDisplayClusterPacketJson> Request = UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventToJsonPacket(Event);
65 Если (!Request)
67   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't convert json cluster event data to net packet")
68   Возвращает EDisplayClusterCommResult::WrongRequestData
71 Объявляет — bool bResult = false;
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CEJ::EmitClusterEventJson)
76 Записывает в bResult значение SendPacket(Request)
79 Если (!bResult)
81   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Couldn't send json cluster event")
82   Возвращает EDisplayClusterCommResult::NetworkError
85 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799590"></a>

## FDisplayClusterClusterEventsJsonClient::FDisplayClusterClusterEventsJsonClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.h, строка 19 · prototype

```
FDisplayClusterClusterEventsJsonClient::FDisplayClusterClusterEventsJsonClient(const FName & InName,bool bIsInternal=true)
```

[Разбор связанной реализации](symbols-0800.md#sym-799587)

<a id="sym-799591"></a>

## FDisplayClusterClusterEventsJsonClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.h, строка 24 · prototype

```
bool FDisplayClusterClusterEventsJsonClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799588)

Комментарий исходника

```
~ Begin IDisplayClusterClient
```

<a id="sym-799592"></a>

## FDisplayClusterClusterEventsJsonClient::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonClient.h, строка 30 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterEventsJsonClient::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0800.md#sym-799589)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-799593"></a>

## FDisplayClusterClusterEventsJsonService::FDisplayClusterClusterEventsJsonService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 20 · function

```
FDisplayClusterClusterEventsJsonService::FDisplayClusterClusterEventsJsonService(const FName & InInstanceName)
```

AST · строки 20–25

```
21 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
24 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterClusterEventsJsonService::ProcessSessionClosed)
```

<a id="sym-799594"></a>

## FDisplayClusterClusterEventsJsonService::~FDisplayClusterClusterEventsJsonService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 27 · function

```
FDisplayClusterClusterEventsJsonService::~FDisplayClusterClusterEventsJsonService()
```

AST · строки 27–31

```
30 Вызывает OnSessionClosed().RemoveAll(this)
```

<a id="sym-799595"></a>

## FDisplayClusterClusterEventsJsonService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 34 · function

```
FString FDisplayClusterClusterEventsJsonService::GetProtocolName() const
```

AST · строки 34–37

```
36 Возвращает DisplayClusterClusterEventsJsonStrings::ProtocolName
```

<a id="sym-799596"></a>

## FDisplayClusterClusterEventsJsonService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 39 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterEventsJsonService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 39–49

```
41 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
48 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketJson, false>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799597"></a>

## FDisplayClusterClusterEventsJsonService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 51 · function

```
void FDisplayClusterClusterEventsJsonService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 51–67

```
53 Если (!SessionInfo.IsTerminatedByServer())
56   Если (SessionInfo.NodeId.IsSet())
59     Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
60     Записывает в EventInfo.NodeFailed значение SessionInfo.NodeId
61     Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::ConnectionLost
64     Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799598"></a>

## FDisplayClusterClusterEventsJsonService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 73 · function

```
IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson,false>::ReturnType FDisplayClusterClusterEventsJsonService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketJson> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 73–115

```
76 Если (!Request.IsValid())
78   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
79   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
82 Объявляет — bool MandatoryFieldsExist = true;
84 Если (!Request->GetJsonData()->HasField(DisplayClusterClusterEventsJsonStrings::ArgName))
86   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Json packet doesn't have a mandatory field: %ls", *DisplayClusterClusterEventsJsonStrings::ArgName)
87   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
90 Если (!Request->GetJsonData()->HasField(DisplayClusterClusterEventsJsonStrings::ArgType))
92   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Json packet doesn't have a mandatory field: %ls", *DisplayClusterClusterEventsJsonStrings::ArgType)
93   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
96 Если (!Request->GetJsonData()->HasField(DisplayClusterClusterEventsJsonStrings::ArgCategory))
98   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "Json packet doesn't have a mandatory field: %ls", *DisplayClusterClusterEventsJsonStrings::ArgCategory)
99   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
103 Объявляет — FDisplayClusterClusterEventJson ClusterEvent;
104 Если (!UE::nDisplay::DisplayClusterNetworkDataConversion::JsonPacketToJsonEvent(Request, ClusterEvent))
106   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - couldn't translate net packet data to json event", *GetName())
107   Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
111 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - re-emitting cluster event for internal replication...", *GetName())
112 Вызывает EmitClusterEventJson(ClusterEvent)
114 Возвращает IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson, false>::ReturnType()
```

<a id="sym-799599"></a>

## FDisplayClusterClusterEventsJsonService::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.cpp, строка 121 · function

```
EDisplayClusterCommResult FDisplayClusterClusterEventsJsonService::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 121–127

```
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CEJ::EmitClusterEventJson)
125 Вызывает GDisplayCluster->GetPrivateClusterMgr()->EmitClusterEventJson(Event, true)
126 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799600"></a>

## FDisplayClusterClusterEventsJsonService::FDisplayClusterClusterEventsJsonService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 22 · prototype

```
FDisplayClusterClusterEventsJsonService::FDisplayClusterClusterEventsJsonService(const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799593)

<a id="sym-799601"></a>

## FDisplayClusterClusterEventsJsonService::~FDisplayClusterClusterEventsJsonService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 24 · prototype

```
FDisplayClusterClusterEventsJsonService::~FDisplayClusterClusterEventsJsonService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799594)

<a id="sym-799602"></a>

## FDisplayClusterClusterEventsJsonService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 29 · prototype

```
FString FDisplayClusterClusterEventsJsonService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799595)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799603"></a>

## FDisplayClusterClusterEventsJsonService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 35 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterEventsJsonService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799596)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799604"></a>

## FDisplayClusterClusterEventsJsonService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 40 · prototype

```
void FDisplayClusterClusterEventsJsonService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799597)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799605"></a>

## FDisplayClusterClusterEventsJsonService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 45 · prototype

```
IDisplayClusterSessionPacketHandler<FDisplayClusterPacketJson,false>::ReturnType FDisplayClusterClusterEventsJsonService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketJson> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799598)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799606"></a>

## FDisplayClusterClusterEventsJsonService::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterEventsJson/DisplayClusterClusterEventsJsonService.h, строка 51 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterEventsJsonService::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0800.md#sym-799599)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-799607"></a>

## FDisplayClusterClusterSyncClient::FDisplayClusterClusterSyncClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 21 · function

```
FDisplayClusterClusterSyncClient::FDisplayClusterClusterSyncClient(const FName & InName)
```

AST · строки 21–24

```
22 Инициализирует — : FDisplayClusterClient(InName.ToString())
23 Пустое тело функции.
```

<a id="sym-799608"></a>

## FDisplayClusterClusterSyncClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 30 · function

```
bool FDisplayClusterClusterSyncClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 30–51

```
33 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
35   Возвращает false
39 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName );
46 Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
47 Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
50 Возвращает SendPacket(HelloMsg)
```

<a id="sym-799609"></a>

## FDisplayClusterClusterSyncClient::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 57 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForGameStart()
```

AST · строки 57–78

```
59 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::WaitForGameStart::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
64 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::WaitForGameStart)
68 Записывает в Response значение SendRecvPacket(Request)
71 Если (!Response)
73   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
74   Возвращает EDisplayClusterCommResult::NetworkError
77 Возвращает Response->GetCommResult()
```

<a id="sym-799610"></a>

## FDisplayClusterClusterSyncClient::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 80 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForFrameStart()
```

AST · строки 80–101

```
82 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::WaitForFrameStart::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
87 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::WaitForFrameStart)
91 Записывает в Response значение SendRecvPacket(Request)
94 Если (!Response)
96   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
97   Возвращает EDisplayClusterCommResult::NetworkError
100 Возвращает Response->GetCommResult()
```

<a id="sym-799611"></a>

## FDisplayClusterClusterSyncClient::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 103 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForFrameEnd()
```

AST · строки 103–124

```
105 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::WaitForFrameEnd::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
110 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::WaitForFrameEnd)
114 Записывает в Response значение SendRecvPacket(Request)
117 Если (!Response)
119   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
120   Возвращает EDisplayClusterCommResult::NetworkError
123 Возвращает Response->GetCommResult()
```

<a id="sym-799612"></a>

## FDisplayClusterClusterSyncClient::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 126 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 126–188

```
128 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::GetTimeData::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
133 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::GetTimeData)
137 Записывает в Response значение SendRecvPacket(Request)
140 Если (!Response)
142   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
143   Возвращает EDisplayClusterCommResult::NetworkError
147 Объявляет — FString StrDeltaTime;
148 Если (!Response->GetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgDeltaTime, StrDeltaTime))
150   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't extract parameter: %ls", *DisplayClusterClusterSyncStrings::GetTimeData::ArgDeltaTime)
151   Возвращает EDisplayClusterCommResult::WrongResponseData
155 Записывает в OutDeltaTime значение DisplayClusterTypesConverter::template FromHexString<double>(StrDeltaTime)
157 Объявляет — FString StrGameTime;
158 Если (!Response->GetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgGameTime, StrGameTime))
160   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't extract parameter: %ls", *DisplayClusterClusterSyncStrings::GetTimeData::ArgGameTime)
161   Возвращает EDisplayClusterCommResult::WrongResponseData
165 Записывает в OutGameTime значение DisplayClusterTypesConverter::template FromHexString<double>(StrGameTime)
168 Объявляет — bool bIsFrameTimeValid = false;
169 Если (!Response->GetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgIsFrameTimeValid, bIsFrameTimeValid))
171   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't extract parameter: %ls", *DisplayClusterClusterSyncStrings::GetTimeData::ArgIsFrameTimeValid)
172   Возвращает EDisplayClusterCommResult::WrongResponseData
175 Если (bIsFrameTimeValid)
177   Объявляет — FQualifiedFrameTime NewFrameTime;
178   Если (!Response->GetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgFrameTime, NewFrameTime))
180     Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't extract parameter: %ls", *DisplayClusterClusterSyncStrings::GetTimeData::ArgFrameTime)
181     Возвращает EDisplayClusterCommResult::WrongResponseData
184   Записывает в OutFrameTime значение NewFrameTime
187 Возвращает Response->GetCommResult()
```

<a id="sym-799613"></a>

## FDisplayClusterClusterSyncClient::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 190 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 190–216

```
192 Объявляет — static TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::GetObjectsData::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
197 Вызывает Request->SetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetObjectsData::ArgSyncGroup, static_cast<uint8>(InSyncGroup))
199 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::GetObjectsData)
203 Записывает в Response значение SendRecvPacket(Request)
206 Если (!Response)
208   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
209   Возвращает EDisplayClusterCommResult::NetworkError
213 Записывает в OutObjectsData значение Response->GetBinArgs(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory)
215 Возвращает Response->GetCommResult()
```

<a id="sym-799614"></a>

## FDisplayClusterClusterSyncClient::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 218 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & OutBinaryEvents)
```

AST · строки 218–243

```
220 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::GetEventsData::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
225 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
228 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::GetEventsData)
229 Записывает в Response значение SendRecvPacket(Request)
232 Если (!Response)
234   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
235   Возвращает EDisplayClusterCommResult::NetworkError
239 Вызывает UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsFromInternalPacket(Response, OutJsonEvents)
240 Вызывает UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsFromInternalPacket(Response, OutBinaryEvents)
242 Возвращает Response->GetCommResult()
```

<a id="sym-799615"></a>

## FDisplayClusterClusterSyncClient::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 245 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 245–269

```
247 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::GetNativeInputData::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
252 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::GetNativeInputData)
256 Записывает в Response значение SendRecvPacket(Request)
259 Если (!Response)
261   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
262   Возвращает EDisplayClusterCommResult::NetworkError
266 Записывает в OutNativeInputData значение Response->GetBinArgs(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory)
268 Возвращает Response->GetCommResult()
```

<a id="sym-799616"></a>

## FDisplayClusterClusterSyncClient::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.cpp, строка 271 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 271–297

```
273 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterClusterSyncStrings::PropagateStatesData::Name, DisplayClusterClusterSyncStrings::TypeRequest, DisplayClusterClusterSyncStrings::ProtocolName);
278 Вызывает Request->SetBinArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::PropagateStatesData::ArgLocalStatesData, InLocalStatesData)
280 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_CS::PropagateStatesData)
284 Записывает в Response значение SendRecvPacket(Request)
287 Если (!Response)
289   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
290   Возвращает EDisplayClusterCommResult::NetworkError
294 Вызывает Response->GetBinArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::PropagateStatesData::ArgClusterStatesData, OutClusterStatesData)
296 Возвращает Response->GetCommResult()
```

<a id="sym-799617"></a>

## FDisplayClusterClusterSyncClient::FDisplayClusterClusterSyncClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 19 · prototype

```
FDisplayClusterClusterSyncClient::FDisplayClusterClusterSyncClient(const FName & InName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799607)

<a id="sym-799618"></a>

## FDisplayClusterClusterSyncClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 24 · prototype

```
bool FDisplayClusterClusterSyncClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799608)

Комментарий исходника

```
~ Begin IDisplayClusterClient
```

<a id="sym-799619"></a>

## FDisplayClusterClusterSyncClient::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 30 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0800.md#sym-799609)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-799620"></a>

## FDisplayClusterClusterSyncClient::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 31 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0800.md#sym-799610)

<a id="sym-799621"></a>

## FDisplayClusterClusterSyncClient::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 32 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0800.md#sym-799611)

<a id="sym-799622"></a>

## FDisplayClusterClusterSyncClient::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 33 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0800.md#sym-799612)

<a id="sym-799623"></a>

## FDisplayClusterClusterSyncClient::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 34 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799613)

<a id="sym-799624"></a>

## FDisplayClusterClusterSyncClient::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 35 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0800.md#sym-799614)

<a id="sym-799625"></a>

## FDisplayClusterClusterSyncClient::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799615)

<a id="sym-799626"></a>

## FDisplayClusterClusterSyncClient::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncClient.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncClient::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799616)

<a id="sym-799627"></a>

## FDisplayClusterClusterSyncService::FDisplayClusterClusterSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 36 · function

```
FDisplayClusterClusterSyncService::FDisplayClusterClusterSyncService(const FName & InInstanceName)
```

AST · строки 36–94

```
37 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
39 Объявляет — IDisplayCluster& DCAPI = IDisplayCluster::Get();
42 Объявляет — TSet<FString> NodeIds;
43 Если (const IDisplayClusterClusterManager* const ClusterMgr = DCAPI.GetClusterMgr())
45   Вызывает ClusterMgr->GetNodeIds(NodeIds)
49 Объявляет — UDisplayClusterConfigurationData* ConfigData = nullptr;
50 Если (const IDisplayClusterConfigManager* const ConfigMgr = DCAPI.GetConfigMgr())
52   Записывает в ConfigData значение ConfigMgr->GetConfig()
56 Если (ConfigData)
59   Объявляет — const FDisplayClusterConfigurationNetworkSettings& NetworkSettings = ConfigData->Cluster->Network;
61   Вызывает BarrierGameStart.Reset( FDisplayClusterBarrierFactory::CreateBarrier(TEXT("GameStart_barrier"), NodeIds, NetworkSettings.GameStartBarrierTimeout))
62   Вызывает BarrierFrameStart.Reset(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("FrameStart_barrier"), NodeIds, NetworkSettings.FrameStartBarrierTimeout))
63   Вызывает BarrierFrameEnd.Reset( FDisplayClusterBarrierFactory::CreateBarrier(TEXT("FrameEnd_barrier"), NodeIds, NetworkSettings.FrameEndBarrierTimeout))
64   Вызывает BarrierStatesSync.Reset(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("StatesSync_barrier"), NodeIds, NetworkSettings.FrameStartBarrierTimeout))
66 Иначе
68   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - Couldn't obtain cluster configuration. Using default barrier timeouts.", *GetName())
70   Объявляет — FDisplayClusterConfigurationNetworkSettings DefaultNetworkSettings;
71   Вызывает BarrierGameStart.Reset( FDisplayClusterBarrierFactory::CreateBarrier(TEXT("GameStart_barrier"), NodeIds, DefaultNetworkSettings.GameStartBarrierTimeout))
72   Вызывает BarrierFrameStart.Reset(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("FrameStart_barrier"), NodeIds, DefaultNetworkSettings.FrameStartBarrierTimeout))
73   Вызывает BarrierFrameEnd.Reset( FDisplayClusterBarrierFactory::CreateBarrier(TEXT("FrameEnd_barrier"), NodeIds, DefaultNetworkSettings.FrameEndBarrierTimeout))
74   Вызывает BarrierStatesSync.Reset(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("StatesSync_barrier"), NodeIds, DefaultNetworkSettings.FrameStartBarrierTimeout))
78 Вызывает ServiceBarriers.Emplace(BarrierGameStart->GetName(), &BarrierGameStart)
79 Вызывает ServiceBarriers.Emplace(BarrierFrameStart->GetName(), &BarrierFrameStart)
80 Вызывает ServiceBarriers.Emplace(BarrierFrameEnd->GetName(), &BarrierFrameEnd)
81 Вызывает ServiceBarriers.Emplace(BarrierStatesSync->GetName(), &BarrierStatesSync)
84 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
86   Вызывает (*BarrierIt.Value)->OnBarrierTimeout().AddRaw(this, &FDisplayClusterClusterSyncService::ProcessBarrierTimeout)
90 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterClusterSyncService::ProcessSessionClosed)
93 Вызывает BarrierStatesSync->GetPreSyncEndDelegate().BindRaw(this, &FDisplayClusterClusterSyncService::OnStatesSync)
```

<a id="sym-799628"></a>

## FDisplayClusterClusterSyncService::~FDisplayClusterClusterSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 96 · function

```
FDisplayClusterClusterSyncService::~FDisplayClusterClusterSyncService()
```

AST · строки 96–111

```
99 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
101   Вызывает (*BarrierIt.Value)->OnBarrierTimeout().RemoveAll(this)
105 Вызывает BarrierStatesSync->GetPreSyncEndDelegate().Unbind()
108 Вызывает OnSessionClosed().RemoveAll(this)
110 Вызывает ShutdownImpl()
```

<a id="sym-799629"></a>

## FDisplayClusterClusterSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 114 · function

```
bool FDisplayClusterClusterSyncService::Start(const FString & Address,const uint16 Port)
```

AST · строки 114–120

```
117 Вызывает StartInternal()
119 Возвращает FDisplayClusterServer::Start(Address, Port)
```

<a id="sym-799630"></a>

## FDisplayClusterClusterSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 122 · function

```
bool FDisplayClusterClusterSyncService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

AST · строки 122–128

```
125 Вызывает StartInternal()
127 Возвращает FDisplayClusterServer::Start(ExternalListener)
```

<a id="sym-799631"></a>

## FDisplayClusterClusterSyncService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 130 · function

```
void FDisplayClusterClusterSyncService::Shutdown()
```

AST · строки 130–136

```
133 Вызывает ShutdownImpl()
135 Возвращает FDisplayClusterServer::Shutdown()
```

<a id="sym-799632"></a>

## FDisplayClusterClusterSyncService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 138 · function

```
FString FDisplayClusterClusterSyncService::GetProtocolName() const
```

AST · строки 138–141

```
140 Возвращает DisplayClusterClusterSyncStrings::ProtocolName
```

<a id="sym-799633"></a>

## FDisplayClusterClusterSyncService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 143 · function

```
void FDisplayClusterClusterSyncService::KillSession(const FString & NodeId)
```

AST · строки 143–153

```
146 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
148   Вызывает (*BarrierIt.Value)->UnregisterSyncCaller(NodeId)
152 Вызывает FDisplayClusterServer::KillSession(NodeId)
```

<a id="sym-799634"></a>

## FDisplayClusterClusterSyncService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 155 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterSyncService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 155–165

```
157 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
164 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketInternal, true>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799635"></a>

## FDisplayClusterClusterSyncService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 167 · function

```
void FDisplayClusterClusterSyncService::StartInternal()
```

AST · строки 167–174

```
170 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
172   Вызывает (*BarrierIt.Value)->Activate()
```

<a id="sym-799636"></a>

## FDisplayClusterClusterSyncService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 176 · function

```
void FDisplayClusterClusterSyncService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 176–200

```
178 Если (!SessionInfo.IsTerminatedByServer())
181   Если (SessionInfo.NodeId.IsSet())
183     Объявляет — const FString NodeId = SessionInfo.NodeId.Get(FString());
186     Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
188       Вызывает (*BarrierIt.Value)->UnregisterSyncCaller(NodeId)
192     Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
193     Записывает в EventInfo.NodeFailed значение SessionInfo.NodeId
194     Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::ConnectionLost
197     Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799637"></a>

## FDisplayClusterClusterSyncService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 202 · function

```
void FDisplayClusterClusterSyncService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

AST · строки 202–224

```
205 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
207   Перебор — for (const FString& NodeId : NodesTimedOut)
209     Вызывает (*BarrierIt.Value)->UnregisterSyncCaller(NodeId)
214 Перебор — for (const FString& NodeId : NodesTimedOut)
217   Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
218   Записывает в EventInfo.NodeFailed значение NodeId
219   Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::BarrierTimeOut
222   Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799638"></a>

## FDisplayClusterClusterSyncService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 226 · function

```
void FDisplayClusterClusterSyncService::ShutdownImpl()
```

AST · строки 226–233

```
229 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>*>& BarrierIt : ServiceBarriers)
231   Вызывает (*BarrierIt.Value)->Deactivate()
```

<a id="sym-799639"></a>

## FDisplayClusterClusterSyncService::OnStatesSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 235 · function

```
void FDisplayClusterClusterSyncService::OnStatesSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

AST · строки 235–361

```
237 Объявляет — using namespace UE::nDisplay::Cluster::Private;
240 Объявляет — const int32 NodesNum = SyncData.RequestData.Num();
243 Объявляет — TArray<TMap<FName, FCustomStateRequestBlob>> InputData;
244 Вызывает InputData.AddDefaulted(NodesNum)
247 Объявляет — TArray<FString> NodeIds;
248 Вызывает SyncData.RequestData.GenerateKeyArray(NodeIds)
251 Объявляет — TArray<FName> NodeNames;
252 Вызывает NodeNames.Reserve(NodeIds.Num())
253 Перебор — for(const FString& NodeId : NodeIds)
255   Вызывает NodeNames.Add(*NodeId)
259 Перебор — for (const FString& NodeId : NodeIds)
261   Вызывает SyncData.ResponseData.Emplace(NodeId)
265 Вызывает ParallelFor( NodesNum, [ NodeIds = static_cast<const TArray<FString>&>(NodeIds), Request = SyncData.RequestData, &InputData ](int32 JobIndex) { // Deserialize request from a single cluster node const TArray<uint8>& NodeRequestData = Request.FindChecked(NodeIds[JobIndex]); FMemoryReader DataReader(NodeRequestData); // Read states num int32 StatesNum = 0; DataReader << StatesNum; // Deserialize all the blobs for (int32 StateIdx = 0; StateIdx < StatesNum; ++StateIdx) { FCustomStateRequestBlob StateBlob; StateBlob.Serialize(DataReader); InputData[JobIndex].Emplace(StateBlob.StateName, MoveTemp(StateBlob)); } })
291 Объявляет — TArray<TMap<FName, FCustomStateResponseBlob>> OutputData;
292 Вызывает OutputData.AddDefaulted(NodesNum)
295 Вызывает ParallelFor( NodesNum, [ NodesNum, NodeIds = static_cast<const TArray<FString>&>(NodeIds), NodeNames = static_cast<const TArray<FName>&>(NodeNames), InputData = static_cast<const TArray<TMap<FName, FCustomStateRequestBlob>>&>(InputData), &OutputData, &ResponseContainer = SyncData.ResponseData ](int32 JobIndex) { // Iterate through the states available on the node that is being processed currently (destination states) const TMap<FName, FCustomStateRequestBlob>& DstNode = InputData[JobIndex]; for (const TPair<FName, FCustomStateRequestBlob>& DstState : DstNode) { // Iterate through every node to collect all the data we want to grab for (int32 SrcNodeIdx = 0; SrcNodeIdx < NodesNum; ++SrcNodeIdx) { // Don't send data back. So far, it's not expected that any sender's data // can be changed on the server side. Therefore no need to waste traffic // on sending this data back. But this may change in the future. if (SrcNodeIdx == JobIndex) { continue; } // Node ID that we want to grab data from const FName& SrcNodeName = NodeNames[SrcNodeIdx]; // If destination state wants to get update for the source node if (!DstState.Value.bCustomUpstream || DstState.Value.UpstreamNodes.Contains(SrcNodeName)) { // If the source node has registered the same state ... if (const FCustomStateRequestBlob* const FoundSrcBlob = InputData[SrcNodeIdx].Find(DstState.Key)) { // ... and exposed it if (FoundSrcBlob->bExposesData) { // Then it needs to be sent to the destination FCustomStateResponseBlob& ResponseBlob = OutputData[JobIndex].FindOrAdd(DstState.Key); ResponseBlob.StateName = DstState.Key; ResponseBlob.NodeStates.Emplace(SrcNodeName, MakeTuple(FoundSrcBlob->StateType, FoundSrcBlob->StateData)); } } } } } // Response buffer for current node (JobIndex) const FString NodeId = NodeIds[JobIndex]; TArray<uint8>& ResponseBuffer = ResponseContainer.FindChecked(NodeId); FMemoryWriter DataWriter(ResponseBuffer); // Response data for current node TMap<FName, FCustomStateResponseBlob>& OutputMap = OutputData[JobIndex]; // Write states num int32 NumStates = OutputMap.Num(); DataWriter << NumStates; // Write states for (TPair<FName, FCustomStateResponseBlob>& SrcState : OutputMap) { SrcState.Value.Serialize(DataWriter); } })
```

<a id="sym-799640"></a>

## FDisplayClusterClusterSyncService::OnStatesSync::__anoncad51aad0102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 272 · function

```
FDisplayClusterClusterSyncService::OnStatesSync::__anoncad51aad0102(int32 JobIndex)
```

Лямбда AST · строки 272–288

```
267 Захват лямбды — [ NodeIds = static_cast<const TArray<FString>&>(NodeIds), Request = SyncData.RequestData, &InputData ]
274 Объявляет — const TArray<uint8>& NodeRequestData = Request.FindChecked(NodeIds[JobIndex]);
275 Объявляет — FMemoryReader DataReader(NodeRequestData);
278 Объявляет — int32 StatesNum = 0;
279 Операция — DataReader << StatesNum
282 Цикл — for (int32 StateIdx = 0; StateIdx < StatesNum; ++StateIdx)
284   Объявляет — FCustomStateRequestBlob StateBlob;
285   Вызывает StateBlob.Serialize(DataReader)
286   Вызывает InputData[JobIndex].Emplace(StateBlob.StateName, MoveTemp(StateBlob))
```

<a id="sym-799641"></a>

## FDisplayClusterClusterSyncService::OnStatesSync::__anoncad51aad0202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 305 · function

```
FDisplayClusterClusterSyncService::OnStatesSync::__anoncad51aad0202(int32 JobIndex)
```

Лямбда AST · строки 305–360

```
297 Захват лямбды — [ NodesNum, NodeIds = static_cast<const TArray<FString>&>(NodeIds), NodeNames = static_cast<const TArray<FName>&>(NodeNames), InputData = static_cast<const TArray<TMap<FName, FCustomStateRequestBlob>>&>(InputData), &OutputData, &ResponseContainer = SyncData.ResponseData ]
307 Объявляет — const TMap<FName, FCustomStateRequestBlob>& DstNode = InputData[JobIndex];
308 Перебор — for (const TPair<FName, FCustomStateRequestBlob>& DstState : DstNode)
311   Цикл — for (int32 SrcNodeIdx = 0; SrcNodeIdx < NodesNum; ++SrcNodeIdx)
316     Если (SrcNodeIdx == JobIndex)
318       Переходит к следующей итерации — continue;
322     Объявляет — const FName& SrcNodeName = NodeNames[SrcNodeIdx];
325     Если (!DstState.Value.bCustomUpstream || DstState.Value.UpstreamNodes.Contains(SrcNodeName))
328       Если (const FCustomStateRequestBlob* const FoundSrcBlob = InputData[SrcNodeIdx].Find(DstState.Key))
331         Если (FoundSrcBlob->bExposesData)
334           Объявляет — FCustomStateResponseBlob& ResponseBlob = OutputData[JobIndex].FindOrAdd(DstState.Key);
335           Записывает в ResponseBlob.StateName значение DstState.Key
336           Вызывает ResponseBlob.NodeStates.Emplace(SrcNodeName, MakeTuple(FoundSrcBlob->StateType, FoundSrcBlob->StateData))
344 Объявляет — const FString NodeId = NodeIds[JobIndex];
345 Объявляет — TArray<uint8>& ResponseBuffer = ResponseContainer.FindChecked(NodeId);
346 Объявляет — FMemoryWriter DataWriter(ResponseBuffer);
349 Объявляет — TMap<FName, FCustomStateResponseBlob>& OutputMap = OutputData[JobIndex];
352 Объявляет — int32 NumStates = OutputMap.Num();
353 Операция — DataWriter << NumStates
356 Перебор — for (TPair<FName, FCustomStateResponseBlob>& SrcState : OutputMap)
358   Вызывает SrcState.Value.Serialize(DataWriter)
```

<a id="sym-799642"></a>

## FDisplayClusterClusterSyncService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 367 · function

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterClusterSyncService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 367–505

```
370 Если (!Request.IsValid())
372   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
373   Возвращает nullptr
377 Вызывает SetSessionInfoCache(SessionInfo)
379 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - Processing packet: %ls", *GetName(), *Request->ToLogString())
382 Если (!Request->GetProtocol().Equals(DisplayClusterClusterSyncStrings::ProtocolName, ESearchCase::IgnoreCase) || !Request->GetType().Equals(DisplayClusterClusterSyncStrings::TypeRequest, ESearchCase::IgnoreCase))
385   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Unsupported packet type: %ls", *GetName(), *Request->ToLogString())
386   Возвращает nullptr
390 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response = MakeShared<FDisplayClusterPacketInternal>(Request->GetName(), DisplayClusterClusterSyncStrings::TypeResponse, Request->GetProtocol());
393 Объявляет — const FString& ReqName = Request->GetName();
394 Если (ReqName.Equals(DisplayClusterClusterSyncStrings::WaitForGameStart::Name, ESearchCase::IgnoreCase))
396   Объявляет — const EDisplayClusterCommResult CommResult = WaitForGameStart();
397   Вызывает Response->SetCommResult(CommResult)
399   Возвращает Response
401 Иначе
401   Если (ReqName.Equals(DisplayClusterClusterSyncStrings::WaitForFrameStart::Name, ESearchCase::IgnoreCase))
403     Объявляет — const EDisplayClusterCommResult CommResult = WaitForFrameStart();
404     Вызывает Response->SetCommResult(CommResult)
406     Возвращает Response
408   Иначе
408     Если (ReqName.Equals(DisplayClusterClusterSyncStrings::WaitForFrameEnd::Name, ESearchCase::IgnoreCase))
410       Объявляет — const EDisplayClusterCommResult CommResult = WaitForFrameEnd();
411       Вызывает Response->SetCommResult(CommResult)
413       Возвращает Response
415     Иначе
415       Если (ReqName.Equals(DisplayClusterClusterSyncStrings::GetTimeData::Name, ESearchCase::IgnoreCase))
417         Объявляет — double DeltaTime = 0.0f;
418         Объявляет — double GameTime = 0.0f;
419         Объявляет — TOptional<FQualifiedFrameTime> FrameTime;
421         Объявляет — const EDisplayClusterCommResult CommResult = GetTimeData(DeltaTime, GameTime, FrameTime);
424         Объявляет — const FString StrDeltaTime = DisplayClusterTypesConverter::template ToHexString<double>(DeltaTime);
425         Объявляет — const FString StrGameTime = DisplayClusterTypesConverter::template ToHexString<double>(GameTime);
427         Вызывает Response->SetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgDeltaTime, StrDeltaTime)
428         Вызывает Response->SetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgGameTime, StrGameTime)
429         Вызывает Response->SetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgIsFrameTimeValid, FrameTime.IsSet())
431         Если (FrameTime.IsSet())
433           Вызывает Response->SetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgFrameTime, FrameTime.GetValue())
435         Иначе
437           Вызывает Response->RemoveTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetTimeData::ArgFrameTime)
440         Вызывает Response->SetCommResult(CommResult)
442         Возвращает Response
444       Иначе
444         Если (ReqName.Equals(DisplayClusterClusterSyncStrings::GetObjectsData::Name, ESearchCase::IgnoreCase))
446           Объявляет — uint8 SyncGroupNum = 0;
447           Вызывает Request->GetTextArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::GetObjectsData::ArgSyncGroup, SyncGroupNum)
448           Объявляет — EDisplayClusterSyncGroup SyncGroup = (EDisplayClusterSyncGroup)SyncGroupNum;
450           Объявляет — TMap<FString, TArray<uint8>> ObjectsData;
451           Объявляет — const EDisplayClusterCommResult CommResult = GetObjectsData(SyncGroup, ObjectsData);
453           Вызывает Response->SetBinArgs(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, MoveTemp(ObjectsData))
455           Вызывает Response->SetCommResult(CommResult)
457           Возвращает Response
459         Иначе
459           Если (ReqName.Equals(DisplayClusterClusterSyncStrings::GetEventsData::Name, ESearchCase::IgnoreCase))
461             Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventJson, ESPMode::ThreadSafe>> JsonEvents;
462             Объявляет — TArray<TSharedPtr<FDisplayClusterClusterEventBinary, ESPMode::ThreadSafe>> BinaryEvents;
464             Объявляет — const EDisplayClusterCommResult CommResult = GetEventsData(JsonEvents, BinaryEvents);
466             Вызывает UE::nDisplay::DisplayClusterNetworkDataConversion::JsonEventsToInternalPacket(JsonEvents, Response)
467             Вызывает UE::nDisplay::DisplayClusterNetworkDataConversion::BinaryEventsToInternalPacket(BinaryEvents, Response)
469             Вызывает Response->SetCommResult(CommResult)
471             Возвращает Response
473           Иначе
473             Если (ReqName.Equals(DisplayClusterClusterSyncStrings::GetNativeInputData::Name, ESearchCase::IgnoreCase))
475               Объявляет — TMap<FString, TArray<uint8>> NativeInputData;
477               Объявляет — const EDisplayClusterCommResult CommResult = GetNativeInputData(NativeInputData);
479               Вызывает Response->SetBinArgs(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, MoveTemp(NativeInputData))
481               Вызывает Response->SetCommResult(CommResult)
483               Возвращает Response
485             Иначе
485               Если (ReqName.Equals(DisplayClusterClusterSyncStrings::PropagateStatesData::Name, ESearchCase::IgnoreCase))
487                 Объявляет — TArray<uint8> NodeStatesData;
489                 Вызывает Request->GetBinArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::PropagateStatesData::ArgLocalStatesData, NodeStatesData)
491                 Объявляет — TArray<uint8> ClusterStatesData;
492                 Объявляет — const EDisplayClusterCommResult CommResult = PropagateStatesData(NodeStatesData, ClusterStatesData);
494                 Вызывает Response->SetBinArg(DisplayClusterClusterSyncStrings::ArgumentsDefaultCategory, DisplayClusterClusterSyncStrings::PropagateStatesData::ArgClusterStatesData, ClusterStatesData)
496                 Вызывает Response->SetCommResult(CommResult)
498                 Возвращает Response
502 Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - No dispatcher found for packet '%ls'", *GetName(), *Request->GetName())
504 Возвращает nullptr
```

<a id="sym-799643"></a>

## FDisplayClusterClusterSyncService::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 511 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForGameStart()
```

AST · строки 511–518

```
513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::WaitForGameStart)
515 Объявляет — const FString CachedNodeId = GetSessionInfoCache().NodeId.Get(FString());
516 Вызывает BarrierGameStart->Wait(CachedNodeId)
517 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799644"></a>

## FDisplayClusterClusterSyncService::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 520 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForFrameStart()
```

AST · строки 520–527

```
522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::WaitForFrameStart)
524 Объявляет — const FString CachedNodeId = GetSessionInfoCache().NodeId.Get(FString());
525 Вызывает BarrierFrameStart->Wait(CachedNodeId)
526 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799645"></a>

## FDisplayClusterClusterSyncService::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 529 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForFrameEnd()
```

AST · строки 529–536

```
531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::WaitForFrameEnd)
533 Объявляет — const FString CachedNodeId = GetSessionInfoCache().NodeId.Get(FString());
534 Вызывает BarrierFrameEnd->Wait(CachedNodeId)
535 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799646"></a>

## FDisplayClusterClusterSyncService::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 538 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 538–547

```
540 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::GetTimeData)
542 Объявляет — FDisplayClusterCommRequestHandlerBase& Handler = (IsLocalRequest() ? static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerLocal::Get()) : static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerRemote::Get()));
546 Возвращает Handler.GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
```

<a id="sym-799647"></a>

## FDisplayClusterClusterSyncService::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 549 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 549–558

```
551 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::GetObjectsData)
553 Объявляет — FDisplayClusterCommRequestHandlerBase& Handler = (IsLocalRequest() ? static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerLocal::Get()) : static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerRemote::Get()));
557 Возвращает Handler.GetObjectsData(InSyncGroup, OutObjectsData)
```

<a id="sym-799648"></a>

## FDisplayClusterClusterSyncService::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 560 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & OutBinaryEvents)
```

AST · строки 560–569

```
562 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::GetEventsData)
564 Объявляет — FDisplayClusterCommRequestHandlerBase& Handler = (IsLocalRequest() ? static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerLocal::Get()) : static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerRemote::Get()));
568 Возвращает Handler.GetEventsData(OutJsonEvents, OutBinaryEvents)
```

<a id="sym-799649"></a>

## FDisplayClusterClusterSyncService::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 571 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 571–580

```
573 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::GetNativeInputData)
575 Объявляет — FDisplayClusterCommRequestHandlerBase& Handler = (IsLocalRequest() ? static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerLocal::Get()) : static_cast<FDisplayClusterCommRequestHandlerBase&>(FDisplayClusterCommRequestHandlerRemote::Get()));
579 Возвращает Handler.GetNativeInputData(OutNativeInputData)
```

<a id="sym-799650"></a>

## FDisplayClusterClusterSyncService::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.cpp, строка 582 · function

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 582–589

```
584 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_CS::PropagateStatesData)
586 Объявляет — const FString CachedNodeId = GetSessionInfoCache().NodeId.Get(FString());
587 Вызывает BarrierStatesSync->WaitWithData(CachedNodeId, InLocalStatesData, OutClusterStatesData)
588 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799651"></a>

## FDisplayClusterClusterSyncService::FDisplayClusterClusterSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 23 · prototype

```
FDisplayClusterClusterSyncService::FDisplayClusterClusterSyncService(const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799627)

<a id="sym-799652"></a>

## FDisplayClusterClusterSyncService::~FDisplayClusterClusterSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 25 · prototype

```
FDisplayClusterClusterSyncService::~FDisplayClusterClusterSyncService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799628)

<a id="sym-799653"></a>

## FDisplayClusterClusterSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 30 · prototype

```
bool FDisplayClusterClusterSyncService::Start(const FString & Address,const uint16 Port)
```

[Разбор связанной реализации](symbols-0800.md#sym-799629)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799654"></a>

## FDisplayClusterClusterSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 31 · prototype

```
bool FDisplayClusterClusterSyncService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

[Разбор связанной реализации](symbols-0800.md#sym-799630)

<a id="sym-799655"></a>

## FDisplayClusterClusterSyncService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 32 · prototype

```
void FDisplayClusterClusterSyncService::Shutdown()
```

[Разбор связанной реализации](symbols-0800.md#sym-799631)

<a id="sym-799656"></a>

## FDisplayClusterClusterSyncService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 33 · prototype

```
FString FDisplayClusterClusterSyncService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799632)

<a id="sym-799657"></a>

## FDisplayClusterClusterSyncService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 34 · prototype

```
void FDisplayClusterClusterSyncService::KillSession(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799633)

<a id="sym-799658"></a>

## FDisplayClusterClusterSyncService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 40 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterClusterSyncService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799634)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799659"></a>

## FDisplayClusterClusterSyncService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 45 · prototype

```
void FDisplayClusterClusterSyncService::StartInternal()
```

[Разбор связанной реализации](symbols-0800.md#sym-799635)

Комментарий исходника

```
Performs internal initialization during server start
```

<a id="sym-799660"></a>

## FDisplayClusterClusterSyncService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 48 · prototype

```
void FDisplayClusterClusterSyncService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799636)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799661"></a>

## FDisplayClusterClusterSyncService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 51 · prototype

```
void FDisplayClusterClusterSyncService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

[Разбор связанной реализации](symbols-0800.md#sym-799637)

Комментарий исходника

```
Callbck on barrier timeout
```

<a id="sym-799662"></a>

## FDisplayClusterClusterSyncService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 54 · prototype

```
void FDisplayClusterClusterSyncService::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0800.md#sym-799638)

Комментарий исходника

```
Non-virtual shutdown implementation
```

<a id="sym-799663"></a>

## FDisplayClusterClusterSyncService::OnStatesSync

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 59 · prototype

```
void FDisplayClusterClusterSyncService::OnStatesSync(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799639)

Комментарий исходника

```
Handles states synchronization. Generates and propagates data according to the propagation strategy.
```

<a id="sym-799664"></a>

## FDisplayClusterClusterSyncService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 65 · prototype

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterClusterSyncService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799642)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799665"></a>

## FDisplayClusterClusterSyncService::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 71 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0800.md#sym-799643)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-799666"></a>

## FDisplayClusterClusterSyncService::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 72 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0800.md#sym-799644)

<a id="sym-799667"></a>

## FDisplayClusterClusterSyncService::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 73 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0800.md#sym-799645)

<a id="sym-799668"></a>

## FDisplayClusterClusterSyncService::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 74 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0800.md#sym-799646)

<a id="sym-799669"></a>

## FDisplayClusterClusterSyncService::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 75 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799647)

<a id="sym-799670"></a>

## FDisplayClusterClusterSyncService::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 76 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson,ESPMode::ThreadSafe>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary,ESPMode::ThreadSafe>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0800.md#sym-799648)

<a id="sym-799671"></a>

## FDisplayClusterClusterSyncService::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799649)

<a id="sym-799672"></a>

## FDisplayClusterClusterSyncService::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/ClusterSync/DisplayClusterClusterSyncService.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterSyncService::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799650)

<a id="sym-799673"></a>

## FDisplayClusterService::FDisplayClusterService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 37 · function

```
FDisplayClusterService::FDisplayClusterService(const FString & Name)
```

AST · строки 37–40

```
38 Инициализирует — : FDisplayClusterServer(Name)
39 Пустое тело функции.
```

<a id="sym-799674"></a>

## FDisplayClusterService::ConvertThreadPriorityFromCvarValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 43 · function

```
EThreadPriority FDisplayClusterService::ConvertThreadPriorityFromCvarValue(int ThreadPriority)
```

AST · строки 43–66

```
45 Выбор ветви — switch (ThreadPriority)
47   Ветка 0
48     Возвращает EThreadPriority::TPri_Lowest
49   Ветка 1
50     Возвращает EThreadPriority::TPri_BelowNormal
51   Ветка 2
52     Возвращает EThreadPriority::TPri_SlightlyBelowNormal
53   Ветка 3
54     Возвращает EThreadPriority::TPri_Normal
55   Ветка 4
56     Возвращает EThreadPriority::TPri_AboveNormal
57   Ветка 5
58     Возвращает EThreadPriority::TPri_Highest
59   Ветка 6
60     Возвращает EThreadPriority::TPri_TimeCritical
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
65 Возвращает EThreadPriority::TPri_Normal
```

<a id="sym-799675"></a>

## FDisplayClusterService::GetThreadPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 68 · function

```
EThreadPriority FDisplayClusterService::GetThreadPriority()
```

AST · строки 68–71

```
70 Возвращает FDisplayClusterService::ConvertThreadPriorityFromCvarValue(CVarServiceThreadsPriority.GetValueOnAnyThread())
```

<a id="sym-799676"></a>

## FDisplayClusterService::SetSessionInfoCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 73 · function

```
void FDisplayClusterService::SetSessionInfoCache(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 73–85

```
75 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
79 Объявляет — FScopeLock Lock(&SessionInfoCacheCS);
80 Если (!SessionInfoCache.Contains(ThreadId))
82   Вызывает SessionInfoCache.Emplace(ThreadId, SessionInfo)
```

<a id="sym-799677"></a>

## FDisplayClusterService::GetSessionInfoCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 87 · function

```
const FDisplayClusterSessionInfo & FDisplayClusterService::GetSessionInfoCache() const
```

Границы Ctags · строки 87–101

```
89 Объявляет — static const FDisplayClusterSessionInfo DataNotAvailableDefaultResponse;
91 Объявляет — const FDisplayClusterSessionInfo* FoundData = nullptr;
93 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
96 Объявляет — FScopeLock Lock(&SessionInfoCacheCS);
97 Записывает в FoundData значение SessionInfoCache.Find(ThreadId)
100 Возвращает FoundData ? *FoundData : DataNotAvailableDefaultResponse
```

<a id="sym-799678"></a>

## FDisplayClusterService::ClearCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 103 · function

```
void FDisplayClusterService::ClearCache()
```

AST · строки 103–107

```
105 Объявляет — FScopeLock Lock(&SessionInfoCacheCS);
106 Вызывает SessionInfoCache.Reset()
```

<a id="sym-799679"></a>

## FDisplayClusterService::IsLocalRequest

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.cpp, строка 109 · function

```
bool FDisplayClusterService::IsLocalRequest() const
```

AST · строки 109–116

```
111 Объявляет — static const FString ThisNodeId = GDisplayCluster->GetClusterMgr()->GetNodeId();
114 Объявляет — const bool bLocalRequest = ThisNodeId.Equals(GetSessionInfoCache().NodeId.Get(FString()), ESearchCase::IgnoreCase);
115 Возвращает bLocalRequest
```

<a id="sym-799680"></a>

## FDisplayClusterService::FDisplayClusterService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 54 · prototype

```
FDisplayClusterService::FDisplayClusterService(const FString & Name)
```

[Разбор связанной реализации](symbols-0800.md#sym-799673)

<a id="sym-799681"></a>

## FDisplayClusterService::ConvertThreadPriorityFromCvarValue

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 59 · prototype

```
EThreadPriority FDisplayClusterService::ConvertThreadPriorityFromCvarValue(int ThreadPriority)
```

[Разбор связанной реализации](symbols-0800.md#sym-799674)

Комментарий исходника

```
A helper function to convert a cvar integer into the thread priority EThreadPriority enum value
```

<a id="sym-799682"></a>

## FDisplayClusterService::GetThreadPriority

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 62 · prototype

```
EThreadPriority FDisplayClusterService::GetThreadPriority()
```

[Разбор связанной реализации](symbols-0800.md#sym-799675)

Комментарий исходника

```
Returns thread priority that is currently set by the corresponding CVar
```

<a id="sym-799683"></a>

## FDisplayClusterService::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 67 · prototype

```
FDisplayClusterService::DECLARE_EVENT_OneParam(FDisplayClusterService,FNodeFailedEvent,const FDisplayClusterServiceFailureEvent &)
```

Явное объявление · строки 67–67

```
Объявляет событие. Аргументы объявления — (FDisplayClusterService,FNodeFailedEvent,const FDisplayClusterServiceFailureEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-799684"></a>

## FDisplayClusterService::OnNodeFailed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 68 · function

```
FNodeFailedEvent & FDisplayClusterService::OnNodeFailed()
```

Границы Ctags · строки 68–71

```
70 Возвращает NodeFailedEvent
```

<a id="sym-799685"></a>

## FDisplayClusterService::SetSessionInfoCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 76 · prototype

```
void FDisplayClusterService::SetSessionInfoCache(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799676)

Комментарий исходника

```
Cache session info data (calling thread) if needed for child service implementations
```

<a id="sym-799686"></a>

## FDisplayClusterService::GetSessionInfoCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 79 · prototype

```
const FDisplayClusterSessionInfo & FDisplayClusterService::GetSessionInfoCache() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799677)

Комментарий исходника

```
Returns session info of the calling thread
```

<a id="sym-799687"></a>

## FDisplayClusterService::ClearCache

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 82 · prototype

```
void FDisplayClusterService::ClearCache()
```

[Разбор связанной реализации](symbols-0800.md#sym-799678)

Комментарий исходника

```
Resets whole session info cache
```

<a id="sym-799688"></a>

## FDisplayClusterService::IsLocalRequest

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/DisplayClusterService.h, строка 85 · prototype

```
bool FDisplayClusterService::IsLocalRequest() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799679)

Комментарий исходника

```
Checks if an incoming request is local (was sent by this node)
```

<a id="sym-799689"></a>

## FDisplayClusterGenericBarrierClient::FDisplayClusterGenericBarrierClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 27 · function

```
FDisplayClusterGenericBarrierClient::FDisplayClusterGenericBarrierClient(const FName & InName)
```

AST · строки 27–30

```
28 Инициализирует — : FDisplayClusterClient(InName.ToString())
29 Пустое тело функции.
```

<a id="sym-799690"></a>

## FDisplayClusterGenericBarrierClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 36 · function

```
bool FDisplayClusterGenericBarrierClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 36–57

```
39 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
41   Возвращает false
45 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName );
52 Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
53 Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
56 Возвращает SendPacket(HelloMsg)
```

<a id="sym-799691"></a>

## FDisplayClusterGenericBarrierClient::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 63 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,EBarrierControlResult & Result)
```

AST · строки 63–100

```
65 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::CreateBarrier::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
71 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
72 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::CreateBarrier::ArgTimeout, Timeout)
75 Объявляет — TArray<uint8> NodeToSyncCallersData;
76 Объявляет — FMemoryWriter MemoryWriter(NodeToSyncCallersData);
77 Операция — MemoryWriter << const_cast<TMap<FString, TSet<FString>>&>(NodeToSyncCallers)
78 Вызывает Request->SetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::CreateBarrier::ArgCallers, NodeToSyncCallersData)
81 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
84 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::CreateBarrier)
85 Записывает в Response значение SendRecvPacket(Request)
88 Если (!Response)
90   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
91   Возвращает EDisplayClusterCommResult::NetworkError
95 Объявляет — FString CtrlResult;
96 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
97 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
99 Возвращает Response->GetCommResult()
```

<a id="sym-799692"></a>

## FDisplayClusterGenericBarrierClient::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 102 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::WaitUntilBarrierIsCreated(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 102–131

```
104 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::WaitUntilBarrierIsCreated::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
110 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
112 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::WaitUntilBarrierIsCreated)
116 Записывает в Response значение SendRecvPacket(Request)
119 Если (!Response)
121   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
122   Возвращает EDisplayClusterCommResult::NetworkError
126 Объявляет — FString CtrlResult;
127 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
128 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
130 Возвращает Response->GetCommResult()
```

<a id="sym-799693"></a>

## FDisplayClusterGenericBarrierClient::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 133 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::IsBarrierAvailable(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 133–162

```
135 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::IsBarrierAvailable::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
141 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
143 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::IsBarrierAvailable)
147 Записывает в Response значение SendRecvPacket(Request)
150 Если (!Response)
152   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
153   Возвращает EDisplayClusterCommResult::NetworkError
157 Объявляет — FString CtrlResult;
158 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
159 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
161 Возвращает Response->GetCommResult()
```

<a id="sym-799694"></a>

## FDisplayClusterGenericBarrierClient::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 164 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::ReleaseBarrier(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 164–193

```
166 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::ReleaseBarrier::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
172 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
174 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
177 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::ReleaseBarrier)
178 Записывает в Response значение SendRecvPacket(Request)
181 Если (!Response)
183   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
184   Возвращает EDisplayClusterCommResult::NetworkError
188 Объявляет — FString CtrlResult;
189 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
190 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
192 Возвращает Response->GetCommResult()
```

<a id="sym-799695"></a>

## FDisplayClusterGenericBarrierClient::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 195 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,EBarrierControlResult & Result)
```

AST · строки 195–225

```
197 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::SyncOnBarrier::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
203 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
204 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrier::ArgCallerId, CallerId)
206 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::SyncOnBarrier)
210 Записывает в Response значение SendRecvPacket(Request)
213 Если (!Response)
215   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
216   Возвращает EDisplayClusterCommResult::NetworkError
220 Объявляет — FString CtrlResult;
221 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
222 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
224 Возвращает Response->GetCommResult()
```

<a id="sym-799696"></a>

## FDisplayClusterGenericBarrierClient::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.cpp, строка 227 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,EBarrierControlResult & Result)
```

AST · строки 227–260

```
229 Объявляет — const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::Name, DisplayClusterGenericBarrierStrings::TypeRequest, DisplayClusterGenericBarrierStrings::ProtocolName);
235 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
236 Вызывает Request->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgCallerId, CallerId)
237 Вызывает Request->SetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgRequestData, RequestData)
239 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_GB::SyncOnBarrierWithData)
243 Записывает в Response значение SendRecvPacket(Request)
246 Если (!Response)
248   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
249   Возвращает EDisplayClusterCommResult::NetworkError
253 Вызывает Response->GetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgResponseData, OutResponseData)
255 Объявляет — FString CtrlResult;
256 Вызывает Response->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, CtrlResult)
257 Записывает в Result значение static_cast<EBarrierControlResult>(DisplayClusterTypesConverter::template FromString<uint8>(CtrlResult))
259 Возвращает Response->GetCommResult()
```

<a id="sym-799697"></a>

## FDisplayClusterGenericBarrierClient::FDisplayClusterGenericBarrierClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 22 · prototype

```
FDisplayClusterGenericBarrierClient::FDisplayClusterGenericBarrierClient(const FName & InName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799689)

<a id="sym-799698"></a>

## FDisplayClusterGenericBarrierClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 27 · prototype

```
bool FDisplayClusterGenericBarrierClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799690)

Комментарий исходника

```
~ Begin IDisplayClusterClient
```

<a id="sym-799699"></a>

## FDisplayClusterGenericBarrierClient::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 33 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799691)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-799700"></a>

## FDisplayClusterGenericBarrierClient::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 34 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::WaitUntilBarrierIsCreated(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799692)

<a id="sym-799701"></a>

## FDisplayClusterGenericBarrierClient::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 35 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::IsBarrierAvailable(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799693)

<a id="sym-799702"></a>

## FDisplayClusterGenericBarrierClient::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::ReleaseBarrier(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799694)

<a id="sym-799703"></a>

## FDisplayClusterGenericBarrierClient::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799695)

<a id="sym-799704"></a>

## FDisplayClusterGenericBarrierClient::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierClient.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierClient::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799696)

<a id="sym-799705"></a>

## FDisplayClusterGenericBarrierService::FDisplayClusterGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 21 · function

```
FDisplayClusterGenericBarrierService::FDisplayClusterGenericBarrierService(const FName & InInstanceName)
```

AST · строки 21–26

```
22 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
25 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterGenericBarrierService::ProcessSessionClosed)
```

<a id="sym-799706"></a>

## FDisplayClusterGenericBarrierService::~FDisplayClusterGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 28 · function

```
FDisplayClusterGenericBarrierService::~FDisplayClusterGenericBarrierService()
```

Передаёт управление ShutdownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ShutdownImpl()
```

<a id="sym-799707"></a>

## FDisplayClusterGenericBarrierService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 34 · function

```
void FDisplayClusterGenericBarrierService::Shutdown()
```

AST · строки 34–38

```
36 Вызывает ShutdownImpl()
37 Возвращает FDisplayClusterServer::Shutdown()
```

<a id="sym-799708"></a>

## FDisplayClusterGenericBarrierService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 40 · function

```
FString FDisplayClusterGenericBarrierService::GetProtocolName() const
```

AST · строки 40–43

```
42 Возвращает DisplayClusterGenericBarrierStrings::ProtocolName
```

<a id="sym-799709"></a>

## FDisplayClusterGenericBarrierService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 45 · function

```
void FDisplayClusterGenericBarrierService::KillSession(const FString & NodeId)
```

AST · строки 45–52

```
48 Вызывает UnregisterClusterNode(NodeId)
51 Вызывает FDisplayClusterServer::KillSession(NodeId)
```

<a id="sym-799710"></a>

## FDisplayClusterGenericBarrierService::GetBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 54 · function

```
TSharedPtr<IDisplayClusterBarrier> FDisplayClusterGenericBarrierService::GetBarrier(const FString & BarrierId)
```

AST · строки 54–59

```
56 Объявляет — FScopeLock Lock(&BarriersCS);
57 Объявляет — TSharedPtr<IDisplayClusterBarrier>* BarrierFound = Barriers.Find(BarrierId);
58 Возвращает BarrierFound ? *BarrierFound : nullptr
```

<a id="sym-799711"></a>

## FDisplayClusterGenericBarrierService::GetBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 61 · function

```
TSharedPtr<const FDisplayClusterGenericBarrierService::FBarrierInfo> FDisplayClusterGenericBarrierService::GetBarrierInfo(const FString & BarrierId) const
```

AST · строки 61–67

```
63 Объявляет — FScopeLock Lock(&BarriersInfoCS);
65 Объявляет — const TSharedRef<FBarrierInfo>* BarrierInfo = BarriersInfo.Find(BarrierId);
66 Возвращает BarrierInfo ? BarrierInfo->ToSharedPtr() : nullptr
```

<a id="sym-799712"></a>

## FDisplayClusterGenericBarrierService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 69 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterGenericBarrierService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 69–79

```
71 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
78 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketInternal, true>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799713"></a>

## FDisplayClusterGenericBarrierService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 85 · function

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterGenericBarrierService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 85–240

```
88 Если (!Request.IsValid())
90   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
91   Возвращает nullptr
95 Вызывает SetSessionInfoCache(SessionInfo)
97 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - Processing packet: %ls", *GetName(), *Request->ToLogString())
100 Если (!Request->GetProtocol().Equals(DisplayClusterGenericBarrierStrings::ProtocolName, ESearchCase::IgnoreCase) || !Request->GetType().Equals(DisplayClusterGenericBarrierStrings::TypeRequest, ESearchCase::IgnoreCase))
103   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Unsupported packet type: %ls", *GetName(), *Request->ToLogString())
104   Возвращает nullptr
108 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response = MakeShared<FDisplayClusterPacketInternal>(Request->GetName(), DisplayClusterGenericBarrierStrings::TypeResponse, Request->GetProtocol());
111 Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::SyncOnBarrier::Name, ESearchCase::IgnoreCase))
114   Объявляет — FString BarrierId;
115   Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
118   Объявляет — FString CallerId;
119   Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrier::ArgCallerId, CallerId)
122   Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
123   Объявляет — const EDisplayClusterCommResult Result = SyncOnBarrier(BarrierId, CallerId, CtrlResult);
126   Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
127   Вызывает Response->SetCommResult(Result)
129   Возвращает Response
131 Иначе
131   Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::Name, ESearchCase::IgnoreCase))
134     Объявляет — FString BarrierId;
135     Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
138     Объявляет — FString CallerId;
139     Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgCallerId, CallerId)
142     Объявляет — TArray<uint8> RequestData;
143     Вызывает Request->GetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgRequestData, RequestData)
146     Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
147     Объявляет — TArray<uint8> ResponseData;
148     Объявляет — const EDisplayClusterCommResult Result = SyncOnBarrierWithData(BarrierId, CallerId, RequestData, ResponseData, CtrlResult);
151     Вызывает Response->SetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::SyncOnBarrierWithData::ArgResponseData, ResponseData)
152     Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
153     Вызывает Response->SetCommResult(Result)
155     Возвращает Response
157   Иначе
157     Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::CreateBarrier::Name, ESearchCase::IgnoreCase))
160       Объявляет — FString BarrierId;
161       Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
164       Объявляет — uint32 Timeout = 0;
165       Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::CreateBarrier::ArgTimeout, Timeout)
168       Объявляет — TMap<FString, TSet<FString>> NodeToSyncCallers;
170       Объявляет — TArray<uint8> NodeToSyncCallersData;
171       Вызывает Request->GetBinArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::CreateBarrier::ArgCallers, NodeToSyncCallersData)
173       Объявляет — FMemoryReader MemoryReader(NodeToSyncCallersData);
174       Операция — MemoryReader << NodeToSyncCallers
178       Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
179       Объявляет — const EDisplayClusterCommResult Result = CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, CtrlResult);
182       Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
183       Вызывает Response->SetCommResult(Result)
185       Возвращает Response
187     Иначе
187       Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::WaitUntilBarrierIsCreated::Name, ESearchCase::IgnoreCase))
190         Объявляет — FString BarrierId;
191         Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
194         Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
195         Объявляет — const EDisplayClusterCommResult Result = WaitUntilBarrierIsCreated(BarrierId, CtrlResult);
198         Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
199         Вызывает Response->SetCommResult(Result)
201         Возвращает Response
203       Иначе
203         Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::ReleaseBarrier::Name, ESearchCase::IgnoreCase))
206           Объявляет — FString BarrierId;
207           Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
210           Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
211           Объявляет — const EDisplayClusterCommResult Result = ReleaseBarrier(BarrierId, CtrlResult);
214           Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
215           Вызывает Response->SetCommResult(Result)
217           Возвращает Response
219         Иначе
219           Если (Request->GetName().Equals(DisplayClusterGenericBarrierStrings::IsBarrierAvailable::Name, ESearchCase::IgnoreCase))
222             Объявляет — FString BarrierId;
223             Вызывает Request->GetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgBarrierId, BarrierId)
226             Объявляет — EBarrierControlResult CtrlResult = EBarrierControlResult::UnknownError;
227             Объявляет — const EDisplayClusterCommResult Result = IsBarrierAvailable(BarrierId, CtrlResult);
230             Вызывает Response->SetTextArg(DisplayClusterGenericBarrierStrings::ArgumentsDefaultCategory, DisplayClusterGenericBarrierStrings::ArgResult, DisplayClusterTypesConverter::template ToString((uint8)CtrlResult))
231             Вызывает Response->SetCommResult(Result)
233             Возвращает Response
237 Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - No dispatcher found for packet '%ls'", *GetName(), *Request->GetName())
239 Возвращает nullptr
```

<a id="sym-799714"></a>

## FDisplayClusterGenericBarrierService::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 246 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,EBarrierControlResult & Result)
```

AST · строки 246–300

```
248 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::CreateBarrier)
251 Если (BarrierId.IsEmpty() || NodeToSyncCallers.Num() < 1 || Timeout == 0)
253   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - CreateBarrier - invalid request data", *GetName())
254   Возвращает EDisplayClusterCommResult::WrongRequestData
258 Объявляет — FScopeLock Lock(&BarriersCS);
261 Если (Barriers.Contains(BarrierId))
263   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - CreateBarrier - Barrier '%ls' already exists", *GetName(), *BarrierId)
264   Записывает в Result значение EBarrierControlResult::AlreadyExists
265   Возвращает EDisplayClusterCommResult::Ok
269 Объявляет — TSet<FString> AllSyncCallers;
270 Перебор — for (const TPair<FString, TSet<FString>>& PerNodeCallers : NodeToSyncCallers)
272   Вызывает AllSyncCallers.Append(PerNodeCallers.Value)
276 Объявляет — TSharedPtr<IDisplayClusterBarrier, ESPMode::ThreadSafe> NewBarrier(FDisplayClusterBarrierFactory::CreateBarrier(BarrierId, AllSyncCallers, Timeout));
277 Вызывает checkSlow(NewBarrier)
280 Вызывает InitializeBarrierInfo(BarrierId, NodeToSyncCallers)
283 Вызывает NewBarrier->Activate()
286 Вызывает Barriers.Emplace(BarrierId, MoveTemp(NewBarrier))
289 Если (FEvent** BarrierCreatedEvent = BarrierCreationEvents.Find(BarrierId))
291   Вызывает (*BarrierCreatedEvent)->Trigger()
294 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - CreateBarrier - Barrier '%ls' created successfully", *GetName(), *BarrierId)
296 Записывает в Result значение EBarrierControlResult::CreatedSuccessfully
299 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799715"></a>

## FDisplayClusterGenericBarrierService::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 302 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::WaitUntilBarrierIsCreated(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 302–356

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::WaitUntilBarrierIsCreated)
307 Если (BarrierId.IsEmpty())
309   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - WaitUntilBarrierIsCreated - invalid request data", *GetName())
310   Возвращает EDisplayClusterCommResult::WrongRequestData
313 Объявляет — FEvent** BarrierAvailableEvent = nullptr;
316 Объявляет — FScopeLock Lock(&BarriersCS);
319 Если (Barriers.Contains(BarrierId))
321   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - WaitUntilBarrierIsCreated - Barrier '%ls' already exists", *GetName(), *BarrierId)
322   Записывает в Result значение EBarrierControlResult::AlreadyExists
323   Возвращает EDisplayClusterCommResult::Ok
326 Иначе
328   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - WaitUntilBarrierIsCreated - Barrier '%ls' not found. Waiting until it's created.", *GetName(), *BarrierId)
331   Записывает в BarrierAvailableEvent значение BarrierCreationEvents.Find(BarrierId)
332   Если (!BarrierAvailableEvent)
335     Записывает в BarrierAvailableEvent значение &BarrierCreationEvents.Emplace(BarrierId, FPlatformProcess::GetSynchEventFromPool(true))
343 Если (!BarrierAvailableEvent)
345   Записывает в Result значение EBarrierControlResult::UnknownError
346   Возвращает EDisplayClusterCommResult::InternalError
350 Вызывает (*BarrierAvailableEvent)->Wait()
352 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - WaitUntilBarrierIsCreated - Barrier '%ls' already exists", *GetName(), *BarrierId)
354 Записывает в Result значение EBarrierControlResult::AlreadyExists
355 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799716"></a>

## FDisplayClusterGenericBarrierService::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 358 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::IsBarrierAvailable(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 358–376

```
360 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::IsBarrierAvailable)
363 Если (BarrierId.IsEmpty())
365   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - IsBarrierAvailable - invalid request data", *GetName())
366   Возвращает EDisplayClusterCommResult::WrongRequestData
370 Объявляет — FScopeLock Lock(&BarriersCS);
371 Записывает в Result значение (Barriers.Contains(BarrierId) ? EBarrierControlResult::AlreadyExists : EBarrierControlResult::NotFound)
372 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - IsBarrierAvailable - Barrier '%ls' is %ls", *GetName(), *BarrierId, Barriers.Contains(BarrierId) ? TEXT("available") : TEXT("not available"))
375 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799717"></a>

## FDisplayClusterGenericBarrierService::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 378 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::ReleaseBarrier(const FString & BarrierId,EBarrierControlResult & Result)
```

AST · строки 378–424

```
380 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::ReleaseBarrier)
383 Если (BarrierId.IsEmpty())
385   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - ReleaseBarrier - invalid request data", *GetName())
386   Возвращает EDisplayClusterCommResult::WrongRequestData
390 Объявляет — FScopeLock Lock(&BarriersCS);
392 Если (TSharedPtr<IDisplayClusterBarrier, ESPMode::ThreadSafe>* Barrier = Barriers.Find(BarrierId))
396   Вызывает (*Barrier)->Deactivate()
399   Вызывает Barriers.Remove(BarrierId)
402   Если (FEvent** BarrierCreatedEvent = BarrierCreationEvents.Find(BarrierId))
404     Вызывает FPlatformProcess::ReturnSynchEventToPool(*BarrierCreatedEvent)
405     Вызывает BarrierCreationEvents.Remove(BarrierId)
409   Вызывает ReleaseBarrierInfo(BarrierId)
411   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - ReleaseBarrier - Barrier '%ls' has been released", *GetName(), *BarrierId)
413   Записывает в Result значение EBarrierControlResult::ReleasedSuccessfully
415 Иначе
418   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - ReleaseBarrier - Barrier '%ls' not found", *GetName(), *BarrierId)
419   Записывает в Result значение EBarrierControlResult::NotFound
423 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799718"></a>

## FDisplayClusterGenericBarrierService::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 426 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,EBarrierControlResult & Result)
```

AST · строки 426–468

```
428 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::SyncOnBarrier)
431 Если (BarrierId.IsEmpty() || CallerId.IsEmpty())
433   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - SyncOnBarrier - invalid request data", *GetName())
434   Записывает в Result значение EBarrierControlResult::UnknownError
435   Возвращает EDisplayClusterCommResult::WrongRequestData
438 Объявляет — TSharedPtr<IDisplayClusterBarrier, ESPMode::ThreadSafe>* Barrier = nullptr;
441 Объявляет — FScopeLock Lock(&BarriersCS);
445 Записывает в Barrier значение Barriers.Find(BarrierId)
449 Если (!Barrier)
452   Записывает в Result значение EBarrierControlResult::NotFound
453   Возвращает EDisplayClusterCommResult::WrongRequestData
455 Иначе
455   Если (!(*Barrier)->IsActivated())
457     Записывает в Result значение EBarrierControlResult::UnknownError
458     Возвращает EDisplayClusterCommResult::NotAllowed
462 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, VeryVerbose, "%ls - SyncOnBarrier - Barrier '%ls' wait start", *GetName(), *BarrierId)
463 Вызывает (*Barrier)->Wait(CallerId)
464 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, VeryVerbose, "%ls - SyncOnBarrier - Barrier '%ls' wait end", *GetName(), *BarrierId)
466 Записывает в Result значение EBarrierControlResult::SynchronizedSuccessfully
467 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799719"></a>

## FDisplayClusterGenericBarrierService::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 470 · function

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,EBarrierControlResult & Result)
```

AST · строки 470–514

```
472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_GB::SyncOnBarrierWithData)
475 Если (BarrierId.IsEmpty() || CallerId.IsEmpty())
477   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Warning, "%ls - SyncOnBarrier - invalid request data", *GetName())
478   Записывает в Result значение EBarrierControlResult::UnknownError
479   Возвращает EDisplayClusterCommResult::WrongRequestData
482 Объявляет — TSharedPtr<IDisplayClusterBarrier, ESPMode::ThreadSafe>* Barrier = nullptr;
485 Объявляет — FScopeLock Lock(&BarriersCS);
489 Записывает в Barrier значение Barriers.Find(BarrierId)
493 Если (!Barrier)
496   Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - SyncOnBarrierWithData - Barrier '%ls' not found", *GetName(), *BarrierId)
497   Записывает в Result значение EBarrierControlResult::NotFound
498   Возвращает EDisplayClusterCommResult::WrongRequestData
500 Иначе
500   Если (!(*Barrier)->IsActivated())
502     Вызывает UE_LOGF(LogDisplayClusterBarrierGP, Verbose, "%ls - SyncOnBarrierWithData - Barrier '%ls' is not active", *GetName(), *BarrierId)
503     Записывает в Result значение EBarrierControlResult::UnknownError
504     Возвращает EDisplayClusterCommResult::NotAllowed
508 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, VeryVerbose, "%ls - SyncOnBarrierWithData - Barrier '%ls' wait start", *GetName(), *BarrierId)
509 Вызывает (*Barrier)->WaitWithData(CallerId, RequestData, OutResponseData)
510 Вызывает UE_LOGF(LogDisplayClusterBarrierGP, VeryVerbose, "%ls - SyncOnBarrierWithData - Barrier '%ls' wait end", *GetName(), *BarrierId)
512 Записывает в Result значение EBarrierControlResult::SynchronizedSuccessfully
513 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799720"></a>

## FDisplayClusterGenericBarrierService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 516 · function

```
void FDisplayClusterGenericBarrierService::ShutdownImpl()
```

AST · строки 516–538

```
519 Объявляет — FScopeLock Lock(&BarriersCS);
522 Перебор — for (TPair<FString, TSharedPtr<IDisplayClusterBarrier>>& Barrier : Barriers)
524   Вызывает Barrier.Value->Deactivate()
528 Перебор — for (TPair<FString, FEvent*>& EventIt : BarrierCreationEvents)
530   Вызывает EventIt.Value->Trigger()
531   Вызывает FPlatformProcess::ReturnSynchEventToPool(EventIt.Value)
534 Вызывает BarrierCreationEvents.Empty()
537 Вызывает OnSessionClosed().RemoveAll(this)
```

<a id="sym-799721"></a>

## FDisplayClusterGenericBarrierService::InitializeBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 540 · function

```
void FDisplayClusterGenericBarrierService::InitializeBarrierInfo(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers)
```

AST · строки 540–563

```
542 Объявляет — FScopeLock Lock(&BarriersInfoCS);
544 Если (BarriersInfo.Contains(BarrierId))
546   Завершает вызов без значения
550 Объявляет — TSharedRef<FBarrierInfo> NewBarrierInfo = BarriersInfo.Emplace(BarrierId, MakeShared<FBarrierInfo>());
553 Записывает в NewBarrierInfo->NodeToThreadsMapping значение NodeToSyncCallers
556 Перебор — for (const TPair<FString, TSet<FString>>& NodeMapping : NodeToSyncCallers)
558   Перебор — for (const FString& SyncCaller : NodeMapping.Value)
560     Вызывает NewBarrierInfo->ThreadToNodeMapping.Emplace(SyncCaller, NodeMapping.Key)
```

<a id="sym-799722"></a>

## FDisplayClusterGenericBarrierService::ReleaseBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 565 · function

```
void FDisplayClusterGenericBarrierService::ReleaseBarrierInfo(const FString & BarrierId)
```

AST · строки 565–569

```
567 Объявляет — FScopeLock LockInfo(&BarriersInfoCS);
568 Вызывает BarriersInfo.Remove(BarrierId)
```

<a id="sym-799723"></a>

## FDisplayClusterGenericBarrierService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 571 · function

```
void FDisplayClusterGenericBarrierService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 571–582

```
573 Если (!SessionInfo.IsTerminatedByServer())
576   Если (SessionInfo.NodeId.IsSet())
578     Объявляет — const FString NodeId = SessionInfo.NodeId.Get(FString());
579     Вызывает UnregisterClusterNode(NodeId)
```

<a id="sym-799724"></a>

## FDisplayClusterGenericBarrierService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.cpp, строка 584 · function

```
void FDisplayClusterGenericBarrierService::UnregisterClusterNode(const FString & NodeId)
```

AST · строки 584–605

```
586 Объявляет — FScopeLock Lock(&BarriersCS);
589 Перебор — for (TPair<FString, TSharedPtr<IDisplayClusterBarrier>>& Barrier : Barriers)
592   Если (const TSharedPtr<const FBarrierInfo> BarrierInfo = GetBarrierInfo(Barrier.Key))
595     Если (const TSet<FString>* const CallersAssociatedWithNode = BarrierInfo->NodeToThreadsMapping.Find(NodeId))
598       Перебор — for (const FString& CallerId : *CallersAssociatedWithNode)
600         Вызывает Barrier.Value->UnregisterSyncCaller(CallerId)
```

<a id="sym-799725"></a>

## FDisplayClusterGenericBarrierService::FDisplayClusterGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 39 · prototype

```
FDisplayClusterGenericBarrierService::FDisplayClusterGenericBarrierService(const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799705)

<a id="sym-799726"></a>

## FDisplayClusterGenericBarrierService::~FDisplayClusterGenericBarrierService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 41 · prototype

```
FDisplayClusterGenericBarrierService::~FDisplayClusterGenericBarrierService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799706)

<a id="sym-799727"></a>

## FDisplayClusterGenericBarrierService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 46 · prototype

```
void FDisplayClusterGenericBarrierService::Shutdown()
```

[Разбор связанной реализации](symbols-0800.md#sym-799707)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799728"></a>

## FDisplayClusterGenericBarrierService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 47 · prototype

```
FString FDisplayClusterGenericBarrierService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799708)

<a id="sym-799729"></a>

## FDisplayClusterGenericBarrierService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 48 · prototype

```
void FDisplayClusterGenericBarrierService::KillSession(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799709)

<a id="sym-799730"></a>

## FDisplayClusterGenericBarrierService::GetBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 54 · prototype

```
TSharedPtr<IDisplayClusterBarrier> FDisplayClusterGenericBarrierService::GetBarrier(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799710)

Комментарий исходника

```
Returns barrier by ID
```

<a id="sym-799731"></a>

## FDisplayClusterGenericBarrierService::GetBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 57 · prototype

```
TSharedPtr<const FBarrierInfo> FDisplayClusterGenericBarrierService::GetBarrierInfo(const FString & BarrierId) const
```

Комментарий исходника

```
Returns barrier information
```

<a id="sym-799732"></a>

## FDisplayClusterGenericBarrierService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 62 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterGenericBarrierService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799712)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799733"></a>

## FDisplayClusterGenericBarrierService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 67 · prototype

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterGenericBarrierService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799713)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799734"></a>

## FDisplayClusterGenericBarrierService::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 73 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799714)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-799735"></a>

## FDisplayClusterGenericBarrierService::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 74 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::WaitUntilBarrierIsCreated(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799715)

<a id="sym-799736"></a>

## FDisplayClusterGenericBarrierService::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 75 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::IsBarrierAvailable(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799716)

<a id="sym-799737"></a>

## FDisplayClusterGenericBarrierService::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 76 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::ReleaseBarrier(const FString & BarrierId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799717)

<a id="sym-799738"></a>

## FDisplayClusterGenericBarrierService::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799718)

<a id="sym-799739"></a>

## FDisplayClusterGenericBarrierService::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterGenericBarrierService::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0800.md#sym-799719)

<a id="sym-799740"></a>

## FDisplayClusterGenericBarrierService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 84 · prototype

```
void FDisplayClusterGenericBarrierService::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0800.md#sym-799720)

Комментарий исходника

```
Non-virtual shutdown implementation
```

<a id="sym-799741"></a>

## FDisplayClusterGenericBarrierService::InitializeBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 87 · prototype

```
void FDisplayClusterGenericBarrierService::InitializeBarrierInfo(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers)
```

[Разбор связанной реализации](symbols-0800.md#sym-799721)

Комментарий исходника

```
An auxiliary function that is responsible for barrier information slot initialization
```

<a id="sym-799742"></a>

## FDisplayClusterGenericBarrierService::ReleaseBarrierInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 90 · prototype

```
void FDisplayClusterGenericBarrierService::ReleaseBarrierInfo(const FString & BarrierId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799722)

Комментарий исходника

```
An auxiliary function that is responsible for barrier information cleanup
```

<a id="sym-799743"></a>

## FDisplayClusterGenericBarrierService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 93 · prototype

```
void FDisplayClusterGenericBarrierService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799723)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799744"></a>

## FDisplayClusterGenericBarrierService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/GenericBarrier/DisplayClusterGenericBarrierService.h, строка 96 · prototype

```
void FDisplayClusterGenericBarrierService::UnregisterClusterNode(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799724)

Комментарий исходника

```
Unbinds specific cluster node and all its sync callers from all GP barriers
```

<a id="sym-799745"></a>

## FDisplayClusterInternalCommClient::FDisplayClusterInternalCommClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.cpp, строка 24 · function

```
FDisplayClusterInternalCommClient::FDisplayClusterInternalCommClient(const FName & InName)
```

AST · строки 24–27

```
25 Инициализирует — : FDisplayClusterClient(InName.ToString())
26 Пустое тело функции.
```

<a id="sym-799746"></a>

## FDisplayClusterInternalCommClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.cpp, строка 33 · function

```
bool FDisplayClusterInternalCommClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 33–54

```
36 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
38   Возвращает false
42 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterInternalCommStrings::ProtocolName );
49 Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
50 Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
53 Возвращает SendPacket(HelloMsg)
```

<a id="sym-799747"></a>

## FDisplayClusterInternalCommClient::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.cpp, строка 60 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 60–115

```
62 Объявляет — static TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterInternalCommStrings::GatherServicesHostingInfo::Name, DisplayClusterInternalCommStrings::TypeRequest, DisplayClusterInternalCommStrings::ProtocolName);
69 Объявляет — TArray<uint8> RequestData;
70 Объявляет — FMemoryWriter MemoryWriter(RequestData);
71 Операция — MemoryWriter << const_cast<FNodeServicesHostingInfo&>(ThisNodeInfo)
72 Вызывает Request->SetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::GatherServicesHostingInfo::ArgNodeHostingInfo, RequestData)
75 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_IC::GatherServicesHostingInfo)
79 Записывает в Response значение SendRecvPacket(Request)
82 Если (!Response)
84   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
85   Возвращает EDisplayClusterCommResult::NetworkError
90 Объявляет — TArray<uint8> ResponseData;
91 Если (!Response->GetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::GatherServicesHostingInfo::ArgClusterHostingInfo, ResponseData))
93   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Couldn't extract parameter: %ls", *DisplayClusterInternalCommStrings::GatherServicesHostingInfo::ArgClusterHostingInfo)
94   Возвращает EDisplayClusterCommResult::WrongResponseData
97 Вызывает OutHostingInfo.ClusterHostingInfo.Empty()
99 Объявляет — FMemoryReader MemoryReader(ResponseData);
101 Объявляет — int32 ItemsNum = 0;
102 Операция — MemoryReader << ItemsNum
104 Цикл — for (int32 Idx = 0; Idx < ItemsNum; ++Idx)
106   Объявляет — FString NodeId;
107   Операция — MemoryReader << NodeId
109   Объявляет — FNodeServicesHostingInfo& HostingInfo = OutHostingInfo.ClusterHostingInfo.Emplace(*NodeId);
110   Вызывает MemoryReader.Serialize(&HostingInfo, sizeof(FNodeServicesHostingInfo))
114 Возвращает Response->GetCommResult()
```

<a id="sym-799748"></a>

## FDisplayClusterInternalCommClient::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.cpp, строка 117 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 117–147

```
119 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterInternalCommStrings::PostFailureNegotiate::Name, DisplayClusterInternalCommStrings::TypeRequest, DisplayClusterInternalCommStrings::ProtocolName);
126 Вызывает Request->SetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::PostFailureNegotiate::ArgSyncStateData, InOutRecoveryData)
129 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_IC::PostFailureNegotiate)
133 Записывает в Response значение SendRecvPacket(Request)
136 Если (!Response)
138   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
139   Возвращает EDisplayClusterCommResult::NetworkError
143 Вызывает InOutRecoveryData.Reset()
144 Вызывает Response->GetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::PostFailureNegotiate::ArgRecoveryData, InOutRecoveryData)
146 Возвращает Response->GetCommResult()
```

<a id="sym-799749"></a>

## FDisplayClusterInternalCommClient::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.cpp, строка 149 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 149–182

```
151 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterInternalCommStrings::RequestNodeDrop::Name, DisplayClusterInternalCommStrings::TypeRequest, DisplayClusterInternalCommStrings::ProtocolName);
158 Вызывает Request->SetTextArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::RequestNodeDrop::ArgNodeId, NodeId)
163 Объявляет — TArray<uint8> ParamDropReason;
164 Вызывает ParamDropReason.Add(static_cast<uint8>(DropReason))
165 Вызывает Request->SetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::RequestNodeDrop::ArgDropReason, ParamDropReason)
168 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
171 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_IC::RequestNodeDrop)
172 Записывает в Response значение SendRecvPacket(Request)
175 Если (!Response)
177   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
178   Возвращает EDisplayClusterCommResult::NetworkError
181 Возвращает Response->GetCommResult()
```

<a id="sym-799750"></a>

## FDisplayClusterInternalCommClient::FDisplayClusterInternalCommClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.h, строка 19 · prototype

```
FDisplayClusterInternalCommClient::FDisplayClusterInternalCommClient(const FName & InName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799745)

<a id="sym-799751"></a>

## FDisplayClusterInternalCommClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.h, строка 24 · prototype

```
bool FDisplayClusterInternalCommClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799746)

Комментарий исходника

```
~Begin IDisplayClusterClient
```

<a id="sym-799752"></a>

## FDisplayClusterInternalCommClient::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.h, строка 30 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799747)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-799753"></a>

## FDisplayClusterInternalCommClient::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.h, строка 31 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799748)

<a id="sym-799754"></a>

## FDisplayClusterInternalCommClient::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommClient.h, строка 32 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommClient::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799749)

<a id="sym-799755"></a>

## FDisplayClusterInternalCommService::FDisplayClusterInternalCommService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 33 · function

```
FDisplayClusterInternalCommService::FDisplayClusterInternalCommService(const FName & InInstanceName)
```

AST · строки 33–65

```
34 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
36 Объявляет — IDisplayCluster& DCAPI = IDisplayCluster::Get();
39 Объявляет — TSet<FString> NodeIds;
40 Если (const IDisplayClusterClusterManager* const ClusterMgr = DCAPI.GetClusterMgr())
42   Вызывает ClusterMgr->GetNodeIds(NodeIds)
46 Объявляет — UDisplayClusterConfigurationData* ConfigData = nullptr;
47 Если (const IDisplayClusterConfigManager* const ConfigMgr = DCAPI.GetConfigMgr())
49   Записывает в ConfigData значение ConfigMgr->GetConfig()
53 Объявляет — const uint32 HostingInfoSyncBarrierTimeout = ConfigData ? ConfigData->Cluster->Network.GameStartBarrierTimeout : TNumericLimits<uint32>::Max();
54 Записывает в HostingInfoSyncBarrier значение MakeShareable(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("IC_NetInfoSync_Barrier"), NodeIds, HostingInfoSyncBarrierTimeout))
55 Вызывает HostingInfoSyncBarrier->OnBarrierTimeout().AddRaw(this, &FDisplayClusterInternalCommService::ProcessBarrierTimeout)
56 Вызывает HostingInfoSyncBarrier->GetPreSyncEndDelegate().BindRaw(this, &FDisplayClusterInternalCommService::OnHostingInfoSynchronization)
59 Объявляет — const uint32 PostFailureNegotiationBarrierTimeout = ConfigData ? ConfigData->Cluster->Network.FrameStartBarrierTimeout : 5000;
60 Записывает в PostFailureNegotiationBarrier значение MakeShareable(FDisplayClusterBarrierFactory::CreateBarrier(TEXT("IC_PostFailSync_Barrier"), NodeIds, PostFailureNegotiationBarrierTimeout))
61 Вызывает PostFailureNegotiationBarrier->OnBarrierTimeout().AddRaw(this, &FDisplayClusterInternalCommService::ProcessBarrierTimeout)
64 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterInternalCommService::ProcessSessionClosed)
```

<a id="sym-799756"></a>

## FDisplayClusterInternalCommService::~FDisplayClusterInternalCommService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 67 · function

```
FDisplayClusterInternalCommService::~FDisplayClusterInternalCommService()
```

AST · строки 67–78

```
70 Вызывает PostFailureNegotiationBarrier->OnBarrierTimeout().RemoveAll(this)
71 Вызывает HostingInfoSyncBarrier->OnBarrierTimeout().RemoveAll(this)
72 Вызывает HostingInfoSyncBarrier->GetPreSyncEndDelegate().Unbind()
75 Вызывает OnSessionClosed().RemoveAll(this)
77 Вызывает ShutdownImpl()
```

<a id="sym-799757"></a>

## FDisplayClusterInternalCommService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 81 · function

```
bool FDisplayClusterInternalCommService::Start(const FString & Address,const uint16 Port)
```

AST · строки 81–87

```
84 Вызывает StartInternal()
86 Возвращает FDisplayClusterServer::Start(Address, Port)
```

<a id="sym-799758"></a>

## FDisplayClusterInternalCommService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 89 · function

```
bool FDisplayClusterInternalCommService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

AST · строки 89–95

```
92 Вызывает StartInternal()
94 Возвращает FDisplayClusterServer::Start(ExternalListener)
```

<a id="sym-799759"></a>

## FDisplayClusterInternalCommService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 97 · function

```
void FDisplayClusterInternalCommService::Shutdown()
```

AST · строки 97–103

```
100 Вызывает ShutdownImpl()
102 Возвращает FDisplayClusterServer::Shutdown()
```

<a id="sym-799760"></a>

## FDisplayClusterInternalCommService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 105 · function

```
FString FDisplayClusterInternalCommService::GetProtocolName() const
```

AST · строки 105–108

```
107 Возвращает DisplayClusterInternalCommStrings::ProtocolName
```

<a id="sym-799761"></a>

## FDisplayClusterInternalCommService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 110 · function

```
void FDisplayClusterInternalCommService::KillSession(const FString & NodeId)
```

AST · строки 110–117

```
113 Вызывает UnregisterClusterNode(NodeId)
116 Вызывает FDisplayClusterServer::KillSession(NodeId)
```

<a id="sym-799762"></a>

## FDisplayClusterInternalCommService::GetPostFailureNegotiationBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 119 · function

```
TSharedPtr<IDisplayClusterBarrier> FDisplayClusterInternalCommService::GetPostFailureNegotiationBarrier()
```

AST · строки 119–122

```
121 Возвращает PostFailureNegotiationBarrier
```

<a id="sym-799763"></a>

## FDisplayClusterInternalCommService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 124 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterInternalCommService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 124–134

```
126 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
133 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketInternal, true>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799764"></a>

## FDisplayClusterInternalCommService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 136 · function

```
void FDisplayClusterInternalCommService::StartInternal()
```

AST · строки 136–141

```
139 Вызывает PostFailureNegotiationBarrier->Activate()
140 Вызывает HostingInfoSyncBarrier->Activate()
```

<a id="sym-799765"></a>

## FDisplayClusterInternalCommService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 143 · function

```
void FDisplayClusterInternalCommService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 143–164

```
145 Если (!SessionInfo.IsTerminatedByServer())
147   Если (SessionInfo.NodeId.IsSet())
150     Объявляет — const FString NodeId = SessionInfo.NodeId.Get(FString());
153     Вызывает UnregisterClusterNode(NodeId)
156     Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
157     Записывает в EventInfo.NodeFailed значение SessionInfo.NodeId
158     Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::ConnectionLost
161     Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799766"></a>

## FDisplayClusterInternalCommService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 166 · function

```
void FDisplayClusterInternalCommService::UnregisterClusterNode(const FString & NodeId)
```

AST · строки 166–170

```
168 Вызывает PostFailureNegotiationBarrier->UnregisterSyncCaller(NodeId)
169 Вызывает HostingInfoSyncBarrier->UnregisterSyncCaller(NodeId)
```

<a id="sym-799767"></a>

## FDisplayClusterInternalCommService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 172 · function

```
void FDisplayClusterInternalCommService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

AST · строки 172–190

```
175 Перебор — for (const FString& NodeId : NodesTimedOut)
177   Вызывает UnregisterClusterNode(NodeId)
181 Перебор — for (const FString& NodeId : NodesTimedOut)
184   Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
185   Записывает в EventInfo.NodeFailed значение NodeId
186   Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::BarrierTimeOut
188   Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799768"></a>

## FDisplayClusterInternalCommService::OnHostingInfoSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 192 · function

```
void FDisplayClusterInternalCommService::OnHostingInfoSynchronization(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

AST · строки 192–215

```
194 Объявляет — TArray<uint8> ResponseData;
195 Объявляет — FMemoryWriter MemoryWriter(ResponseData);
198 Объявляет — int32 NodesNum = SyncData.RequestData.Num();
199 Операция — MemoryWriter << NodesNum
202 Перебор — for (TPair<FString, TArray<uint8>>& Request : const_cast<TMap<FString, TArray<uint8>>&>(SyncData.RequestData))
204   Операция — MemoryWriter << Request.Key
205   Вызывает MemoryWriter.Serialize(Request.Value.GetData(), Request.Value.Num())
207   Вызывает SyncData.ResponseData.Emplace(Request.Key)
211 Перебор — for (TPair<FString, TArray<uint8>>& NodeResponse : SyncData.ResponseData)
213   Записывает в NodeResponse.Value значение ResponseData
```

<a id="sym-799769"></a>

## FDisplayClusterInternalCommService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 217 · function

```
void FDisplayClusterInternalCommService::ShutdownImpl()
```

AST · строки 217–230

```
221 Если (PostFailureNegotiationBarrier)
223   Вызывает PostFailureNegotiationBarrier->Deactivate()
226 Если (HostingInfoSyncBarrier)
228   Вызывает HostingInfoSyncBarrier->Deactivate()
```

<a id="sym-799770"></a>

## FDisplayClusterInternalCommService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 236 · function

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterInternalCommService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 236–310

```
239 Если (!Request.IsValid())
241   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
242   Возвращает nullptr
246 Вызывает SetSessionInfoCache(SessionInfo)
248 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - Processing packet: %ls", *GetName(), *Request->ToLogString())
251 Если (!Request->GetProtocol().Equals(DisplayClusterInternalCommStrings::ProtocolName, ESearchCase::IgnoreCase) || !Request->GetType().Equals(DisplayClusterInternalCommStrings::TypeRequest, ESearchCase::IgnoreCase))
254   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Unsupported packet type: %ls", *GetName(), *Request->ToLogString())
255   Возвращает nullptr
259 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response = MakeShared<FDisplayClusterPacketInternal>(Request->GetName(), DisplayClusterInternalCommStrings::TypeResponse, Request->GetProtocol());
262 Объявляет — const FString& ReqName = Request->GetName();
263 Если (ReqName.Equals(DisplayClusterInternalCommStrings::RequestNodeDrop::Name, ESearchCase::IgnoreCase))
265   Объявляет — FString ParamNodeId;
266   Объявляет — uint8 ParamDropReason = 0;
267   Объявляет — TArray<uint8> ParamDropReasonBin;
269   Вызывает Request->GetTextArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::RequestNodeDrop::ArgNodeId, ParamNodeId)
270   Вызывает Request->GetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::RequestNodeDrop::ArgDropReason, ParamDropReasonBin)
272   Вызывает checkSlow(ParamDropReasonBin.Num() == 1)
273   Записывает в ParamDropReason значение ParamDropReasonBin[0]
275   Объявляет — const EDisplayClusterCommResult CommResult = RequestNodeDrop(ParamNodeId, ParamDropReason);
276   Вызывает Response->SetCommResult(CommResult)
278   Возвращает Response
280 Иначе
280   Если (ReqName.Equals(DisplayClusterInternalCommStrings::PostFailureNegotiate::Name, ESearchCase::IgnoreCase))
282     Объявляет — TArray<uint8> InOutRecoveryData;
283     Вызывает Request->GetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::PostFailureNegotiate::ArgSyncStateData, InOutRecoveryData)
285     Объявляет — const EDisplayClusterCommResult CommResult = PostFailureNegotiate(InOutRecoveryData);
287     Вызывает Response->SetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::PostFailureNegotiate::ArgRecoveryData, InOutRecoveryData)
288     Вызывает Response->SetCommResult(CommResult)
290     Возвращает Response
292   Иначе
292     Если (ReqName.Equals(DisplayClusterInternalCommStrings::GatherServicesHostingInfo::Name, ESearchCase::IgnoreCase))
294       Объявляет — TArray<uint8> HostingInfoData;
295       Вызывает Request->GetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::GatherServicesHostingInfo::ArgNodeHostingInfo, HostingInfoData)
297       Объявляет — TArray<uint8> ClusterInfoData;
298       Объявляет — const EDisplayClusterCommResult CommResult = GatherServicesHostingInfoImpl(HostingInfoData, ClusterInfoData);
300       Вызывает Response->SetBinArg(DisplayClusterInternalCommStrings::ArgumentsDefaultCategory, DisplayClusterInternalCommStrings::GatherServicesHostingInfo::ArgClusterHostingInfo, ClusterInfoData)
301       Вызывает Response->SetCommResult(CommResult)
303       Возвращает Response
307 Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - No dispatcher found for packet '%ls'", *GetName(), *Request->GetName())
309 Возвращает nullptr
```

<a id="sym-799771"></a>

## FDisplayClusterInternalCommService::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 316 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 316–325

```
324 Возвращает EDisplayClusterCommResult::NotImplemented
```

<a id="sym-799772"></a>

## FDisplayClusterInternalCommService::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 327 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 327–336

```
329 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_IC::PostFailureNegotiate)
331 Объявляет — TArray<uint8> RecoveryData;
332 Вызывает PostFailureNegotiationBarrier->WaitWithData(GetSessionInfoCache().NodeId.Get(FString()), InOutRecoveryData, RecoveryData)
333 Записывает в InOutRecoveryData значение MoveTemp(RecoveryData)
335 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799773"></a>

## FDisplayClusterInternalCommService::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 338 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 338–349

```
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_IC::RequestNodeDrop)
342 Объявляет — const FString ThisNodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
343 Если (ThisNodeId.Equals(NodeId, ESearchCase::IgnoreCase))
345   Вызывает FDisplayClusterAppExit::ExitApplication(FString::Printf(TEXT("Exit requested, reason=%u"), DropReason))
348 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799774"></a>

## FDisplayClusterInternalCommService::GatherServicesHostingInfoImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.cpp, строка 355 · function

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::GatherServicesHostingInfoImpl(const TArray<uint8> & RequestData,TArray<uint8> & ResponseData)
```

AST · строки 355–366

```
357 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_IC::GatherServicesHostingInfo)
360 Объявляет — const FString CallingNodeId = GetSessionInfoCache().NodeId.Get(FString());
363 Вызывает HostingInfoSyncBarrier->WaitWithData(CallingNodeId, RequestData, ResponseData)
365 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799775"></a>

## FDisplayClusterInternalCommService::FDisplayClusterInternalCommService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 23 · prototype

```
FDisplayClusterInternalCommService::FDisplayClusterInternalCommService(const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799755)

<a id="sym-799776"></a>

## FDisplayClusterInternalCommService::~FDisplayClusterInternalCommService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 25 · prototype

```
FDisplayClusterInternalCommService::~FDisplayClusterInternalCommService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799756)

<a id="sym-799777"></a>

## FDisplayClusterInternalCommService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 30 · prototype

```
bool FDisplayClusterInternalCommService::Start(const FString & Address,const uint16 Port)
```

[Разбор связанной реализации](symbols-0800.md#sym-799757)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799778"></a>

## FDisplayClusterInternalCommService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 31 · prototype

```
bool FDisplayClusterInternalCommService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

[Разбор связанной реализации](symbols-0800.md#sym-799758)

<a id="sym-799779"></a>

## FDisplayClusterInternalCommService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 32 · prototype

```
void FDisplayClusterInternalCommService::Shutdown()
```

[Разбор связанной реализации](symbols-0800.md#sym-799759)

<a id="sym-799780"></a>

## FDisplayClusterInternalCommService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 33 · prototype

```
FString FDisplayClusterInternalCommService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799760)

<a id="sym-799781"></a>

## FDisplayClusterInternalCommService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 34 · prototype

```
void FDisplayClusterInternalCommService::KillSession(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799761)

<a id="sym-799782"></a>

## FDisplayClusterInternalCommService::GetPostFailureNegotiationBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 40 · prototype

```
TSharedPtr<IDisplayClusterBarrier> FDisplayClusterInternalCommService::GetPostFailureNegotiationBarrier()
```

[Разбор связанной реализации](symbols-0800.md#sym-799762)

Комментарий исходника

```
Returns PostFailureNegotiation barrier
```

<a id="sym-799783"></a>

## FDisplayClusterInternalCommService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 45 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterInternalCommService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799763)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799784"></a>

## FDisplayClusterInternalCommService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 50 · prototype

```
void FDisplayClusterInternalCommService::StartInternal()
```

[Разбор связанной реализации](symbols-0800.md#sym-799764)

Комментарий исходника

```
Performs internal initialization during server start
```

<a id="sym-799785"></a>

## FDisplayClusterInternalCommService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 53 · prototype

```
void FDisplayClusterInternalCommService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799765)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799786"></a>

## FDisplayClusterInternalCommService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 56 · prototype

```
void FDisplayClusterInternalCommService::UnregisterClusterNode(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799766)

Комментарий исходника

```
Unregister cluster node from a barrier
```

<a id="sym-799787"></a>

## FDisplayClusterInternalCommService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 59 · prototype

```
void FDisplayClusterInternalCommService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

[Разбор связанной реализации](symbols-0800.md#sym-799767)

Комментарий исходника

```
Callbck on barrier timeout
```

<a id="sym-799788"></a>

## FDisplayClusterInternalCommService::OnHostingInfoSynchronization

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 62 · prototype

```
void FDisplayClusterInternalCommService::OnHostingInfoSynchronization(FDisplayClusterBarrierPreSyncEndDelegateData & SyncData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799768)

Комментарий исходника

```
Hosting info synchronization delegate. It's used to generate barrier response data.
```

<a id="sym-799789"></a>

## FDisplayClusterInternalCommService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 65 · prototype

```
void FDisplayClusterInternalCommService::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0800.md#sym-799769)

Комментарий исходника

```
Non-virtual shutdown implementation
```

<a id="sym-799790"></a>

## FDisplayClusterInternalCommService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 70 · prototype

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterInternalCommService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799770)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799791"></a>

## FDisplayClusterInternalCommService::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 76 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799771)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-799792"></a>

## FDisplayClusterInternalCommService::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799772)

<a id="sym-799793"></a>

## FDisplayClusterInternalCommService::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0800.md#sym-799773)

<a id="sym-799794"></a>

## FDisplayClusterInternalCommService::GatherServicesHostingInfoImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/InternalComm/DisplayClusterInternalCommService.h, строка 84 · prototype

```
EDisplayClusterCommResult FDisplayClusterInternalCommService::GatherServicesHostingInfoImpl(const TArray<uint8> & RequestData,TArray<uint8> & ResponseData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799774)

Комментарий исходника

```
Effective replacement of GatherServicesHostingInfo to prevent unnecessary deserialization/serialization.
```

<a id="sym-799795"></a>

## FDisplayClusterRenderSyncClient::FDisplayClusterRenderSyncClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.cpp, строка 15 · function

```
FDisplayClusterRenderSyncClient::FDisplayClusterRenderSyncClient(const FName & InName)
```

AST · строки 15–18

```
16 Инициализирует — : FDisplayClusterClient(InName.ToString())
17 Пустое тело функции.
```

<a id="sym-799796"></a>

## FDisplayClusterRenderSyncClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.cpp, строка 24 · function

```
bool FDisplayClusterRenderSyncClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount,const uint32 ConnectRetryDelay)
```

AST · строки 24–45

```
27 Если (!FDisplayClusterClient::Connect(Address, Port, ConnectRetriesAmount, ConnectRetryDelay))
29   Возвращает false
33 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> HelloMsg = MakeShared<FDisplayClusterPacketInternal>( DisplayClusterHelloMessageStrings::Hello::Name, DisplayClusterHelloMessageStrings::Hello::TypeRequest, DisplayClusterRenderSyncStrings::ProtocolName );
40 Объявляет — const FString NodeId = GDisplayCluster->GetPrivateClusterMgr()->GetNodeId();
41 Вызывает HelloMsg->SetTextArg(DisplayClusterHelloMessageStrings::ArgumentsDefaultCategory, DisplayClusterHelloMessageStrings::Hello::ArgNodeId, NodeId)
44 Возвращает SendPacket(HelloMsg)
```

<a id="sym-799797"></a>

## FDisplayClusterRenderSyncClient::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.cpp, строка 51 · function

```
EDisplayClusterCommResult FDisplayClusterRenderSyncClient::SynchronizeOnBarrier()
```

AST · строки 51–74

```
53 Объявляет — static const TSharedPtr<FDisplayClusterPacketInternal> Request( new FDisplayClusterPacketInternal( DisplayClusterRenderSyncStrings::SynchronizeOnBarrier::Name, DisplayClusterRenderSyncStrings::TypeRequest, DisplayClusterRenderSyncStrings::ProtocolName) );
60 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response;
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CLN_RS::WaitForSwapSync)
64 Записывает в Response значение SendRecvPacket(Request)
67 Если (!Response)
69   Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Network error on '%ls'", *Request->GetName())
70   Возвращает EDisplayClusterCommResult::NetworkError
73 Возвращает Response->GetCommResult()
```

<a id="sym-799798"></a>

## FDisplayClusterRenderSyncClient::FDisplayClusterRenderSyncClient

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.h, строка 19 · prototype

```
FDisplayClusterRenderSyncClient::FDisplayClusterRenderSyncClient(const FName & InName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799795)

<a id="sym-799799"></a>

## FDisplayClusterRenderSyncClient::Connect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.h, строка 24 · prototype

```
bool FDisplayClusterRenderSyncClient::Connect(const FString & Address,const uint16 Port,const uint32 ConnectRetriesAmount=0,const uint32 ConnectRetryDelay=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799796)

Комментарий исходника

```
~ Begin IDisplayClusterClient
```

<a id="sym-799800"></a>

## FDisplayClusterRenderSyncClient::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncClient.h, строка 30 · prototype

```
EDisplayClusterCommResult FDisplayClusterRenderSyncClient::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0800.md#sym-799797)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-799801"></a>

## FDisplayClusterRenderSyncService::FDisplayClusterRenderSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 22 · function

```
FDisplayClusterRenderSyncService::FDisplayClusterRenderSyncService(const FName & InInstanceName)
```

AST · строки 22–29

```
23 Инициализирует — : FDisplayClusterService(InInstanceName.ToString())
26 Вызывает InitializeBarriers()
28 Вызывает OnSessionClosed().AddRaw(this, &FDisplayClusterRenderSyncService::ProcessSessionClosed)
```

<a id="sym-799802"></a>

## FDisplayClusterRenderSyncService::~FDisplayClusterRenderSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 31 · function

```
FDisplayClusterRenderSyncService::~FDisplayClusterRenderSyncService()
```

AST · строки 31–39

```
33 Вызывает ShutdownImpl()
36 Вызывает UnsubscribeFromAllBarrierEvents()
38 Вызывает OnSessionClosed().RemoveAll(this)
```

<a id="sym-799803"></a>

## FDisplayClusterRenderSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 42 · function

```
bool FDisplayClusterRenderSyncService::Start(const FString & Address,const uint16 Port)
```

AST · строки 42–48

```
45 Вызывает StartInternal()
47 Возвращает FDisplayClusterServer::Start(Address, Port)
```

<a id="sym-799804"></a>

## FDisplayClusterRenderSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 50 · function

```
bool FDisplayClusterRenderSyncService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

AST · строки 50–56

```
53 Вызывает StartInternal()
55 Возвращает FDisplayClusterServer::Start(ExternalListener)
```

<a id="sym-799805"></a>

## FDisplayClusterRenderSyncService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 58 · function

```
void FDisplayClusterRenderSyncService::Shutdown()
```

AST · строки 58–63

```
60 Вызывает ShutdownImpl()
62 Возвращает FDisplayClusterServer::Shutdown()
```

<a id="sym-799806"></a>

## FDisplayClusterRenderSyncService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 65 · function

```
FString FDisplayClusterRenderSyncService::GetProtocolName() const
```

AST · строки 65–68

```
67 Возвращает DisplayClusterRenderSyncStrings::ProtocolName
```

<a id="sym-799807"></a>

## FDisplayClusterRenderSyncService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 70 · function

```
void FDisplayClusterRenderSyncService::KillSession(const FString & NodeId)
```

AST · строки 70–77

```
73 Вызывает UnregisterClusterNode(NodeId)
76 Вызывает FDisplayClusterServer::KillSession(NodeId)
```

<a id="sym-799808"></a>

## FDisplayClusterRenderSyncService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 79 · function

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterRenderSyncService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 79–89

```
81 Записывает в SessionInfo.SessionName значение FString::Printf(TEXT("%s_%llu_%s_%s"), *GetName(), SessionInfo.SessionId, *SessionInfo.Endpoint.ToString(), *SessionInfo.NodeId.Get(TEXT("(na)")) )
88 Возвращает MakeShared<FDisplayClusterSession<FDisplayClusterPacketInternal, true>>(SessionInfo, *this, *this, FDisplayClusterService::GetThreadPriority())
```

<a id="sym-799809"></a>

## FDisplayClusterRenderSyncService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 91 · function

```
void FDisplayClusterRenderSyncService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 91–111

```
93 Если (!SessionInfo.IsTerminatedByServer())
96   Если (SessionInfo.NodeId.IsSet())
98     Объявляет — const FString NodeId = SessionInfo.NodeId.Get(FString());
101     Вызывает UnregisterClusterNode(NodeId)
103     Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
104     Записывает в EventInfo.NodeFailed значение SessionInfo.NodeId
105     Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::ConnectionLost
108     Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799810"></a>

## FDisplayClusterRenderSyncService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 114 · function

```
void FDisplayClusterRenderSyncService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

AST · строки 114–128

```
116 Перебор — for (const FString& NodeId : NodesTimedOut)
119   Вызывает UnregisterClusterNode(NodeId)
121   Объявляет — FDisplayClusterServiceFailureEvent EventInfo;
122   Записывает в EventInfo.NodeFailed значение NodeId
123   Записывает в EventInfo.FailureType значение FDisplayClusterServiceFailureEvent::ENodeFailType::BarrierTimeOut
126   Вызывает OnNodeFailed().Broadcast(EventInfo)
```

<a id="sym-799811"></a>

## FDisplayClusterRenderSyncService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 130 · function

```
void FDisplayClusterRenderSyncService::StartInternal()
```

Передаёт управление ActivateAllBarriers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–134

```
133 Вызывает ActivateAllBarriers()
```

<a id="sym-799812"></a>

## FDisplayClusterRenderSyncService::InitializeBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 136 · function

```
void FDisplayClusterRenderSyncService::InitializeBarriers()
```

AST с фрагментами · строки 136–212

```
139 Объявляет — const UDisplayClusterConfigurationData* const Config = GDisplayCluster->GetPrivateConfigMgr()->GetConfig();
140 Если (!Config)
142   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - No configuartion data, can't initialize barriers", *GetName())
143   Завершает вызов без значения
147 Объявляет — TSet<FString> RuntimeNodeIds;
148 Вызывает GDisplayCluster->GetPrivateClusterMgr()->GetNodeIds(RuntimeNodeIds)
151 Объявляет — const TMap<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>> RuntimeNodeCfgs = Config->Cluster->Nodes.FilterByPredicate( [&RuntimeNodeIds](const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair) { return RuntimeNodeIds.Contains(Pair.Key); });
158 Объявляет — TMap<FString, TSet<FString>> SyncGroups;
159 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& RuntimeNodeCfg : RuntimeNodeCfgs)
161   Объявляет — FString SyncPolicyId;
164   Если (RuntimeNodeCfg.Value->bRenderHeadless)
166     Записывает в SyncPolicyId значение DisplayClusterConfigurationStrings::config::cluster::render_sync::HeadlessRenderingSyncPolicy
168   Ветка препроцессора — #if 0 // Not implemented yet
170     Объявляет — else if(NodeCfgIt.Value->bOverrideSyncPolicy)
172     Записывает в SyncPolicyId значение NodeCfgIt.Value->Sync.RenderSyncPolicy.Type
176   Операция — else { SyncPolicyId = Config->Cluster->Sync.RenderSyncPolicy.Type
183 Вызывает SyncPolicyId.ToLowerInline()
186 Объявляет — TSet<FString>* NodesInSyncGroup = SyncGroups.Find(SyncPolicyId);
187 Если (!NodesInSyncGroup)
189   Записывает в NodesInSyncGroup значение &SyncGroups.Emplace(SyncPolicyId)
193 Вызывает NodesInSyncGroup->Add(RuntimeNodeCfg.Key)
195 Вызывает NodeToPolicyMap.Emplace(RuntimeNodeCfg.Key, SyncPolicyId)
```

<a id="sym-799813"></a>

## FDisplayClusterRenderSyncService::InitializeBarriers::__anon08cd80e90102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 153 · function

```
FDisplayClusterRenderSyncService::InitializeBarriers::__anon08cd80e90102(const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [&RuntimeNodeIds]
154 Возвращает RuntimeNodeIds.Contains(Pair.Key)
```

<a id="sym-799814"></a>

## FDisplayClusterRenderSyncService::ActivateAllBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 214 · function

```
void FDisplayClusterRenderSyncService::ActivateAllBarriers()
```

AST · строки 214–220

```
216 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>>& PolicyToBarrierIt : PolicyToBarrierMap)
218   Вызывает PolicyToBarrierIt.Value->Activate()
```

<a id="sym-799815"></a>

## FDisplayClusterRenderSyncService::DeactivateAllBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 222 · function

```
void FDisplayClusterRenderSyncService::DeactivateAllBarriers()
```

AST · строки 222–228

```
224 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>>& PolicyToBarrierIt : PolicyToBarrierMap)
226   Вызывает PolicyToBarrierIt.Value->Deactivate()
```

<a id="sym-799816"></a>

## FDisplayClusterRenderSyncService::UnsubscribeFromAllBarrierEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 230 · function

```
void FDisplayClusterRenderSyncService::UnsubscribeFromAllBarrierEvents()
```

AST · строки 230–236

```
232 Перебор — for (TPair<FString, TUniquePtr<IDisplayClusterBarrier>>& PolicyToBarrierIt : PolicyToBarrierMap)
234   Вызывает PolicyToBarrierIt.Value->OnBarrierTimeout().RemoveAll(this)
```

<a id="sym-799817"></a>

## FDisplayClusterRenderSyncService::GetBarrierForNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 238 · function

```
IDisplayClusterBarrier * FDisplayClusterRenderSyncService::GetBarrierForNode(const FString & NodeId) const
```

AST · строки 238–249

```
240 Если (const FString* const Policy = NodeToPolicyMap.Find(NodeId))
242   Если (const TUniquePtr<IDisplayClusterBarrier>* const Barrier = PolicyToBarrierMap.Find(*Policy))
244     Возвращает Barrier->Get()
248 Возвращает nullptr
```

<a id="sym-799818"></a>

## FDisplayClusterRenderSyncService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 251 · function

```
void FDisplayClusterRenderSyncService::UnregisterClusterNode(const FString & NodeId)
```

AST · строки 251–257

```
253 Если (IDisplayClusterBarrier* Barrier = GetBarrierForNode(NodeId))
255   Вызывает Barrier->UnregisterSyncCaller(NodeId)
```

<a id="sym-799819"></a>

## FDisplayClusterRenderSyncService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 259 · function

```
void FDisplayClusterRenderSyncService::ShutdownImpl()
```

Передаёт управление DeactivateAllBarriers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–263

```
262 Вызывает DeactivateAllBarriers()
```

<a id="sym-799820"></a>

## FDisplayClusterRenderSyncService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 269 · function

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterRenderSyncService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

AST · строки 269–308

```
272 Если (!Request.IsValid())
274   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Invalid request data (nullptr)", *GetName())
275   Возвращает nullptr
279 Вызывает SetSessionInfoCache(SessionInfo)
281 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - Processing packet: %ls", *GetName(), *Request->ToLogString())
284 Если (!Request->GetProtocol().Equals(DisplayClusterRenderSyncStrings::ProtocolName, ESearchCase::IgnoreCase) || !Request->GetType().Equals(DisplayClusterRenderSyncStrings::TypeRequest, ESearchCase::IgnoreCase))
287   Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - Unsupported packet type: %ls", *GetName(), *Request->ToLogString())
288   Возвращает nullptr
292 Объявляет — TSharedPtr<FDisplayClusterPacketInternal> Response = MakeShared<FDisplayClusterPacketInternal>(Request->GetName(), DisplayClusterRenderSyncStrings::TypeResponse, Request->GetProtocol());
295 Если (Request->GetName().Equals(DisplayClusterRenderSyncStrings::SynchronizeOnBarrier::Name, ESearchCase::IgnoreCase))
298   Объявляет — const EDisplayClusterCommResult CommResult = SynchronizeOnBarrier();
299   Вызывает Response->SetCommResult(CommResult)
301   Возвращает Response
305 Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "%ls - No dispatcher found for packet '%ls'", *GetName(), *Request->GetName())
307 Возвращает nullptr
```

<a id="sym-799821"></a>

## FDisplayClusterRenderSyncService::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.cpp, строка 314 · function

```
EDisplayClusterCommResult FDisplayClusterRenderSyncService::SynchronizeOnBarrier()
```

AST · строки 314–327

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SRV_RS::SyncOnBarrier)
318 Объявляет — const FString NodeId = GetSessionInfoCache().NodeId.Get(FString());
320 Объявляет — IDisplayClusterBarrier* Barrier = GetBarrierForNode(NodeId);
321 Если (ensureMsgf(Barrier, TEXT("%s could not find a barrier for node '%s'"), *GetName(), *NodeId))
323   Вызывает Barrier->Wait(NodeId)
326 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-799822"></a>

## FDisplayClusterRenderSyncService::FDisplayClusterRenderSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 24 · prototype

```
FDisplayClusterRenderSyncService::FDisplayClusterRenderSyncService(const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799801)

<a id="sym-799823"></a>

## FDisplayClusterRenderSyncService::~FDisplayClusterRenderSyncService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 26 · prototype

```
FDisplayClusterRenderSyncService::~FDisplayClusterRenderSyncService()
```

[Разбор связанной реализации](symbols-0800.md#sym-799802)

<a id="sym-799824"></a>

## FDisplayClusterRenderSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 31 · prototype

```
bool FDisplayClusterRenderSyncService::Start(const FString & Address,const uint16 Port)
```

[Разбор связанной реализации](symbols-0800.md#sym-799803)

Комментарий исходника

```
~ Begin IDisplayClusterServer
```

<a id="sym-799825"></a>

## FDisplayClusterRenderSyncService::Start

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 32 · prototype

```
bool FDisplayClusterRenderSyncService::Start(TSharedRef<FDisplayClusterTcpListener> & ExternalListener)
```

[Разбор связанной реализации](symbols-0800.md#sym-799804)

<a id="sym-799826"></a>

## FDisplayClusterRenderSyncService::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 33 · prototype

```
void FDisplayClusterRenderSyncService::Shutdown()
```

[Разбор связанной реализации](symbols-0800.md#sym-799805)

<a id="sym-799827"></a>

## FDisplayClusterRenderSyncService::GetProtocolName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 34 · prototype

```
FString FDisplayClusterRenderSyncService::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799806)

<a id="sym-799828"></a>

## FDisplayClusterRenderSyncService::KillSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 35 · prototype

```
void FDisplayClusterRenderSyncService::KillSession(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799807)

<a id="sym-799829"></a>

## FDisplayClusterRenderSyncService::CreateSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 41 · prototype

```
TSharedPtr<IDisplayClusterSession> FDisplayClusterRenderSyncService::CreateSession(FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799808)

Комментарий исходника

```
Creates session instance for this service
```

<a id="sym-799830"></a>

## FDisplayClusterRenderSyncService::ProcessSessionClosed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 44 · prototype

```
void FDisplayClusterRenderSyncService::ProcessSessionClosed(const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799809)

Комментарий исходника

```
Callback when a session is closed
```

<a id="sym-799831"></a>

## FDisplayClusterRenderSyncService::ProcessBarrierTimeout

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 47 · prototype

```
void FDisplayClusterRenderSyncService::ProcessBarrierTimeout(const FString & BarrierName,const TSet<FString> & NodesTimedOut)
```

[Разбор связанной реализации](symbols-0800.md#sym-799810)

Комментарий исходника

```
Callback on barrier timeout
```

<a id="sym-799832"></a>

## FDisplayClusterRenderSyncService::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 52 · prototype

```
TSharedPtr<FDisplayClusterPacketInternal> FDisplayClusterRenderSyncService::ProcessPacket(const TSharedPtr<FDisplayClusterPacketInternal> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0800.md#sym-799820)

Комментарий исходника

```
~ Begin IDisplayClusterSessionPacketHandler
```

<a id="sym-799833"></a>

## FDisplayClusterRenderSyncService::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 58 · prototype

```
EDisplayClusterCommResult FDisplayClusterRenderSyncService::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0800.md#sym-799821)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-799834"></a>

## FDisplayClusterRenderSyncService::StartInternal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 64 · prototype

```
void FDisplayClusterRenderSyncService::StartInternal()
```

[Разбор связанной реализации](symbols-0800.md#sym-799811)

Комментарий исходника

```
Performs internal initialization during server start
```

<a id="sym-799835"></a>

## FDisplayClusterRenderSyncService::InitializeBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 67 · prototype

```
void FDisplayClusterRenderSyncService::InitializeBarriers()
```

[Разбор связанной реализации](symbols-0800.md#sym-799812)

Комментарий исходника

```
Initializes barriers based on available nodes and their sync policies
```

<a id="sym-799836"></a>

## FDisplayClusterRenderSyncService::ActivateAllBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 70 · prototype

```
void FDisplayClusterRenderSyncService::ActivateAllBarriers()
```

[Разбор связанной реализации](symbols-0800.md#sym-799814)

Комментарий исходника

```
Activates all service barriers
```

<a id="sym-799837"></a>

## FDisplayClusterRenderSyncService::DeactivateAllBarriers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 73 · prototype

```
void FDisplayClusterRenderSyncService::DeactivateAllBarriers()
```

[Разбор связанной реализации](symbols-0800.md#sym-799815)

Комментарий исходника

```
Deactivates all service barriers
```

<a id="sym-799838"></a>

## FDisplayClusterRenderSyncService::UnsubscribeFromAllBarrierEvents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 76 · prototype

```
void FDisplayClusterRenderSyncService::UnsubscribeFromAllBarrierEvents()
```

[Разбор связанной реализации](symbols-0800.md#sym-799816)

Комментарий исходника

```
Unsubscribe from all events of all internal barriers
```

<a id="sym-799839"></a>

## FDisplayClusterRenderSyncService::GetBarrierForNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 79 · prototype

```
IDisplayClusterBarrier * FDisplayClusterRenderSyncService::GetBarrierForNode(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799817)

Комментарий исходника

```
Returns barrier of a node's sync group
```

<a id="sym-799840"></a>

## FDisplayClusterRenderSyncService::UnregisterClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 82 · prototype

```
void FDisplayClusterRenderSyncService::UnregisterClusterNode(const FString & NodeId)
```

[Разбор связанной реализации](symbols-0800.md#sym-799818)

Комментарий исходника

```
Unregister cluster node from a barrier
```

<a id="sym-799841"></a>

## FDisplayClusterRenderSyncService::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Service/RenderSync/DisplayClusterRenderSyncService.h, строка 85 · prototype

```
void FDisplayClusterRenderSyncService::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0800.md#sym-799819)

Комментарий исходника

```
Non-virtual shutdown implementation
```

<a id="sym-799842"></a>

## FDisplayClusterSession::FDisplayClusterSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 33 · function

```
FDisplayClusterSession::FDisplayClusterSession(const FDisplayClusterSessionInfo & InSessionInfo,IDisplayClusterServer & InOwningServer,IDisplayClusterSessionPacketHandler<TPacketType,bIsBidirectional> & InPacketHandler,EThreadPriority InThreadPriority=EThreadPriority::TPri_Normal)
```

AST · строки 33–49

```
39 Инициализирует — : FDisplayClusterSocketOperations(InSessionInfo.Socket, UE::nDisplay::Network::Configuration::PacketBufferSize, InSessionInfo.SessionName) , FDisplayClusterSocketOperationsHelper<TPacketType>(*this, InSessionInfo.SessionName) , SessionInfo(InSessionInfo) , OwningServer(InOwningServer) , PacketHandler(InPacketHandler) , ThreadPriority(InThreadPriority)
46 Операция — static_assert(std::is_base_of<IDisplayClusterPacket, TPacketType>::value, "TPacketType is not derived from IDisplayClusterPacket");
48 Вызывает checkSlow(InSessionInfo.Socket)
```

<a id="sym-799843"></a>

## FDisplayClusterSession::~FDisplayClusterSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 51 · function

```
FDisplayClusterSession::~FDisplayClusterSession()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Stop()
```

<a id="sym-799844"></a>

## FDisplayClusterSession::GetSessionInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 60 · function

```
const FDisplayClusterSessionInfo & FDisplayClusterSession::GetSessionInfo() const
```

Границы Ctags · строки 60–63

```
62 Возвращает SessionInfo
```

<a id="sym-799845"></a>

## FDisplayClusterSession::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 65 · function

```
bool FDisplayClusterSession::StartSession()
```

AST · строки 65–71

```
67 Вызывает ThreadObj.Reset(FRunnableThread::Create(this, *SessionInfo.SessionName, 1024 * 1024, ThreadPriority, FPlatformAffinity::GetMainGameMask()))
68 Вызывает ensure(ThreadObj)
70 Возвращает ThreadObj.IsValid()
```

<a id="sym-799846"></a>

## FDisplayClusterSession::StopSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 73 · function

```
void FDisplayClusterSession::StopSession(bool bWaitForCompletion)
```

AST · строки 73–85

```
76 Записывает в SessionInfo.bTerminatedByServer значение true
79 Вызывает Stop()
81 Если (bWaitForCompletion)
83   Вызывает WaitForCompletion()
```

<a id="sym-799847"></a>

## FDisplayClusterSession::WaitForCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 87 · function

```
void FDisplayClusterSession::WaitForCompletion()
```

AST · строки 87–93

```
89 Если (ThreadObj)
91   Вызывает ThreadObj->WaitForCompletion()
```

<a id="sym-799848"></a>

## FDisplayClusterSession::Run

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 99 · function

```
uint32 FDisplayClusterSession::Run()
```

AST · строки 99–146

```
101 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Session thread %ls has started", *SessionInfo.SessionName)
104 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
107 Записывает в SessionInfo.TimeStart значение FPlatformTime::Seconds()
110 Вызывает GetOwner().NotifySessionOpened(SessionInfo)
113 Цикл с условием — while (FDisplayClusterSocketOperations::IsOpen())
116   Объявляет — TSharedPtr<TPacketType> Request = FDisplayClusterSocketOperationsHelper<TPacketType>::ReceivePacket();
117   Если (!Request)
119     Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Session %ls: couldn't receive a request packet", *SessionInfo.SessionName)
120     Выходит из ближайшего цикла или switch — break;
124   Объявляет — typename IDisplayClusterSessionPacketHandler<TPacketType, bIsBidirectional>::ReturnType Response = GetPacketHandler().ProcessPacket(Request, GetSessionInfo());
127   Объявляет — const bool bResult = HandleSendResponse(Response);
128   Если (!bResult)
130     Вызывает UE_LOGF(LogDisplayClusterNetwork, Warning, "Session %ls: couldn't send a response packet", *SessionInfo.SessionName)
131     Выходит из ближайшего цикла или switch — break;
134   Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "Session %ls has processed a packet", *SessionInfo.SessionName)
138 Записывает в SessionInfo.TimeEnd значение FPlatformTime::Seconds()
140 Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "Session thread %ls has finished", *SessionInfo.SessionName)
143 Вызывает GetOwner().NotifySessionClosed(SessionInfo)
145 Возвращает 0
```

<a id="sym-799849"></a>

## FDisplayClusterSession::Stop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 148 · function

```
void FDisplayClusterSession::Stop()
```

Передаёт управление CloseSocket без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–152

```
151 Вызывает CloseSocket()
```

<a id="sym-799850"></a>

## FDisplayClusterSession::GetOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 155 · function

```
IDisplayClusterServer & FDisplayClusterSession::GetOwner() const
```

Границы Ctags · строки 155–158

```
157 Возвращает OwningServer
```

<a id="sym-799851"></a>

## FDisplayClusterSession::GetPacketHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 160 · function

```
IDisplayClusterSessionPacketHandler<TPacketType,bIsBidirectional> & FDisplayClusterSession::GetPacketHandler() const
```

Границы Ctags · строки 160–163

```
162 Возвращает PacketHandler
```

<a id="sym-799852"></a>

## FDisplayClusterSession::HandleSendResponse

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 167 · function

```
bool FDisplayClusterSession::HandleSendResponse(const TResponseType & Response)
```

AST · строки 167–171

```
169 Вызывает unimplemented()
170 Возвращает false
```

<a id="sym-799853"></a>

## FDisplayClusterSession::HandleSendResponse

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 174 · function

```
bool FDisplayClusterSession::HandleSendResponse(const typename IDisplayClusterSessionPacketHandler<TPacketType,false>::ReturnType & Response)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–178

```
177 Возвращает true
```

<a id="sym-799854"></a>

## FDisplayClusterSession::HandleSendResponse

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/DisplayClusterSession.h, строка 181 · function

```
bool FDisplayClusterSession::HandleSendResponse(const typename IDisplayClusterSessionPacketHandler<TPacketType,true>::ReturnType & Response)
```

AST · строки 181–189

```
183 Если (Response.IsValid())
185   Возвращает FDisplayClusterSocketOperationsHelper<TPacketType>::SendPacket(Response)
188 Возвращает false
```

<a id="sym-799855"></a>

## IDisplayClusterSession::~IDisplayClusterSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSession.h, строка 14 · prototype

```
IDisplayClusterSession::~IDisplayClusterSession()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799856"></a>

## IDisplayClusterSession::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSession.h, строка 18 · prototype

```
bool IDisplayClusterSession::StartSession()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799857"></a>

## IDisplayClusterSession::StopSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSession.h, строка 20 · prototype

```
void IDisplayClusterSession::StopSession(bool bWaitForCompletion)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799858"></a>

## IDisplayClusterSession::WaitForCompletion

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSession.h, строка 22 · prototype

```
void IDisplayClusterSession::WaitForCompletion()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799859"></a>

## IDisplayClusterSession::GetSessionInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSession.h, строка 25 · prototype

```
const FDisplayClusterSessionInfo & IDisplayClusterSession::GetSessionInfo() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799860"></a>

## IDisplayClusterSessionPacketHandler::~IDisplayClusterSessionPacketHandler

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSessionPacketHandler.h, строка 17 · prototype

```
IDisplayClusterSessionPacketHandler::~IDisplayClusterSessionPacketHandler()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-799861"></a>

## IDisplayClusterSessionPacketHandler::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Session/IDisplayClusterSessionPacketHandler.h, строка 26 · prototype

```
IDisplayClusterSessionPacketHandler<TPacketType,bIsBidirectional>::ReturnType IDisplayClusterSessionPacketHandler::ProcessPacket(const TSharedPtr<TPacketType> & Request,const FDisplayClusterSessionInfo & SessionInfo)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-799862"></a>

## FDisplayClusterSocketOperations::FDisplayClusterSocketOperations

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 11 · function

```
FDisplayClusterSocketOperations::FDisplayClusterSocketOperations(FSocket * InSocket,int32 PersistentBufferSize,const FString & InConnectionName,bool bReleaseSocketOnDestroy)
```

AST · строки 11–18

```
12 Инициализирует — : Socket(InSocket) , bReleaseSocket(bReleaseSocketOnDestroy) , ConnectionName(InConnectionName)
16 Вызывает checkSlow(InSocket)
17 Вызывает DataBuffer.AddUninitialized(PersistentBufferSize)
```

<a id="sym-799863"></a>

## FDisplayClusterSocketOperations::~FDisplayClusterSocketOperations

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 21 · function

```
FDisplayClusterSocketOperations::~FDisplayClusterSocketOperations()
```

AST · строки 21–30

```
24 Если (bReleaseSocket && Socket)
26   Вызывает CloseSocket()
27   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
28   Записывает в Socket значение nullptr
```

<a id="sym-799864"></a>

## FDisplayClusterSocketOperations::RecvChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 32 · function

```
bool FDisplayClusterSocketOperations::RecvChunk(FSocket * const InSocket,TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName)
```

AST · строки 32–68

```
34 Вызывает checkSlow(InSocket)
36 Объявляет — uint32 BytesRecvTotal = 0;
37 Объявляет — int32 BytesRecvPass = 0;
38 Объявляет — uint32 BytesRecvLeft = 0;
41 Вызывает ChunkBuffer.Reset()
42 Вызывает ChunkBuffer.AddUninitialized(ChunkSize)
45 Цикл с условием — while (BytesRecvTotal < ChunkSize)
48   Записывает в BytesRecvLeft значение ChunkSize - BytesRecvTotal
49   Если (!InSocket->Recv(ChunkBuffer.GetData() + BytesRecvTotal, BytesRecvLeft, BytesRecvPass))
51     Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls - %ls recv failed. It seems the client has disconnected.", *InSocket->GetDescription(), *ChunkName)
52     Возвращает false
56   Если (BytesRecvPass <= 0 || static_cast<uint32>(BytesRecvPass) > BytesRecvLeft)
58     Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - %ls recv failed - read wrong amount of bytes: %d", *InSocket->GetDescription(), *ChunkName, BytesRecvPass)
59     Возвращает false
62   Обновляет BytesRecvTotal операцией += с BytesRecvPass
63   Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - %ls received %d bytes, left %u bytes", *InSocket->GetDescription(), *ChunkName, BytesRecvPass, ChunkSize - BytesRecvTotal)
67 Возвращает true
```

<a id="sym-799865"></a>

## FDisplayClusterSocketOperations::SendChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 70 · function

```
bool FDisplayClusterSocketOperations::SendChunk(FSocket * const InSocket,const TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName)
```

AST · строки 70–104

```
72 Вызывает checkSlow(InSocket)
74 Объявляет — uint32 BytesSentTotal = 0;
75 Объявляет — int32 BytesSentNow = 0;
76 Объявляет — uint32 BytesSendLeft = 0;
79 Цикл с условием — while (BytesSentTotal < ChunkSize)
81   Записывает в BytesSendLeft значение ChunkSize - BytesSentTotal
84   Если (!InSocket->Send(ChunkBuffer.GetData() + BytesSentTotal, BytesSendLeft, BytesSentNow))
86     Вызывает UE_LOGF(LogDisplayClusterNetwork, Log, "%ls - %ls send failed (length=%d)", *InSocket->GetDescription(), *ChunkName, ChunkSize)
87     Возвращает false
91   Если (BytesSentNow <= 0 || static_cast<uint32>(BytesSentNow) > BytesSendLeft)
93     Вызывает UE_LOGF(LogDisplayClusterNetwork, Error, "%ls - %ls send failed: %d of %u left", *InSocket->GetDescription(), *ChunkName, BytesSentNow, BytesSendLeft)
94     Возвращает false
97   Обновляет BytesSentTotal операцией += с BytesSentNow
98   Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls - %ls sent %d bytes, %u bytes left", *InSocket->GetDescription(), *ChunkName, BytesSentNow, ChunkSize - BytesSentTotal)
101 Вызывает UE_LOGF(LogDisplayClusterNetwork, Verbose, "%ls - %ls was sent", *InSocket->GetDescription(), *ChunkName)
103 Возвращает true
```

<a id="sym-799866"></a>

## FDisplayClusterSocketOperations::RecvChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 106 · function

```
bool FDisplayClusterSocketOperations::RecvChunk(TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName)
```

AST · строки 106–110

```
108 Объявляет — FScopeLock Lock(&CritSecInternals);
109 Возвращает FDisplayClusterSocketOperations::RecvChunk(Socket, ChunkBuffer, ChunkSize, ChunkName)
```

<a id="sym-799867"></a>

## FDisplayClusterSocketOperations::SendChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.cpp, строка 112 · function

```
bool FDisplayClusterSocketOperations::SendChunk(const TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName)
```

AST · строки 112–116

```
114 Объявляет — FScopeLock Lock(&CritSecInternals);
115 Возвращает FDisplayClusterSocketOperations::SendChunk(Socket, ChunkBuffer, ChunkSize, ChunkName)
```

<a id="sym-799868"></a>

## FDisplayClusterSocketOperations::FDisplayClusterSocketOperations

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 14 · prototype

```
FDisplayClusterSocketOperations::FDisplayClusterSocketOperations(FSocket * Socket,int32 PersistentBufferSize,const FString & ConnectionName,bool bReleaseSocketOnDestroy=true)
```

[Разбор связанной реализации](symbols-0800.md#sym-799862)

<a id="sym-799869"></a>

## FDisplayClusterSocketOperations::~FDisplayClusterSocketOperations

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 15 · prototype

```
FDisplayClusterSocketOperations::~FDisplayClusterSocketOperations()
```

[Разбор связанной реализации](symbols-0800.md#sym-799863)

<a id="sym-799870"></a>

## FDisplayClusterSocketOperations::IsOpen

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 19 · function

```
bool FDisplayClusterSocketOperations::IsOpen() const
```

AST · строки 19–22

```
21 Возвращает (Socket && (Socket->GetConnectionState() == ESocketConnectionState::SCS_Connected))
```

<a id="sym-799871"></a>

## FDisplayClusterSocketOperations::GetSyncObj

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 25 · function

```
FCriticalSection & FDisplayClusterSocketOperations::GetSyncObj()
```

Границы Ctags · строки 25–28

```
27 Возвращает CritSecInternals
```

<a id="sym-799872"></a>

## FDisplayClusterSocketOperations::ConnectSocket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 31 · function

```
bool FDisplayClusterSocketOperations::ConnectSocket(const FInternetAddr & Addr)
```

AST · строки 31–40

```
34 Если (Socket)
36   Возвращает Socket->Connect(Addr)
39 Возвращает false
```

<a id="sym-799873"></a>

## FDisplayClusterSocketOperations::CloseSocket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 43 · function

```
void FDisplayClusterSocketOperations::CloseSocket()
```

AST · строки 43–49

```
45 Если (Socket)
47   Вызывает Socket->Close()
```

<a id="sym-799874"></a>

## FDisplayClusterSocketOperations::GetConnectionName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 52 · function

```
const FString & FDisplayClusterSocketOperations::GetConnectionName() const
```

Границы Ctags · строки 52–55

```
54 Возвращает ConnectionName
```

<a id="sym-799875"></a>

## FDisplayClusterSocketOperations::GetPersistentBuffer

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 58 · function

```
TArray<uint8> & FDisplayClusterSocketOperations::GetPersistentBuffer()
```

Границы Ctags · строки 58–61

```
60 Возвращает DataBuffer
```

<a id="sym-799876"></a>

## FDisplayClusterSocketOperations::RecvChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 65 · prototype

```
bool FDisplayClusterSocketOperations::RecvChunk(FSocket * const InSocket,TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName=FString ("ReadDataChunk"))
```

[Разбор связанной реализации](symbols-0800.md#sym-799864)

Комментарий исходника

```
Receive specified amount of bytes to custom buffer (external socket object)
```

<a id="sym-799877"></a>

## FDisplayClusterSocketOperations::SendChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 67 · prototype

```
bool FDisplayClusterSocketOperations::SendChunk(FSocket * const InSocket,const TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName=FString ("WriteDataChunk"))
```

[Разбор связанной реализации](symbols-0800.md#sym-799865)

Комментарий исходника

```
Send specified amount of bytes from specified buffer (external socket object)
```

<a id="sym-799878"></a>

## FDisplayClusterSocketOperations::RecvChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 70 · prototype

```
bool FDisplayClusterSocketOperations::RecvChunk(TArray<uint8> & ChunkBuffer,const uint32 ChunkSize,const FString & ChunkName=FString ("ReadDataChunk"))
```

[Разбор связанной реализации](symbols-0800.md#sym-799866)

Комментарий исходника

```
Receive specified amount of bytes to custom buffer (internal socket object)
```

<a id="sym-799879"></a>

## FDisplayClusterSocketOperations::SendChunk

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperations.h, строка 72 · prototype

```
bool FDisplayClusterSocketOperations::SendChunk(const TArray<uint8> & ChankBuffer,const uint32 ChunkSize,const FString & ChunkName=FString ("WriteDataChunk"))
```

[Разбор связанной реализации](symbols-0800.md#sym-799867)

Комментарий исходника

```
Send specified amount of bytes from specified buffer (internal socket object)
```

<a id="sym-799880"></a>

## FDisplayClusterSocketOperationsHelper::FDisplayClusterSocketOperationsHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 21 · function

```
FDisplayClusterSocketOperationsHelper::FDisplayClusterSocketOperationsHelper(FDisplayClusterSocketOperations & InSocketOps,const FString & InLogHeader=FString ())
```

AST · строки 21–24

```
22 Инициализирует — : SocketOps(InSocketOps) , LogHeader(InLogHeader)
24 Пустое тело функции.
```

<a id="sym-799881"></a>

## FDisplayClusterSocketOperationsHelper::~FDisplayClusterSocketOperationsHelper

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 26 · function

```
FDisplayClusterSocketOperationsHelper::~FDisplayClusterSocketOperationsHelper()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-799882"></a>

## FDisplayClusterSocketOperationsHelper::SendRecvPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 31 · function

```
TSharedPtr<TPacketType> FDisplayClusterSocketOperationsHelper::SendRecvPacket(const TSharedPtr<TPacketType> & Request)
```

AST · строки 31–42

```
33 Если (Request)
35   Если (SendPacket(Request))
37     Возвращает ReceivePacket()
41 Возвращает nullptr
```

<a id="sym-799883"></a>

## FDisplayClusterSocketOperationsHelper::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 44 · function

```
bool FDisplayClusterSocketOperationsHelper::SendPacket(const TSharedPtr<IDisplayClusterPacket> & Packet)
```

AST · строки 44–58

```
46 Если (Packet)
48   Объявляет — constexpr bool bDetailedLog = true;
50   Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls: sending packet - %ls", LogHeader.IsEmpty() ? *SocketOps.GetConnectionName() : *LogHeader, *Packet->ToLogString(bDetailedLog))
54   Возвращает Packet->SendPacket(SocketOps)
57 Возвращает false
```

<a id="sym-799884"></a>

## FDisplayClusterSocketOperationsHelper::SendPacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 60 · function

```
bool FDisplayClusterSocketOperationsHelper::SendPacket(const TSharedPtr<TPacketType> & Packet)
```

AST · строки 60–68

```
62 Если (Packet)
64   Возвращает SendPacket(StaticCastSharedPtr<IDisplayClusterPacket>(Packet))
67 Возвращает false
```

<a id="sym-799885"></a>

## FDisplayClusterSocketOperationsHelper::ReceivePacket

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Network/Transport/DisplayClusterSocketOperationsHelper.h, строка 70 · function

```
TSharedPtr<TPacketType> FDisplayClusterSocketOperationsHelper::ReceivePacket()
```

AST · строки 70–85

```
72 Объявляет — TSharedPtr<TPacketType> Packet = MakeShared<TPacketType>();
73 Если (StaticCastSharedPtr<IDisplayClusterPacket>(Packet)->RecvPacket(SocketOps))
75   Объявляет — constexpr bool bDetailedLog = true;
77   Вызывает UE_LOGF(LogDisplayClusterNetwork, VeryVerbose, "%ls: received packet - %ls", LogHeader.IsEmpty() ? *SocketOps.GetConnectionName() : *LogHeader, *StaticCastSharedPtr<IDisplayClusterPacket>(Packet)->ToLogString(bDetailedLog))
81   Возвращает Packet
84 Возвращает nullptr
```

<a id="sym-799886"></a>

## UE::DisplayCluster::MeshComponent::ImplUpdateMeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 15 · function

```
void UE::DisplayCluster::MeshComponent::ImplUpdateMeshComponentProxyData(const TSharedPtr<FDisplayClusterRender_MeshComponentProxy,ESPMode::ThreadSafe> & InMeshComponentProxy,FDisplayClusterRender_MeshComponentProxyData * NewProxyData)
```

AST · строки 15–34

```
17 Если (InMeshComponentProxy.IsValid())
19   Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRender_MeshComponentProxy_Update)( [MeshComponentProxy = InMeshComponentProxy, NewProxyData](FRHICommandListImmediate& RHICmdList) { // Update RHI if (NewProxyData != nullptr) { MeshComponentProxy->UpdateRHI_RenderThread(RHICmdList, NewProxyData); delete NewProxyData; } else { MeshComponentProxy->Release_RenderThread(); } })
```

<a id="sym-799887"></a>

## UE::DisplayCluster::MeshComponent::ImplUpdateMeshComponentProxyData::__anonb67d34c90102

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 21 · function

```
UE::DisplayCluster::MeshComponent::ImplUpdateMeshComponentProxyData::__anonb67d34c90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 21–32

```
20 Захват лямбды — [MeshComponentProxy = InMeshComponentProxy, NewProxyData]
23 Если (NewProxyData != nullptr)
25   Вызывает MeshComponentProxy->UpdateRHI_RenderThread(RHICmdList, NewProxyData)
26   Операция — delete NewProxyData
28 Иначе
30   Вызывает MeshComponentProxy->Release_RenderThread()
```

<a id="sym-799888"></a>

## UE::DisplayCluster::MeshComponent::ImplDeleteMeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 36 · function

```
void UE::DisplayCluster::MeshComponent::ImplDeleteMeshComponentProxy(const TSharedPtr<FDisplayClusterRender_MeshComponentProxy,ESPMode::ThreadSafe> & InMeshComponentProxy)
```

AST · строки 36–46

```
38 Если (InMeshComponentProxy.IsValid())
40   Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterRender_MeshComponentProxy_Delete)( [MeshComponentProxy = InMeshComponentProxy](FRHICommandListImmediate& RHICmdList) { MeshComponentProxy->Release_RenderThread(); })
```

<a id="sym-799889"></a>

## UE::DisplayCluster::MeshComponent::ImplDeleteMeshComponentProxy::__anonb67d34c90202

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 42 · function

```
UE::DisplayCluster::MeshComponent::ImplDeleteMeshComponentProxy::__anonb67d34c90202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [MeshComponentProxy = InMeshComponentProxy]
43 Вызывает MeshComponentProxy->Release_RenderThread()
```

<a id="sym-799890"></a>

## UE::DisplayCluster::MeshComponent::CanShowMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 49 · function

```
bool UE::DisplayCluster::MeshComponent::CanShowMsgOnce(const UStaticMesh * InStaticMesh)
```

AST · строки 49–63

```
52 Объявляет — static TArray<FString> MeshNamesInLog;
54 Объявляет — const FString InStaticMeshName = InStaticMesh->GetName();
55 Если (MeshNamesInLog.Find(InStaticMeshName) == INDEX_NONE)
57   Вызывает MeshNamesInLog.Add(InStaticMeshName)
59   Возвращает true
62 Возвращает false
```

<a id="sym-799891"></a>

## UE::DisplayCluster::MeshComponent::ImplGetStaticMeshLODResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 65 · function

```
const FStaticMeshLODResources * UE::DisplayCluster::MeshComponent::ImplGetStaticMeshLODResources(const UStaticMesh * InStaticMesh,int32 LODIndex=0)
```

AST · строки 65–96

```
67 Если (InStaticMesh != nullptr)
69   Если (InStaticMesh->bAllowCPUAccess == false)
71     Если (CanShowMsgOnce(InStaticMesh))
73       Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "If packaging this project, static mesh '%ls' requires its AllowCPUAccess flag to be enabled.", *InStaticMesh->GetName())
75     Ветка препроцессора — #if !WITH_EDITOR
77       Возвращает nullptr
82   Объявляет — const FStaticMeshRenderData* RenderData = InStaticMesh->GetRenderData();
83   Если (RenderData && !RenderData->LODResources.IsEmpty())
85     Объявляет — const FStaticMeshLODResources& StaticMeshLODResources = InStaticMesh->GetLODForExport(LODIndex);
87     Возвращает &StaticMeshLODResources
89   Иначе
89     Если (CanShowMsgOnce(InStaticMesh))
91       Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "Skipping static mesh '%ls': render data is unavailable (mesh may be unbuilt, cooked-out, or still streaming).", *InStaticMesh->GetName())
95 Возвращает nullptr
```

<a id="sym-799892"></a>

## UE::DisplayCluster::MeshComponent::ImplGetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 98 · function

```
const FStaticMeshLODResources * UE::DisplayCluster::MeshComponent::ImplGetStaticMeshComponentLODResources(const UStaticMeshComponent * InStaticMeshComponent,int32 LODIndex=0)
```

AST · строки 98–106

```
100 Если (InStaticMeshComponent != nullptr)
102   Возвращает ImplGetStaticMeshLODResources(InStaticMeshComponent->GetStaticMesh(), LODIndex)
105 Возвращает nullptr
```

<a id="sym-799893"></a>

## UE::DisplayCluster::MeshComponent::ImplGetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 108 · function

```
const FProcMeshSection * UE::DisplayCluster::MeshComponent::ImplGetProceduralMeshComponentSection(UProceduralMeshComponent * InProceduralMeshComponent,const int32 InSectionIndex)
```

AST · строки 108–116

```
110 Если (InProceduralMeshComponent != nullptr && InSectionIndex >= 0)
112   Возвращает InProceduralMeshComponent->GetProcMeshSection(InSectionIndex)
115 Возвращает nullptr
```

<a id="sym-799894"></a>

## FDisplayClusterRender_MeshComponent::FDisplayClusterRender_MeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 122 · function

```
FDisplayClusterRender_MeshComponent::FDisplayClusterRender_MeshComponent()
```

AST · строки 122–126

```
125 Записывает в MeshComponentProxyPtr значение MakeShared<FDisplayClusterRender_MeshComponentProxy, ESPMode::ThreadSafe>()
```

<a id="sym-799895"></a>

## FDisplayClusterRender_MeshComponent::~FDisplayClusterRender_MeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 128 · function

```
FDisplayClusterRender_MeshComponent::~FDisplayClusterRender_MeshComponent()
```

AST · строки 128–137

```
130 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
133 Вызывает ImplDeleteMeshComponentProxy(MeshComponentProxyPtr)
136 Вызывает MeshComponentProxyPtr.Reset()
```

<a id="sym-799896"></a>

## FDisplayClusterRender_MeshComponent::GetOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 139 · function

```
USceneComponent * FDisplayClusterRender_MeshComponent::GetOriginComponent() const
```

AST · строки 139–144

```
141 Вызывает check(IsInGameThread())
143 Возвращает OriginComponentRef.GetOrFindSceneComponent()
```

<a id="sym-799897"></a>

## FDisplayClusterRender_MeshComponent::SetGeometryFunc

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 146 · function

```
void FDisplayClusterRender_MeshComponent::SetGeometryFunc(const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc)
```

AST · строки 146–151

```
148 Вызывает check(IsInGameThread())
150 Записывает в DataFunc значение InDataFunc
```

<a id="sym-799898"></a>

## FDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 153 · function

```
IDisplayClusterRender_MeshComponentProxy * FDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread() const
```

AST · строки 153–158

```
155 Вызывает check(IsInRenderingThread())
157 Возвращает MeshComponentProxyPtr.Get()
```

<a id="sym-799899"></a>

## FDisplayClusterRender_MeshComponent::GetMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 160 · function

```
UMeshComponent * FDisplayClusterRender_MeshComponent::GetMeshComponent() const
```

AST · строки 160–175

```
162 Выбор ветви — switch (GetGeometrySource())
164   Ветка EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
165     Возвращает GetStaticMeshComponent()
167   Ветка EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
168     Возвращает GetProceduralMeshComponent()
170   Ветка default
171     Выходит из ближайшего цикла или switch — break;
174 Возвращает nullptr
```

<a id="sym-799900"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 177 · function

```
UStaticMeshComponent * FDisplayClusterRender_MeshComponent::GetStaticMeshComponent() const
```

AST · строки 177–187

```
179 Вызывает check(IsInGameThread())
181 Если (GeometrySource == EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef)
183   Возвращает StaticMeshComponentRef.GetOrFindStaticMeshComponent()
186 Возвращает nullptr
```

<a id="sym-799901"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 189 · function

```
const UStaticMesh * FDisplayClusterRender_MeshComponent::GetStaticMesh() const
```

AST · строки 189–197

```
191 Если (StaticMeshRef.IsValid() && !StaticMeshRef.IsStale())
193   Возвращает StaticMeshRef.Get()
196 Возвращает nullptr
```

<a id="sym-799902"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 199 · function

```
const FStaticMeshLODResources * FDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources(int32 InLODIndex) const
```

AST · строки 199–210

```
201 Вызывает check(IsInGameThread())
202 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
204 Если (GeometrySource == EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef)
206   Возвращает ImplGetStaticMeshComponentLODResources(StaticMeshComponentRef.GetOrFindStaticMeshComponent(), InLODIndex)
209 Возвращает nullptr
```

<a id="sym-799903"></a>

## FDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 212 · function

```
void FDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs(UStaticMeshComponent * InStaticMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent,int32 InLODIndex)
```

AST · строки 212–240

```
214 Вызывает check(IsInGameThread())
215 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
218 Вызывает OriginComponentRef.SetSceneComponent(InOriginComponent)
219 Вызывает StaticMeshComponentRef.SetStaticMeshComponentRef(InStaticMeshComponent)
220 Вызывает ProceduralMeshComponentRef.ResetProceduralMeshComponentRef()
222 Вызывает StaticMeshRef.Reset()
225 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
228 Объявляет — const FStaticMeshLODResources* StaticMeshLODResources = ImplGetStaticMeshComponentLODResources(InStaticMeshComponent, InLODIndex);
229 Если (StaticMeshLODResources != nullptr)
231   Объявляет — const FString SourceGeometryName = InStaticMeshComponent->GetFName().ToString();
233   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, DataFunc, *StaticMeshLODResources, InUVs))
235 Иначе
238   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799904"></a>

## FDisplayClusterRender_MeshComponent::GetProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 242 · function

```
UProceduralMeshComponent * FDisplayClusterRender_MeshComponent::GetProceduralMeshComponent() const
```

AST · строки 242–252

```
244 Вызывает check(IsInGameThread())
246 Если (GeometrySource == EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef)
248   Возвращает ProceduralMeshComponentRef.GetOrFindProceduralMeshComponent()
251 Возвращает nullptr
```

<a id="sym-799905"></a>

## FDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 254 · function

```
const FProcMeshSection * FDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection(const int32 InSectionIndex) const
```

AST · строки 254–265

```
256 Вызывает check(IsInGameThread())
257 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
259 Если (GeometrySource == EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef)
261   Возвращает ImplGetProceduralMeshComponentSection(ProceduralMeshComponentRef.GetOrFindProceduralMeshComponent(), InSectionIndex)
264 Возвращает nullptr
```

<a id="sym-799906"></a>

## FDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 267 · function

```
void FDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs(UProceduralMeshComponent * InProceduralMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent,const int32 InSectionIndex)
```

AST · строки 267–295

```
269 Вызывает check(IsInGameThread())
270 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
273 Вызывает OriginComponentRef.SetSceneComponent(InOriginComponent)
274 Вызывает StaticMeshComponentRef.ResetStaticMeshComponentRef()
275 Вызывает ProceduralMeshComponentRef.SetProceduralMeshComponentRef(InProceduralMeshComponent)
277 Вызывает StaticMeshRef.Reset()
280 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
283 Объявляет — const FProcMeshSection* ProcMeshSection = ImplGetProceduralMeshComponentSection(InProceduralMeshComponent, InSectionIndex);
284 Если (ProcMeshSection != nullptr)
286   Объявляет — const FString SourceGeometryName = InProceduralMeshComponent->GetFName().ToString();
288   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, DataFunc, *ProcMeshSection, InUVs))
290 Иначе
293   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799907"></a>

## FDisplayClusterRender_MeshComponent::AssignProceduralMeshSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 297 · function

```
void FDisplayClusterRender_MeshComponent::AssignProceduralMeshSection(const FProcMeshSection & InProcMeshSection,const FDisplayClusterMeshUVs & InUVs)
```

AST · строки 297–315

```
299 Вызывает check(IsInGameThread())
300 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
303 Вызывает OriginComponentRef.ResetSceneComponent()
304 Вызывает StaticMeshComponentRef.ResetStaticMeshComponentRef()
305 Вызывает ProceduralMeshComponentRef.ResetProceduralMeshComponentRef()
307 Вызывает StaticMeshRef.Reset()
310 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshSection
312 Объявляет — const FString SourceGeometryName(TEXT("ProcMeshSection"));
314 Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, DataFunc, InProcMeshSection, InUVs))
```

<a id="sym-799908"></a>

## FDisplayClusterRender_MeshComponent::AssignStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 317 · function

```
void FDisplayClusterRender_MeshComponent::AssignStaticMesh(const UStaticMesh * InStaticMesh,const FDisplayClusterMeshUVs & InUVs,int32 InLODIndex)
```

AST · строки 317–345

```
319 Вызывает check(IsInGameThread())
320 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
323 Вызывает OriginComponentRef.ResetSceneComponent()
324 Вызывает StaticMeshComponentRef.ResetStaticMeshComponentRef()
325 Вызывает ProceduralMeshComponentRef.ResetProceduralMeshComponentRef()
327 Записывает в StaticMeshRef значение InStaticMesh
330 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshAsset
333 Объявляет — const FStaticMeshLODResources* StaticMeshLODResources = ImplGetStaticMeshLODResources(InStaticMesh, InLODIndex);
334 Если (StaticMeshLODResources != nullptr)
336   Объявляет — const FString SourceGeometryName = InStaticMesh->GetFName().ToString();
338   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, DataFunc, *StaticMeshLODResources, InUVs))
340 Иначе
343   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799909"></a>

## FDisplayClusterRender_MeshComponent::AssignMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 347 · function

```
void FDisplayClusterRender_MeshComponent::AssignMeshGeometry(const FDisplayClusterRender_MeshGeometry * InMeshGeometry)
```

AST · строки 347–373

```
349 Вызывает check(IsInGameThread())
350 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
353 Вызывает OriginComponentRef.ResetSceneComponent()
354 Вызывает StaticMeshComponentRef.ResetStaticMeshComponentRef()
355 Вызывает ProceduralMeshComponentRef.ResetProceduralMeshComponentRef()
357 Вызывает StaticMeshRef.Reset()
360 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::MeshGeometry
362 Если (InMeshGeometry != nullptr)
364   Объявляет — const FString SourceGeometryName(TEXT("nDCRender_MeshGeometry"));
366   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, DataFunc, *InMeshGeometry))
368 Иначе
371   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799910"></a>

## FDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 375 · function

```
void FDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread(const FDisplayClusterRender_MeshGeometry * InMeshGeometry,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc) const
```

AST · строки 375–386

```
377 Вызывает check(IsInRenderingThread())
378 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
380 Если (InMeshGeometry != nullptr)
382   Объявляет — const FString SourceGeometryName(TEXT("nDCRender_MeshGeometry_RenderThread"));
384   Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, new FDisplayClusterRender_MeshComponentProxyData(SourceGeometryName, InDataFunc, *InMeshGeometry))
```

<a id="sym-799911"></a>

## FDisplayClusterRender_MeshComponent::ReleaseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 388 · function

```
void FDisplayClusterRender_MeshComponent::ReleaseMeshComponent()
```

AST · строки 388–404

```
390 Вызывает check(IsInGameThread())
391 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
394 Вызывает OriginComponentRef.ResetSceneComponent()
395 Вызывает StaticMeshComponentRef.ResetStaticMeshComponentRef()
396 Вызывает ProceduralMeshComponentRef.ResetProceduralMeshComponentRef()
398 Вызывает StaticMeshRef.Reset()
401 Записывает в GeometrySource значение EDisplayClusterRender_MeshComponentGeometrySource::Disabled
403 Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799912"></a>

## FDisplayClusterRender_MeshComponent::ReleaseProxyGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 406 · function

```
void FDisplayClusterRender_MeshComponent::ReleaseProxyGeometry()
```

AST · строки 406–413

```
408 Вызывает check(IsInGameThread())
409 Объявляет — using namespace UE::DisplayCluster::MeshComponent;
412 Вызывает ImplUpdateMeshComponentProxyData(MeshComponentProxyPtr, nullptr)
```

<a id="sym-799913"></a>

## FDisplayClusterRender_MeshComponent::EqualsMeshComponentName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 415 · function

```
bool FDisplayClusterRender_MeshComponent::EqualsMeshComponentName(const FName & InMeshComponentName) const
```

AST · строки 415–430

```
417 Вызывает check(IsInGameThread())
419 Выбор ветви — switch (GeometrySource)
421   Ветка EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
422     Возвращает StaticMeshComponentRef.IsEqualsComponentName(InMeshComponentName)
423   Ветка EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
424     Возвращает ProceduralMeshComponentRef.IsEqualsComponentName(InMeshComponentName)
425   Ветка default
426     Выходит из ближайшего цикла или switch — break;
429 Возвращает false
```

<a id="sym-799914"></a>

## FDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 432 · function

```
bool FDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty() const
```

AST · строки 432–447

```
434 Вызывает check(IsInGameThread())
436 Выбор ветви — switch (GeometrySource)
438   Ветка EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
439     Возвращает StaticMeshComponentRef.IsStaticMeshGeometryDirty()
440   Ветка EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
441     Возвращает ProceduralMeshComponentRef.IsProceduralMeshGeometryDirty()
442   Ветка default
443     Выходит из ближайшего цикла или switch — break;
446 Возвращает false
```

<a id="sym-799915"></a>

## FDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 449 · function

```
void FDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty() const
```

AST · строки 449–464

```
451 Вызывает check(IsInGameThread())
453 Выбор ветви — switch (GeometrySource)
455   Ветка EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
456     Вызывает StaticMeshComponentRef.MarkStaticMeshGeometryDirty()
457     Выходит из ближайшего цикла или switch — break;
458   Ветка EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
459     Вызывает ProceduralMeshComponentRef.MarkProceduralMeshGeometryDirty()
460     Выходит из ближайшего цикла или switch — break;
461   Ветка default
462     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799916"></a>

## FDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 466 · function

```
void FDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty() const
```

AST · строки 466–481

```
468 Вызывает check(IsInGameThread())
470 Выбор ветви — switch (GeometrySource)
472   Ветка EDisplayClusterRender_MeshComponentGeometrySource::StaticMeshComponentRef
473     Вызывает StaticMeshComponentRef.ResetStaticMeshGeometryDirty()
474     Выходит из ближайшего цикла или switch — break;
475   Ветка EDisplayClusterRender_MeshComponentGeometrySource::ProceduralMeshComponentRef
476     Вызывает ProceduralMeshComponentRef.ResetProceduralMeshGeometryDirty()
477     Выходит из ближайшего цикла или switch — break;
478   Ветка default
479     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799917"></a>

## FDisplayClusterRender_MeshComponent::GetGeometrySource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.cpp, строка 483 · function

```
EDisplayClusterRender_MeshComponentGeometrySource FDisplayClusterRender_MeshComponent::GetGeometrySource() const
```

AST · строки 483–488

```
485 Вызывает check(IsInGameThread())
487 Возвращает GeometrySource
```

<a id="sym-799918"></a>

## FDisplayClusterRender_MeshComponent::FDisplayClusterRender_MeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 17 · prototype

```
FDisplayClusterRender_MeshComponent::FDisplayClusterRender_MeshComponent()
```

[Разбор связанной реализации](symbols-0800.md#sym-799894)

<a id="sym-799919"></a>

## FDisplayClusterRender_MeshComponent::~FDisplayClusterRender_MeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 18 · prototype

```
FDisplayClusterRender_MeshComponent::~FDisplayClusterRender_MeshComponent()
```

[Разбор связанной реализации](symbols-0800.md#sym-799895)

<a id="sym-799920"></a>

## FDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 21 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignStaticMeshComponentRefs(UStaticMeshComponent * InStaticMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent=nullptr,int32 InLODIndex=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799903)

<a id="sym-799921"></a>

## FDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 22 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignProceduralMeshComponentRefs(UProceduralMeshComponent * InProceduralMeshComponent,const FDisplayClusterMeshUVs & InUVs,USceneComponent * InOriginComponent=nullptr,const int32 InSectionIndex=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799906)

<a id="sym-799922"></a>

## FDisplayClusterRender_MeshComponent::AssignProceduralMeshSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 23 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignProceduralMeshSection(const FProcMeshSection & InProcMeshSection,const FDisplayClusterMeshUVs & InUVs)
```

[Разбор связанной реализации](symbols-0800.md#sym-799907)

<a id="sym-799923"></a>

## FDisplayClusterRender_MeshComponent::AssignStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 24 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignStaticMesh(const UStaticMesh * InStaticMesh,const FDisplayClusterMeshUVs & InUVs,int32 InLODIndex=0)
```

[Разбор связанной реализации](symbols-0800.md#sym-799908)

<a id="sym-799924"></a>

## FDisplayClusterRender_MeshComponent::AssignMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 25 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignMeshGeometry(const FDisplayClusterRender_MeshGeometry * InMeshGeometry)
```

[Разбор связанной реализации](symbols-0800.md#sym-799909)

<a id="sym-799925"></a>

## FDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 27 · prototype

```
void FDisplayClusterRender_MeshComponent::AssignMeshGeometry_RenderThread(const FDisplayClusterRender_MeshGeometry * InMeshGeometry,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799910)

<a id="sym-799926"></a>

## FDisplayClusterRender_MeshComponent::ReleaseMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 29 · prototype

```
void FDisplayClusterRender_MeshComponent::ReleaseMeshComponent()
```

[Разбор связанной реализации](symbols-0800.md#sym-799911)

<a id="sym-799927"></a>

## FDisplayClusterRender_MeshComponent::ReleaseProxyGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 30 · prototype

```
void FDisplayClusterRender_MeshComponent::ReleaseProxyGeometry()
```

[Разбор связанной реализации](symbols-0800.md#sym-799912)

<a id="sym-799928"></a>

## FDisplayClusterRender_MeshComponent::GetOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 32 · prototype

```
USceneComponent * FDisplayClusterRender_MeshComponent::GetOriginComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799896)

<a id="sym-799929"></a>

## FDisplayClusterRender_MeshComponent::GetMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 33 · prototype

```
UMeshComponent * FDisplayClusterRender_MeshComponent::GetMeshComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799899)

<a id="sym-799930"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 34 · prototype

```
UStaticMeshComponent * FDisplayClusterRender_MeshComponent::GetStaticMeshComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799900)

<a id="sym-799931"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 35 · prototype

```
const UStaticMesh * FDisplayClusterRender_MeshComponent::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799901)

<a id="sym-799932"></a>

## FDisplayClusterRender_MeshComponent::GetProceduralMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 36 · prototype

```
UProceduralMeshComponent * FDisplayClusterRender_MeshComponent::GetProceduralMeshComponent() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799904)

<a id="sym-799933"></a>

## FDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 37 · prototype

```
const FStaticMeshLODResources * FDisplayClusterRender_MeshComponent::GetStaticMeshComponentLODResources(int32 InLODIndex=0) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799902)

<a id="sym-799934"></a>

## FDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 38 · prototype

```
const FProcMeshSection * FDisplayClusterRender_MeshComponent::GetProceduralMeshComponentSection(const int32 SectionIndex=0) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799905)

<a id="sym-799935"></a>

## FDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 40 · prototype

```
IDisplayClusterRender_MeshComponentProxy * FDisplayClusterRender_MeshComponent::GetMeshComponentProxy_RenderThread() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799898)

<a id="sym-799936"></a>

## FDisplayClusterRender_MeshComponent::SetGeometryFunc

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 42 · prototype

```
void FDisplayClusterRender_MeshComponent::SetGeometryFunc(const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc)
```

[Разбор связанной реализации](symbols-0800.md#sym-799897)

<a id="sym-799937"></a>

## FDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 44 · prototype

```
bool FDisplayClusterRender_MeshComponent::IsMeshComponentRefGeometryDirty() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799914)

<a id="sym-799938"></a>

## FDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 45 · prototype

```
void FDisplayClusterRender_MeshComponent::MarkMeshComponentRefGeometryDirty() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799915)

<a id="sym-799939"></a>

## FDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 46 · prototype

```
void FDisplayClusterRender_MeshComponent::ResetMeshComponentRefGeometryDirty() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799916)

<a id="sym-799940"></a>

## FDisplayClusterRender_MeshComponent::EqualsMeshComponentName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 47 · prototype

```
bool FDisplayClusterRender_MeshComponent::EqualsMeshComponentName(const FName & InMeshComponentName) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799913)

<a id="sym-799941"></a>

## FDisplayClusterRender_MeshComponent::GetGeometrySource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponent.h, строка 49 · prototype

```
EDisplayClusterRender_MeshComponentGeometrySource FDisplayClusterRender_MeshComponent::GetGeometrySource() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799917)

<a id="sym-799942"></a>

## FDisplayClusterRender_MeshComponentProxy::FDisplayClusterRender_MeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 15 · function

```
FDisplayClusterRender_MeshComponentProxy::FDisplayClusterRender_MeshComponentProxy()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-799943"></a>

## FDisplayClusterRender_MeshComponentProxy::~FDisplayClusterRender_MeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 18 · function

```
FDisplayClusterRender_MeshComponentProxy::~FDisplayClusterRender_MeshComponentProxy()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ImplRelease()
```

<a id="sym-799944"></a>

## FDisplayClusterRender_MeshComponentProxy::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 23 · function

```
void FDisplayClusterRender_MeshComponentProxy::Release_RenderThread()
```

AST · строки 23–28

```
25 Вызывает check(IsInRenderingThread())
27 Вызывает ImplRelease()
```

<a id="sym-799945"></a>

## FDisplayClusterRender_MeshComponentProxy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 30 · function

```
void FDisplayClusterRender_MeshComponentProxy::ImplRelease()
```

AST · строки 30–37

```
32 Вызывает VertexBufferRHI.SafeRelease()
33 Вызывает IndexBufferRHI.SafeRelease()
35 Записывает в NumTriangles значение 0
36 Записывает в NumVertices значение 0
```

<a id="sym-799946"></a>

## FDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 39 · function

```
bool FDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread() const
```

AST · строки 39–44

```
41 Вызывает check(IsInRenderingThread())
43 Возвращает NumTriangles > 0 && NumVertices > 0 && VertexBufferRHI.IsValid() && IndexBufferRHI.IsValid()
```

<a id="sym-799947"></a>

## FDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 46 · function

```
bool FDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread(FRHICommandListImmediate & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

AST · строки 46–55

```
48 Если (IsEnabled_RenderThread())
50   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GDisplayClusterMeshVertexDeclaration.VertexDeclarationRHI
51   Возвращает true
54 Возвращает false
```

<a id="sym-799948"></a>

## FDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 57 · function

```
bool FDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 57–68

```
59 Если (IsEnabled_RenderThread())
62   Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
63   Вызывает RHICmdList.DrawIndexedPrimitive(IndexBufferRHI, 0, 0, NumVertices, 0, NumTriangles, 1)
64   Возвращает true
67 Возвращает false
```

<a id="sym-799949"></a>

## FDisplayClusterRender_MeshComponentProxy::UpdateRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.cpp, строка 70 · function

```
void FDisplayClusterRender_MeshComponentProxy::UpdateRHI_RenderThread(FRHICommandListImmediate & RHICmdList,FDisplayClusterRender_MeshComponentProxyData * InMeshData)
```

AST с фрагментами · строки 70–120

```
72 Вызывает check(IsInRenderingThread())
74 Вызывает ImplRelease()
76 Если (InMeshData && InMeshData->IsValid())
78   Записывает в NumTriangles значение InMeshData->GetNumTriangles()
79   Записывает в NumVertices значение InMeshData->GetNumVertices()
81   Объявляет — EBufferUsageFlags Usage = BUF_ShaderResource | BUF_Static;
85   Объявляет — size_t VertexDataSize = sizeof(FDisplayClusterMeshVertexType) * NumVertices;
86   Если (VertexDataSize == 0)
88     Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "MeshComponent has a vertex size of 0, please make sure a mesh is assigned.")
92   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("DisplayClusterRender_MeshComponentProxy_VertexBuffer"), VertexDataSize) .AddUsage(Usage) .SetInitActionInitializer() .DetermineInitialState();
98   Объявляет — TRHIBufferInitializer<FDisplayClusterMeshVertexType> DestVertexData = RHICmdList.CreateBufferInitializer(CreateDesc);
100   Объявляет — const FDisplayClusterMeshVertex* SrcVertexData = InMeshData->GetVertexData().GetData();
101   Цикл — for (uint32 VertexIdx = 0; VertexIdx < NumVertices; VertexIdx++)
103     Вызывает DestVertexData[VertexIdx].SetVertexData(SrcVertexData[VertexIdx])
107   Записывает в VertexBufferRHI значение DestVertexData.Finalize()
112   Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray( RHICmdList, TEXT("DisplayClusterRender_MeshComponentProxy_VertexBuffer"), Usage, MakeConstArrayView(InMeshData->GetIndexData()) )
```

<a id="sym-799950"></a>

## FDisplayClusterRender_MeshComponentProxy::FDisplayClusterRender_MeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 11 · prototype

```
FDisplayClusterRender_MeshComponentProxy::FDisplayClusterRender_MeshComponentProxy()
```

[Разбор связанной реализации](symbols-0800.md#sym-799942)

<a id="sym-799951"></a>

## FDisplayClusterRender_MeshComponentProxy::~FDisplayClusterRender_MeshComponentProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 12 · prototype

```
FDisplayClusterRender_MeshComponentProxy::~FDisplayClusterRender_MeshComponentProxy()
```

[Разбор связанной реализации](symbols-0800.md#sym-799943)

<a id="sym-799952"></a>

## FDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 15 · prototype

```
bool FDisplayClusterRender_MeshComponentProxy::IsEnabled_RenderThread() const
```

[Разбор связанной реализации](symbols-0800.md#sym-799946)

<a id="sym-799953"></a>

## FDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 16 · prototype

```
bool FDisplayClusterRender_MeshComponentProxy::BeginRender_RenderThread(FRHICommandListImmediate & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799947)

<a id="sym-799954"></a>

## FDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 17 · prototype

```
bool FDisplayClusterRender_MeshComponentProxy::FinishRender_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0800.md#sym-799948)

<a id="sym-799955"></a>

## FDisplayClusterRender_MeshComponentProxy::UpdateRHI_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 19 · prototype

```
void FDisplayClusterRender_MeshComponentProxy::UpdateRHI_RenderThread(FRHICommandListImmediate & RHICmdList,class FDisplayClusterRender_MeshComponentProxyData * InMeshData)
```

[Разбор связанной реализации](symbols-0800.md#sym-799949)

<a id="sym-799956"></a>

## FDisplayClusterRender_MeshComponentProxy::Release_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 20 · prototype

```
void FDisplayClusterRender_MeshComponentProxy::Release_RenderThread()
```

[Разбор связанной реализации](symbols-0800.md#sym-799944)

<a id="sym-799957"></a>

## FDisplayClusterRender_MeshComponentProxy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxy.h, строка 23 · prototype

```
void FDisplayClusterRender_MeshComponentProxy::ImplRelease()
```

[Разбор связанной реализации](symbols-0800.md#sym-799945)

<a id="sym-799958"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 15 · function

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FStaticMeshLODResources & InStaticMeshLODResource,const FDisplayClusterMeshUVs & InUVs)
```

AST · строки 15–45

```
16 Инициализирует — : SourceGeometryName(InSourceGeometryName)
18 Вызывает check(IsInGameThread())
20 Объявляет — const FPositionVertexBuffer& PositionBuffer = InStaticMeshLODResource.VertexBuffers.PositionVertexBuffer;
21 Объявляет — const FStaticMeshVertexBuffer& VertexBuffer = InStaticMeshLODResource.VertexBuffers.StaticMeshVertexBuffer;
22 Объявляет — const FRawStaticIndexBuffer& IndexBuffer = InStaticMeshLODResource.IndexBuffer;
25 Объявляет — const int32 NumTexCoords = InStaticMeshLODResource.GetNumTexCoords();
29 Объявляет — const int32 BaseUVIndex = InUVs.GetSourceGeometryUVIndex(FDisplayClusterMeshUVs::ERemapTarget::Base, NumTexCoords, 0);
32 Объявляет — const int32 ChromakeyUVIndex = InUVs.GetSourceGeometryUVIndex(FDisplayClusterMeshUVs::ERemapTarget::Chromakey, NumTexCoords, 1);
34 Вызывает IndexBuffer.GetCopy(IndexData)
36 Вызывает VertexData.AddZeroed(PositionBuffer.GetNumVertices())
37 Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexData.Num(); VertexIdx++)
39   Записывает в VertexData[VertexIdx].Position значение FVector4(FVector(PositionBuffer.VertexPosition(VertexIdx)))
40   Записывает в VertexData[VertexIdx].UV значение FVector2D(VertexBuffer.GetVertexUV(VertexIdx, BaseUVIndex))
41   Записывает в VertexData[VertexIdx].UV_Chromakey значение FVector2D(VertexBuffer.GetVertexUV(VertexIdx, ChromakeyUVIndex))
44 Вызывает UpdateData(InDataFunc)
```

<a id="sym-799959"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 47 · function

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FProcMeshSection & InProcMeshSection,const FDisplayClusterMeshUVs & InUVs)
```

AST · строки 47–124

```
48 Инициализирует — : SourceGeometryName(InSourceGeometryName)
50 Если (InUVs[FDisplayClusterMeshUVs::ERemapTarget::Base] > 3)
53   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "MeshComponentProxyData('%ls'): Base UVIndex value '%d' is invalid - ProceduralMesh support range 0..3", *SourceGeometryName, InUVs[FDisplayClusterMeshUVs::ERemapTarget::Base])
56 Если (InUVs[FDisplayClusterMeshUVs::ERemapTarget::Chromakey] > 3)
59   Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "MeshComponentProxyData('%ls'): Chromakey UVIndex value '%d' is invalid - ProceduralMesh support range 0..3", *SourceGeometryName, InUVs[FDisplayClusterMeshUVs::ERemapTarget::Chromakey])
64 Объявляет — const int32 NumTexCoords = 4;
67 Объявляет — const int32 BaseUVIndex = InUVs.GetSourceGeometryUVIndex(FDisplayClusterMeshUVs::ERemapTarget::Base, NumTexCoords, 0);
70 Объявляет — const int32 ChromakeyUVIndex = InUVs.GetSourceGeometryUVIndex(FDisplayClusterMeshUVs::ERemapTarget::Chromakey, NumTexCoords, 0);
72 Вызывает VertexData.AddZeroed(InProcMeshSection.ProcVertexBuffer.Num())
73 Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexData.Num(); VertexIdx++)
75   Объявляет — const FProcMeshVertex& InVertex = InProcMeshSection.ProcVertexBuffer[VertexIdx];
77   Записывает в VertexData[VertexIdx].Position значение InVertex.Position
80   Выбор ветви — switch (BaseUVIndex)
82     Ветка default
83     Ветка 0
84       Записывает в VertexData[VertexIdx].UV значение InVertex.UV0
85       Выходит из ближайшего цикла или switch — break;
86     Ветка 1
87       Записывает в VertexData[VertexIdx].UV значение InVertex.UV1
88       Выходит из ближайшего цикла или switch — break;
89     Ветка 2
90       Записывает в VertexData[VertexIdx].UV значение InVertex.UV2
91       Выходит из ближайшего цикла или switch — break;
92     Ветка 3
93       Записывает в VertexData[VertexIdx].UV значение InVertex.UV3
94       Выходит из ближайшего цикла или switch — break;
98   Выбор ветви — switch (ChromakeyUVIndex)
100     Ветка default
101     Ветка 0
102       Записывает в VertexData[VertexIdx].UV_Chromakey значение InVertex.UV0
103       Выходит из ближайшего цикла или switch — break;
104     Ветка 1
105       Записывает в VertexData[VertexIdx].UV_Chromakey значение InVertex.UV1
106       Выходит из ближайшего цикла или switch — break;
107     Ветка 2
108       Записывает в VertexData[VertexIdx].UV_Chromakey значение InVertex.UV2
109       Выходит из ближайшего цикла или switch — break;
110     Ветка 3
111       Записывает в VertexData[VertexIdx].UV_Chromakey значение InVertex.UV3
112       Выходит из ближайшего цикла или switch — break;
116 Объявляет — int32 IndexDataIt = 0;
117 Вызывает IndexData.AddZeroed(InProcMeshSection.ProcIndexBuffer.Num())
118 Перебор — for (const uint32& ProcIndexBufferIt : InProcMeshSection.ProcIndexBuffer)
120   Записывает в IndexData[IndexDataIt++] значение ProcIndexBufferIt
123 Вызывает UpdateData(InDataFunc)
```

<a id="sym-799960"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 126 · function

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FDisplayClusterRender_MeshGeometry & InMeshGeometry)
```

AST · строки 126–147

```
127 Инициализирует — : SourceGeometryName(InSourceGeometryName)
129 Объявляет — bool bUseChromakeyUV = InMeshGeometry.ChromakeyUV.Num() > 0;
131 Вызывает VertexData.AddZeroed(InMeshGeometry.Vertices.Num())
132 Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexData.Num(); VertexIdx++)
134   Записывает в VertexData[VertexIdx].Position значение InMeshGeometry.Vertices[VertexIdx]
135   Записывает в VertexData[VertexIdx].UV значение InMeshGeometry.UV[VertexIdx]
136   Записывает в VertexData[VertexIdx].UV_Chromakey значение bUseChromakeyUV ? InMeshGeometry.ChromakeyUV[VertexIdx] : InMeshGeometry.UV[VertexIdx]
139 Объявляет — int32 IndexDataIt = 0;
140 Вызывает IndexData.AddZeroed(InMeshGeometry.Triangles.Num())
141 Перебор — for (const int32& MeshGeometryIt : InMeshGeometry.Triangles)
143   Записывает в IndexData[IndexDataIt++] значение (uint32)MeshGeometryIt
146 Вызывает UpdateData(InDataFunc)
```

<a id="sym-799961"></a>

## FDisplayClusterRender_MeshComponentProxyData::UpdateData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 149 · function

```
void FDisplayClusterRender_MeshComponentProxyData::UpdateData(const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc)
```

AST · строки 149–184

```
151 Если (IndexData.Num() > 0 && VertexData.Num() > 0)
153   Выбор ветви — switch (InDataFunc)
155     Ветка EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace
157       Вызывает ImplNormalizeToScreenSpace()
158       Вызывает ImplRemoveInvisibleFaces()
159       Выходит из ближайшего цикла или switch — break;
161     Ветка default
162     Ветка EDisplayClusterRender_MeshComponentProxyDataFunc::Disabled
163       Выходит из ближайшего цикла или switch — break;
167 Если (IndexData.Num() > 0 && VertexData.Num() > 0)
169   Записывает в NumTriangles значение IndexData.Num() / 3
170   Записывает в NumVertices значение VertexData.Num()
172 Иначе
174   Вызывает IndexData.Empty()
175   Вызывает VertexData.Empty()
176   Записывает в NumTriangles значение 0
177   Записывает в NumVertices значение 0
180 Если (!IsValid())
182   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshComponentProxyData::UpdateData('%ls') Invalid mesh - ignored", *SourceGeometryName)
```

<a id="sym-799962"></a>

## FDisplayClusterRender_MeshComponentProxyData::ImplNormalizeToScreenSpace

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 186 · function

```
void FDisplayClusterRender_MeshComponentProxyData::ImplNormalizeToScreenSpace()
```

AST · строки 186–259

```
188 Объявляет — FBox AABBox(FVector(FLT_MAX, FLT_MAX, FLT_MAX), FVector(-FLT_MAX, -FLT_MAX, -FLT_MAX));
190 Перебор — for (const FDisplayClusterMeshVertex& MeshVertexIt : VertexData)
192   Объявляет — const FVector4& Vertex = MeshVertexIt.Position;
194   Записывает в AABBox.Min.X значение FMath::Min(AABBox.Min.X, Vertex.X)
195   Записывает в AABBox.Min.Y значение FMath::Min(AABBox.Min.Y, Vertex.Y)
196   Записывает в AABBox.Min.Z значение FMath::Min(AABBox.Min.Z, Vertex.Z)
198   Записывает в AABBox.Max.X значение FMath::Max(AABBox.Max.X, Vertex.X)
199   Записывает в AABBox.Max.Y значение FMath::Max(AABBox.Max.Y, Vertex.Y)
200   Записывает в AABBox.Max.Z значение FMath::Max(AABBox.Max.Z, Vertex.Z)
204 Объявляет — FVector Size( (AABBox.Max.X - AABBox.Min.X), (AABBox.Max.Y - AABBox.Min.Y), (AABBox.Max.Z - AABBox.Min.Z) );
210 Объявляет — bool bIsValidMeshAxis = true;
213 Если (FMath::Abs(Size.Y) <= KINDA_SMALL_NUMBER)
215   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshComponentProxyData::NormalizeToScreenSpace('%ls'): The Y axis is used in screen space as 'x' and the distance cannot be zero.", *SourceGeometryName)
216   Записывает в bIsValidMeshAxis значение false
219 Если (FMath::Abs(Size.Z) <= KINDA_SMALL_NUMBER)
221   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshComponentProxyData::NormalizeToScreenSpace('%ls'): The Z axis is used in screen space as 'y' and the distance cannot be zero.", *SourceGeometryName)
222   Записывает в bIsValidMeshAxis значение false
225 Если (bIsValidMeshAxis)
228   Объявляет — FVector ScreenSize(FMath::Max(Size.Z, Size.Y), FMath::Min(Size.Z, Size.Y), 0);
229   Объявляет — double AspectRatio = ScreenSize.X / ScreenSize.Y;
230   Если (AspectRatio > 10)
233     Вызывает UE_LOGF(LogDisplayClusterRender, Warning, "MeshComponentProxyData::NormalizeToScreenSpace('%ls'): Aspect ratio is to big '%f'- <%f,%f>", *SourceGeometryName, AspectRatio, ScreenSize.X, ScreenSize.Y)
237 Если (!bIsValidMeshAxis)
240   Вызывает IndexData.Empty()
241   Вызывает VertexData.Empty()
242   Записывает в NumTriangles значение 0
243   Записывает в NumVertices значение 0
245   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshComponentProxyData::NormalizeToScreenSpace('%ls') Invalid mesh. Expected mesh axis: Z=UP(screen Y), Y=RIGHT(screen X), X=NotUsed", *SourceGeometryName)
246   Завершает вызов без значения
249 Объявляет — FVector Scale(0, 1.f / Size.Y, 1.f / Size.Z);
250 Перебор — for (FDisplayClusterMeshVertex& MeshVertexIt : VertexData)
252   Объявляет — FVector4& Vertex = MeshVertexIt.Position;
254   Объявляет — const float X = (Vertex.Y - AABBox.Min.Y) * Scale.Y;
255   Объявляет — const float Y = (Vertex.Z - AABBox.Min.Z) * Scale.Z;
257   Записывает в Vertex значение FVector4(X, Y, 0)
```

<a id="sym-799963"></a>

## FDisplayClusterRender_MeshComponentProxyData::ImplRemoveInvisibleFaces

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 261 · function

```
void FDisplayClusterRender_MeshComponentProxyData::ImplRemoveInvisibleFaces()
```

AST · строки 261–300

```
267 Объявляет — TArray<uint32> VisibleIndexData;
268 Объявляет — int32 RemovedFacesNum = 0;
269 Объявляет — const int32 FacesNum = IndexData.Num() / 3;
270 Цикл — for (int32 Face = 0; Face < FacesNum; ++Face)
272   Если (IsFaceVisible(Face))
274     Объявляет — const uint32 FaceIdx0 = IndexData[Face * 3 + 0];
275     Объявляет — const uint32 FaceIdx1 = IndexData[Face * 3 + 1];
276     Объявляет — const uint32 FaceIdx2 = IndexData[Face * 3 + 2];
278     Вызывает VisibleIndexData.Add(FaceIdx0)
279     Вызывает VisibleIndexData.Add(FaceIdx1)
280     Вызывает VisibleIndexData.Add(FaceIdx2)
282   Иначе
284     Операция — RemovedFacesNum++
288 Вызывает IndexData.Empty()
289 Вызывает IndexData.Append(VisibleIndexData)
291 Если (IndexData.Num() == 0)
293   Вызывает VertexData.Empty()
296 Если (RemovedFacesNum)
298   Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshComponentProxyData::RemoveInvisibleFaces('%ls') Removed %d/%d faces", *SourceGeometryName, RemovedFacesNum, FacesNum)
```

<a id="sym-799964"></a>

## FDisplayClusterRender_MeshComponentProxyData::IsFaceVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 302 · function

```
bool FDisplayClusterRender_MeshComponentProxyData::IsFaceVisible(int32 Face)
```

AST · строки 302–309

```
304 Объявляет — const int32 FaceIdx0 = IndexData[Face * 3 + 0];
305 Объявляет — const int32 FaceIdx1 = IndexData[Face * 3 + 1];
306 Объявляет — const int32 FaceIdx2 = IndexData[Face * 3 + 2];
308 Возвращает IsUVVisible(FaceIdx0) && IsUVVisible(FaceIdx1) && IsUVVisible(FaceIdx2)
```

<a id="sym-799965"></a>

## FDisplayClusterRender_MeshComponentProxyData::IsUVVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.cpp, строка 311 · function

```
bool FDisplayClusterRender_MeshComponentProxyData::IsUVVisible(int32 UVIndex)
```

AST · строки 311–316

```
313 Возвращает ( VertexData[UVIndex].UV.X >= 0.f && VertexData[UVIndex].UV.X <= 1.f && VertexData[UVIndex].UV.Y >= 0.f && VertexData[UVIndex].UV.Y <= 1.f)
```

<a id="sym-799966"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 23 · prototype

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FStaticMeshLODResources & InStaticMeshLODResource,const FDisplayClusterMeshUVs & InUVs)
```

[Разбор связанной реализации](symbols-0800.md#sym-799958)

Комментарий исходника

```
Initialize geometry data from static mesh geometry

@param InDataFunc              - Geometry function type
@param InStaticMeshLODResource - Source of geometry
@param InUVs                   - Map source geometry UVs to DCMeshComponent UVs
```

<a id="sym-799967"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 32 · prototype

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FProcMeshSection & InProcMeshSection,const FDisplayClusterMeshUVs & InUVs)
```

[Разбор связанной реализации](symbols-0800.md#sym-799959)

Комментарий исходника

```
Initialize geometry data from procedural mesh geometry

@param InDataFunc        - Geometry function type
@param InProcMeshSection - Source of geometry
@param InUVs             - Map source geometry UVs to DCMeshComponent UVs
```

<a id="sym-799968"></a>

## FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 40 · prototype

```
FDisplayClusterRender_MeshComponentProxyData::FDisplayClusterRender_MeshComponentProxyData(const FString & InSourceGeometryName,const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc,const FDisplayClusterRender_MeshGeometry & InMeshGeometry)
```

[Разбор связанной реализации](symbols-0800.md#sym-799960)

Комментарий исходника

```
Initialize geometry data from nDisplay geometry container

@param InDataFunc     - Geometry function type
@param InMeshGeometry - Source of geometry
```

<a id="sym-799969"></a>

## FDisplayClusterRender_MeshComponentProxyData::GetIndexData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 42 · function

```
const TArray<uint32> & FDisplayClusterRender_MeshComponentProxyData::GetIndexData() const
```

Границы Ctags · строки 42–43

```
43 Возвращает IndexData
```

<a id="sym-799970"></a>

## FDisplayClusterRender_MeshComponentProxyData::GetVertexData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 45 · function

```
const TArray<FDisplayClusterMeshVertex> & FDisplayClusterRender_MeshComponentProxyData::GetVertexData() const
```

Границы Ctags · строки 45–46

```
46 Возвращает VertexData
```

<a id="sym-799971"></a>

## FDisplayClusterRender_MeshComponentProxyData::GetNumTriangles

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 48 · function

```
uint32 FDisplayClusterRender_MeshComponentProxyData::GetNumTriangles() const
```

AST · строки 48–49

```
49 Возвращает NumTriangles
```

<a id="sym-799972"></a>

## FDisplayClusterRender_MeshComponentProxyData::GetNumVertices

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 51 · function

```
uint32 FDisplayClusterRender_MeshComponentProxyData::GetNumVertices() const
```

AST · строки 51–52

```
52 Возвращает NumVertices
```

<a id="sym-799973"></a>

## FDisplayClusterRender_MeshComponentProxyData::IsValid

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 54 · function

```
bool FDisplayClusterRender_MeshComponentProxyData::IsValid() const
```

AST · строки 54–57

```
56 Возвращает NumTriangles > 0 && NumVertices > 0 && IndexData.Num() > 0 && VertexData.Num() > 0
```

<a id="sym-799974"></a>

## FDisplayClusterRender_MeshComponentProxyData::UpdateData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 65 · prototype

```
void FDisplayClusterRender_MeshComponentProxyData::UpdateData(const EDisplayClusterRender_MeshComponentProxyDataFunc InDataFunc)
```

[Разбор связанной реализации](symbols-0800.md#sym-799961)

Комментарий исходника

```
Update geometry data with specified func

@param InDataFunc     - Geometry function type
```

<a id="sym-799975"></a>

## FDisplayClusterRender_MeshComponentProxyData::ImplNormalizeToScreenSpace

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 71 · prototype

```
void FDisplayClusterRender_MeshComponentProxyData::ImplNormalizeToScreenSpace()
```

[Разбор связанной реализации](symbols-0800.md#sym-799962)

Комментарий исходника

```
Normalize geometry points to screen space
[OutputRemapScreenSpace]
```

<a id="sym-799976"></a>

## FDisplayClusterRender_MeshComponentProxyData::ImplRemoveInvisibleFaces

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 77 · prototype

```
void FDisplayClusterRender_MeshComponentProxyData::ImplRemoveInvisibleFaces()
```

[Разбор связанной реализации](symbols-0800.md#sym-799963)

Комментарий исходника

```
Visual check: remove faces with UV off-screen
[OutputRemapScreenSpace]
```

<a id="sym-799977"></a>

## FDisplayClusterRender_MeshComponentProxyData::IsFaceVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 80 · prototype

```
bool FDisplayClusterRender_MeshComponentProxyData::IsFaceVisible(int32 Face)
```

[Разбор связанной реализации](symbols-0800.md#sym-799964)

<a id="sym-799978"></a>

## FDisplayClusterRender_MeshComponentProxyData::IsUVVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshComponentProxyData.h, строка 81 · prototype

```
bool FDisplayClusterRender_MeshComponentProxyData::IsUVVisible(int32 UVIndex)
```

[Разбор связанной реализации](symbols-0800.md#sym-799965)

<a id="sym-799979"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::FDisplayCluster_MeshGeometryLoaderOBJ

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 31 · function

```
FDisplayCluster_MeshGeometryLoaderOBJ::FDisplayCluster_MeshGeometryLoaderOBJ(FDisplayClusterRender_MeshGeometry & InTarget,bool bInImportVertexNormal=false)
```

AST · строки 31–34

```
32 Инициализирует — : bImportVertexNormal(bInImportVertexNormal) , Target(InTarget)
34 Пустое тело функции.
```

<a id="sym-799980"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::Load

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 36 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::Load(const FString & FullPathFileName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799994)

<a id="sym-799981"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::CreateFromFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 39 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::CreateFromFile(const FString & FullPathFileName)
```

[Разбор связанной реализации](symbols-0800.md#sym-799995)

<a id="sym-799982"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ParseLine

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 43 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ParseLine(const FString & Line)
```

[Разбор связанной реализации](symbols-0800.md#sym-799997)

Комментарий исходника

```
Obj file parser:
```

<a id="sym-799983"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 44 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertex(const FString & Line)
```

[Разбор связанной реализации](symbols-0800.md#sym-799998)

<a id="sym-799984"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertexNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 45 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertexNormal(const FString & Line)
```

[Разбор связанной реализации](symbols-0800.md#sym-799999)

<a id="sym-799985"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractUV

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 46 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractUV(const FString & Line)
```

[Разбор связанной реализации](symbols-0800.md#sym-800000)

<a id="sym-799986"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFace

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 47 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFace(const FString & Line)
```

[Разбор связанной реализации](symbols-0801.md#sym-800001)

<a id="sym-799987"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFaceVertex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 48 · prototype

```
int32 FDisplayCluster_MeshGeometryLoaderOBJ::ExtractFaceVertex(const FString & Line)
```

[Разбор связанной реализации](symbols-0801.md#sym-800002)

<a id="sym-799988"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::SaveToTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 50 · prototype

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::SaveToTarget()
```

[Разбор связанной реализации](symbols-0800.md#sym-799996)

<a id="sym-799989"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::FFaceIdx::operator ==

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 67 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::FFaceIdx::operator ==(const FFaceIdx & In) const
```

AST · строки 67–70

```
69 Возвращает VertexIdx == In.VertexIdx && VertexNormalIdx == In.VertexNormalIdx && UVIdx == In.UVIdx
```

<a id="sym-799990"></a>

## FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 81 · function

```
FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry(const FDisplayClusterRender_MeshGeometry & In)
```

AST · строки 81–87

```
82 Инициализирует — : Vertices(In.Vertices) , Normal(In.Normal) , UV(In.UV) , ChromakeyUV(In.ChromakeyUV) , Triangles(In.Triangles)
87 Пустое тело функции.
```

<a id="sym-799991"></a>

## FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 90 · function

```
FDisplayClusterRender_MeshGeometry::FDisplayClusterRender_MeshGeometry(EDisplayClusterRender_MeshGeometryCreateType CreateType)
```

AST · строки 90–98

```
92 Выбор ветви — switch (CreateType)
94   Ветка EDisplayClusterRender_MeshGeometryCreateType::Passthrough
95     Вызывает CreatePassthrough()
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-799992"></a>

## FDisplayClusterRender_MeshGeometry::LoadFromFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 101 · function

```
bool FDisplayClusterRender_MeshGeometry::LoadFromFile(const FString & FullPathFileName,EDisplayClusterRender_MeshGeometryFormat Format)
```

AST · строки 101–115

```
103 Выбор ветви — switch (Format)
105   Ветка EDisplayClusterRender_MeshGeometryFormat::OBJ
107     Объявляет — FDisplayCluster_MeshGeometryLoaderOBJ LoaderOBJ(*this);
108     Возвращает LoaderOBJ.Load(FullPathFileName)
110   Ветка default
111     Выходит из ближайшего цикла или switch — break;
114 Возвращает false
```

<a id="sym-799993"></a>

## FDisplayClusterRender_MeshGeometry::CreatePassthrough

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 118 · function

```
void FDisplayClusterRender_MeshGeometry::CreatePassthrough()
```

AST · строки 118–140

```
120 Вызывает Vertices.Empty()
121 Вызывает Vertices.Add(FVector(0, 2.6f, 1))
122 Вызывает Vertices.Add(FVector(0, 2.6f, 2))
123 Вызывает Vertices.Add(FVector(0, 5.5f, 2))
124 Вызывает Vertices.Add(FVector(0, 5.5f, 1))
126 Вызывает UV.Empty()
127 Вызывает UV.Add(FVector2D(0, 1))
128 Вызывает UV.Add(FVector2D(0, 0))
129 Вызывает UV.Add(FVector2D(1, 0))
130 Вызывает UV.Add(FVector2D(1, 1))
132 Вызывает Triangles.Empty()
133 Вызывает Triangles.Add(0)
134 Вызывает Triangles.Add(1)
135 Вызывает Triangles.Add(2)
137 Вызывает Triangles.Add(3)
138 Вызывает Triangles.Add(0)
139 Вызывает Triangles.Add(2)
```

<a id="sym-799994"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::Load

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 145 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::Load(const FString & FullPathFileName)
```

Возвращает результат CreateFromFile с аргументами FullPathFileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает CreateFromFile(FullPathFileName)
```

<a id="sym-799995"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::CreateFromFile

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 150 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::CreateFromFile(const FString & FullPathFileName)
```

AST · строки 150–188

```
153 Если (FPaths::FileExists(FullPathFileName))
155   Объявляет — TArray<FString> data;
156   Если (FFileHelper::LoadANSITextFileToStrings(*FullPathFileName, nullptr, data) == true)
158     Объявляет — bool bResult = true;
160     Объявляет — int32 LineIdx = 0;
162     Перебор — for (FString Line : data)
164       Операция — LineIdx++
165       Вызывает Line.TrimStartAndEndInline()
166       Если (!ParseLine(Line))
168         Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshGeometryLoaderOBJ: Invalid line %d: '%ls'", LineIdx , *Line)
169         Записывает в bResult значение false
173     Если (bResult)
175       Записывает в bResult значение SaveToTarget()
178     Если (!bResult)
180       Вызывает UE_LOGF(LogDisplayClusterRender, Error, "MeshGeometryLoaderOBJ: Can't load mesh geometry from file '%ls'", *FullPathFileName)
183     Возвращает bResult
187 Возвращает false
```

<a id="sym-799996"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::SaveToTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 190 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::SaveToTarget()
```

AST · строки 190–208

```
192 Перебор — for (FFaceIdx& It : Faces)
194   Объявляет — const FVector VertexPos = (It.VertexIdx < 0) ? FVector(0, 0, 0) : InVertex[It.VertexIdx];
195   Вызывает Target.Vertices.Add(VertexPos)
197   Объявляет — const FVector VertexNormal = (It.VertexNormalIdx < 0) ? FVector(0, 0, 0) : InVertexNormal[It.VertexNormalIdx];
198   Вызывает Target.Normal.Add(VertexNormal)
200   Объявляет — const FVector UVCoord = (It.UVIdx < 0) ? FVector(0, 0, 0) : InUV[It.UVIdx];
201   Вызывает Target.UV.Add(FVector2D(UVCoord.X, UVCoord.Y))
204 Вызывает Target.Triangles.Empty()
205 Вызывает Target.Triangles.Append(Triangles)
207 Возвращает true
```

<a id="sym-799997"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ParseLine

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 210 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ParseLine(const FString & Line)
```

AST · строки 210–230

```
212 Если (Line.StartsWith(MeshGeometryStrings::Vertex))
214   Возвращает ExtractVertex(Line)
216 Иначе
216   Если (bImportVertexNormal && Line.StartsWith(MeshGeometryStrings::VertexNormal))
218     Возвращает ExtractVertexNormal(Line)
220   Иначе
220     Если (Line.StartsWith(MeshGeometryStrings::UV))
222       Возвращает ExtractUV(Line)
224     Иначе
224       Если (Line.StartsWith(MeshGeometryStrings::Face))
226         Возвращает ExtractFace(Line)
229 Возвращает true
```

<a id="sym-799998"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertex

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 232 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertex(const FString & Line)
```

AST · строки 232–248

```
234 Объявляет — TArray<FString> Data;
236 Если (Line.ParseIntoArray(Data, MeshGeometryStrings::delims::Values) == 4)
238   Объявляет — const float X = FCString::Atof(*Data[1]);
239   Объявляет — const float Y = FCString::Atof(*Data[2]);
240   Объявляет — const float Z = FCString::Atof(*Data[3]);
242   Вызывает InVertex.Add(FVector(X, -Y, Z))
244   Возвращает true
247 Возвращает false
```

<a id="sym-799999"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertexNormal

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 250 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractVertexNormal(const FString & Line)
```

AST · строки 250–266

```
252 Объявляет — TArray<FString> Data;
254 Если (Line.ParseIntoArray(Data, MeshGeometryStrings::delims::Values) == 4)
256   Объявляет — const float X = FCString::Atof(*Data[1]);
257   Объявляет — const float Y = FCString::Atof(*Data[2]);
258   Объявляет — const float Z = FCString::Atof(*Data[3]);
260   Вызывает InVertexNormal.Add(FVector(X, -Y, Z))
262   Возвращает true
265 Возвращает false
```

<a id="sym-800000"></a>

## FDisplayCluster_MeshGeometryLoaderOBJ::ExtractUV

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Render/Containers/DisplayClusterRender_MeshGeometry.cpp, строка 268 · function

```
bool FDisplayCluster_MeshGeometryLoaderOBJ::ExtractUV(const FString & Line)
```

AST · строки 268–284

```
270 Объявляет — TArray<FString> Data;
271 Объявляет — int32 Count = Line.ParseIntoArray(Data, MeshGeometryStrings::delims::Values);
272 Если (Count > 2)
274   Объявляет — const float U = FCString::Atof(*Data[1]);
275   Объявляет — const float V = FCString::Atof(*Data[2]);
276   Объявляет — const float W = (Count > 3)?FCString::Atof(*Data[3]) : 0;
278   Вызывает InUV.Add(FVector(U, 1-V, W))
280   Возвращает true
283 Возвращает false
```

