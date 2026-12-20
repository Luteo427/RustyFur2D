# Записи 1026001–1027000

[По модулям](README.md) · [Предыдущий том](symbols-1026.md) · [Следующий том](symbols-1028.md)

<a id="sym-1026001"></a>

## FBodyInstanceCustomization::OnCollisionProfileChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 846 · function

```
void FBodyInstanceCustomization::OnCollisionProfileChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 846–893

```
849 Если (SelectInfo != ESelectInfo::Direct)
851   Объявляет — FString NewValue = *NewSelection.Get();
852   Объявляет — int32 NumProfiles = CollisionProfile->GetNumOfProfiles();
853   Цикл — for (int32 ProfileId = 0; ProfileId < NumProfiles; ++ProfileId)
855     Объявляет — const FCollisionResponseTemplate* CurProfile = CollisionProfile->GetProfileByIndex(ProfileId);
856     Если ( NewValue == CurProfile->Name.ToString() )
859       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ChangeCollisionProfile", "Change Collision Profile" ) );
861       Вызывает MarkAllBodiesDefaultCollision(false)
862       Вызывает ensure ( CollisionProfileNameHandle->SetValue(NewValue) == FPropertyAccess::Result::Success )
863       Вызывает UpdateCollisionProfile()
864       Завершает вызов без значения
868   Если (CanUseDefaultCollision())
870     Если (NewSelection == CollisionProfileComboList[GetDefaultIndex()])
872       Вызывает CollisionResponsesHandle->NotifyPreChange()
873       Вызывает MarkAllBodiesDefaultCollision(true)
874       Вызывает CollisionResponsesHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
875       Завершает вызов без значения
879   Если ( NewSelection == CollisionProfileComboList[GetCustomIndex()])
882     Если (IDetailPropertyRow* BodyInstanceProperty = DetailBuilder->EditPropertyFromRoot(BodyInstanceHandle))
884       Вызывает BodyInstanceProperty->ShouldAutoExpand(true)
889   Объявляет — FName Name=UCollisionProfile::CustomCollisionProfileName;
890   Вызывает MarkAllBodiesDefaultCollision(false)
891   Вызывает ensure(CollisionProfileNameHandle->SetValue(Name) == FPropertyAccess::Result::Success)
```

<a id="sym-1026002"></a>

## FBodyInstanceCustomization::UpdateCollisionProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 895 · function

```
void FBodyInstanceCustomization::UpdateCollisionProfile()
```

AST · строки 895–936

```
897 Объявляет — FName ProfileName;
900 Если (!AreAllCollisionUsingDefault() && CollisionProfileNameHandle->GetValue(ProfileName) == FPropertyAccess::Result::Success && FBodyInstance::IsValidCollisionProfileName(ProfileName) )
902   Объявляет — int32 NumProfiles = CollisionProfile->GetNumOfProfiles();
903   Объявляет — const int32 NumSpecialProfiles = GetNumberOfSpecialProfiles();
904   Цикл — for (int32 ProfileId = 0; ProfileId < NumProfiles; ++ProfileId)
907     Объявляет — const FCollisionResponseTemplate* CurProfile = CollisionProfile->GetProfileByIndex(ProfileId);
908     Если (ProfileName == CurProfile->Name)
911       Вызывает ensure(CollisionEnabledHandle->SetValue((uint8)CurProfile->CollisionEnabled) == FPropertyAccess::Result::Success)
912       Вызывает ensure(ObjectTypeHandle->SetValue((uint8)CurProfile->ObjectType) == FPropertyAccess::Result::Success)
914       Вызывает SetCollisionResponseContainer(CurProfile->ResponseToChannels)
917       Вызывает CollisionProfileComboBox.Get()->SetSelectedItem(CollisionProfileComboList[ProfileId+NumSpecialProfiles])
918       Если (ObjectTypeComboBox.IsValid())
920         Цикл — for (auto Iter = ObjectTypeValues.CreateConstIterator(); Iter; ++Iter)
922           Если (*Iter == CurProfile->ObjectType)
924             Вызывает ObjectTypeComboBox.Get()->SetSelectedItem(ObjectTypeComboList[Iter.GetIndex()])
925             Выходит из ближайшего цикла или switch — break;
930       Завершает вызов без значения
935 Вызывает CollisionProfileComboBox.Get()->SetSelectedItem(CollisionProfileComboList[AreAllCollisionUsingDefault() ? GetDefaultIndex() : GetCustomIndex()])
```

<a id="sym-1026003"></a>

## FBodyInstanceCustomization::SetToDefaultProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 938 · function

```
void FBodyInstanceCustomization::SetToDefaultProfile()
```

AST · строки 938–945

```
941 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ResetCollisionProfile", "Reset Collision Profile" ) );
942 Вызывает MarkAllBodiesDefaultCollision(false)
943 Вызывает CollisionProfileNameHandle.Get()->ResetToDefault()
944 Вызывает UpdateCollisionProfile()
```

<a id="sym-1026004"></a>

## FBodyInstanceCustomization::ShouldShowResetToDefaultProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 947 · function

```
bool FBodyInstanceCustomization::ShouldShowResetToDefaultProfile() const
```

AST · строки 947–950

```
949 Возвращает CollisionProfileNameHandle.Get()->DiffersFromDefault()
```

<a id="sym-1026005"></a>

## FBodyInstanceCustomization::SetToDefaultResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 952 · function

```
void FBodyInstanceCustomization::SetToDefaultResponse(int32 Index)
```

AST · строки 952–961

```
954 Если (ValidCollisionChannels.IsValidIndex(Index))
956   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ResetCollisionResponse", "Reset Collision Response" ) );
957   Объявляет — const ECollisionResponse DefaultResponse = FCollisionResponseContainer::GetDefaultResponseContainer().GetResponse(ValidCollisionChannels[Index].CollisionChannel);
959   Вызывает SetResponse(Index, DefaultResponse)
```

<a id="sym-1026006"></a>

## FBodyInstanceCustomization::ShouldShowResetToDefaultResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 963 · function

```
bool FBodyInstanceCustomization::ShouldShowResetToDefaultResponse(int32 Index) const
```

AST · строки 963–977

```
966 Если (ValidCollisionChannels.IsValidIndex(Index))
968   Объявляет — const ECollisionResponse DefaultResponse = FCollisionResponseContainer::GetDefaultResponseContainer().GetResponse(ValidCollisionChannels[Index].CollisionChannel);
970   Если (IsCollisionChannelChecked(Index, DefaultResponse) != ECheckBoxState::Checked)
972     Возвращает true
976 Возвращает false
```

<a id="sym-1026007"></a>

## FBodyInstanceCustomization::AreAllCollisionUsingDefault

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 979 · function

```
bool FBodyInstanceCustomization::AreAllCollisionUsingDefault() const
```

AST · строки 979–996

```
981 Объявляет — bool bAllUsingDefault = BodyInstances.Num() > 0;
982 Перебор — for(const FBodyInstance* BI : BodyInstances)
984   Если (UStaticMeshComponent* SMC = GetDefaultCollisionProvider(BI))
986     Обновляет bAllUsingDefault операцией &= с SMC->bUseDefaultCollision
988   Иначе
990     Записывает в bAllUsingDefault значение false
991     Выходит из ближайшего цикла или switch — break;
995 Возвращает bAllUsingDefault
```

<a id="sym-1026008"></a>

## FBodyInstanceCustomization::IsCollisionEnabled

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 998 · function

```
bool FBodyInstanceCustomization::IsCollisionEnabled() const
```

AST · строки 998–1007

```
1000 Объявляет — bool bEnabled = false;
1001 Если (BodyInstanceHandle.IsValid())
1003   Записывает в bEnabled значение BodyInstanceHandle->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get()
1006 Возвращает bEnabled
```

<a id="sym-1026009"></a>

## FBodyInstanceCustomization::ShouldEnableCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1009 · function

```
bool FBodyInstanceCustomization::ShouldEnableCustomCollisionSetup() const
```

AST · строки 1009–1018

```
1011 Объявляет — FName ProfileName;
1012 Если (!AreAllCollisionUsingDefault() && CollisionProfileNameHandle->GetValue(ProfileName) == FPropertyAccess::Result::Success && FBodyInstance::IsValidCollisionProfileName(ProfileName) == false)
1014   Возвращает IsCollisionEnabled()
1017 Возвращает false
```

<a id="sym-1026010"></a>

## FBodyInstanceCustomization::ShouldShowCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1020 · function

```
EVisibility FBodyInstanceCustomization::ShouldShowCustomCollisionSetup() const
```

AST · строки 1020–1023

```
1022 Возвращает AreAllCollisionUsingDefault() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1026011"></a>

## FBodyInstanceCustomization::GetCollisionProfileComboBoxContent

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1025 · function

```
FText FBodyInstanceCustomization::GetCollisionProfileComboBoxContent() const
```

AST · строки 1025–1055

```
1027 Объявляет — bool bAllUseDefaultCollision = BodyInstances.Num() > 0;
1028 Объявляет — bool bSomeUseDefaultCollision = false;
1030 Перебор — for(const FBodyInstance* BI : BodyInstances)
1032   Если (UStaticMeshComponent* SMC = GetDefaultCollisionProvider(BI))
1034     Обновляет bAllUseDefaultCollision операцией &= с SMC->bUseDefaultCollision
1035     Обновляет bSomeUseDefaultCollision операцией |= с SMC->bUseDefaultCollision
1037   Иначе
1039     Записывает в bAllUseDefaultCollision значение false
1043 Если (bAllUseDefaultCollision)
1045   Возвращает FText::FromString(*CollisionProfileComboList[GetDefaultIndex()])
1048 Объявляет — FName ProfileName;
1049 Если (bSomeUseDefaultCollision || CollisionProfileNameHandle->GetValue(ProfileName) == FPropertyAccess::Result::MultipleValues)
1051   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
1054 Возвращает FText::FromString(*GetProfileString(ProfileName).Get())
```

<a id="sym-1026012"></a>

## FBodyInstanceCustomization::GetCollisionProfileComboBoxToolTip

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1057 · function

```
FText FBodyInstanceCustomization::GetCollisionProfileComboBoxToolTip() const
```

AST · строки 1057–1076

```
1059 Если (AreAllCollisionUsingDefault())
1061   Возвращает LOCTEXT("DefaultCollision", "Default collision preset specified in the StaticMesh asset")
1064 Объявляет — FName ProfileName;
1065 Если (CollisionProfileNameHandle->GetValue(ProfileName) == FPropertyAccess::Result::Success)
1067   Объявляет — FCollisionResponseTemplate ProfileData;
1068   Если ( CollisionProfile->GetProfileTemplate(ProfileName, ProfileData) )
1070     Возвращает FText::FromString(ProfileData.HelpMessage)
1072   Возвращает FText::GetEmpty()
1075 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1026013"></a>

## FBodyInstanceCustomization::OnCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1078 · function

```
void FBodyInstanceCustomization::OnCollisionChannelChanged(ECheckBoxState InNewValue,int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

AST · строки 1078–1084

```
1080 Если ( ValidCollisionChannels.IsValidIndex(ValidIndex) )
1082   Вызывает SetResponse(ValidIndex, InCollisionResponse)
```

<a id="sym-1026014"></a>

## FUpdateCollisionResponseHelper::FUpdateCollisionResponseHelper

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1088 · function

```
FUpdateCollisionResponseHelper::FUpdateCollisionResponseHelper(UPrimitiveComponent * InPrimComp,TSharedPtr<IPropertyHandle> InCollisionResponseHandle)
```

AST · строки 1088–1093

```
1089 Инициализирует — : PrimComp(InPrimComp) , CollisionResponsesHandle(InCollisionResponseHandle)
1092 Записывает в OldCollision значение PrimComp->BodyInstance.GetCollisionResponse()
```

<a id="sym-1026015"></a>

## FUpdateCollisionResponseHelper::~FUpdateCollisionResponseHelper

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1095 · function

```
FUpdateCollisionResponseHelper::~FUpdateCollisionResponseHelper()
```

AST · строки 1095–1105

```
1097 Если (CollisionResponsesHandle.IsValid())
1099   Объявляет — const SIZE_T PropertyOffset = (SIZE_T)&((UPrimitiveComponent*)0)->BodyInstance.CollisionResponses;
1100   Вызывает check(PropertyOffset <= MAX_int32)
1102   Объявляет — TSet<USceneComponent*> UpdatedInstances;
1103   Вызывает FComponentEditorUtils::PropagateDefaultValueChange(PrimComp, CollisionResponsesHandle->GetProperty(), OldCollision, PrimComp->BodyInstance.GetCollisionResponse(), UpdatedInstances, PropertyOffset)
```

<a id="sym-1026016"></a>

## FBodyInstanceCustomization::SetResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1112 · function

```
void FBodyInstanceCustomization::SetResponse(int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

AST · строки 1112–1136

```
1114 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ChangeIndividualChannel", "Change Individual Channel" ) );
1116 Вызывает CollisionResponsesHandle->NotifyPreChange()
1118 Если (PrimComponents.Num())
1120   Перебор — for (UPrimitiveComponent* PrimComp : PrimComponents)
1122     Объявляет — FUpdateCollisionResponseHelper UpdateCollisionResponseHelper(PrimComp, CollisionResponsesHandle);
1123     Объявляет — FBodyInstance& BodyInstance = PrimComp->BodyInstance;
1124     Вызывает BodyInstance.CollisionResponses.SetResponse(ValidCollisionChannels[ValidIndex].CollisionChannel, InCollisionResponse)
1127 Иначе
1129   Перебор — for (FBodyInstance* BodyInstance : BodyInstances)
1131     Вызывает BodyInstance->CollisionResponses.SetResponse(ValidCollisionChannels[ValidIndex].CollisionChannel, InCollisionResponse)
1135 Вызывает CollisionResponsesHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1026017"></a>

## FBodyInstanceCustomization::IsCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1138 · function

```
ECheckBoxState FBodyInstanceCustomization::IsCollisionChannelChecked(int32 ValidIndex,ECollisionResponse InCollisionResponse) const
```

AST · строки 1138–1172

```
1140 Объявляет — TArray<ECollisionResponse> CollisionResponses;
1142 Если ( ValidCollisionChannels.IsValidIndex(ValidIndex) )
1144   Цикл — for (auto Iter=BodyInstances.CreateConstIterator(); Iter; ++Iter)
1146     Объявляет — FBodyInstance* BodyInstance = *Iter;
1148     Вызывает CollisionResponses.AddUnique(BodyInstance->CollisionResponses.GetResponse(ValidCollisionChannels[ValidIndex].CollisionChannel))
1151   Если (CollisionResponses.Num() == 1)
1153     Если (CollisionResponses[0] == InCollisionResponse)
1155       Возвращает ECheckBoxState::Checked
1157     Иначе
1159       Возвращает ECheckBoxState::Unchecked
1162   Иначе
1162     Если (CollisionResponses.Contains(InCollisionResponse))
1164       Возвращает ECheckBoxState::Undetermined
1168   Возвращает ECheckBoxState::Unchecked
1171 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1026018"></a>

## FBodyInstanceCustomization::OnAllCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1174 · function

```
void FBodyInstanceCustomization::OnAllCollisionChannelChanged(ECheckBoxState InNewValue,ECollisionResponse InCollisionResponse)
```

AST · строки 1174–1179

```
1176 Объявляет — FCollisionResponseContainer NewContainer;
1177 Вызывает NewContainer.SetAllChannels(InCollisionResponse)
1178 Вызывает SetCollisionResponseContainer(NewContainer)
```

<a id="sym-1026019"></a>

## FBodyInstanceCustomization::IsAllCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1181 · function

```
ECheckBoxState FBodyInstanceCustomization::IsAllCollisionChannelChecked(ECollisionResponse InCollisionResponse) const
```

AST · строки 1181–1201

```
1183 Объявляет — ECheckBoxState State = ECheckBoxState::Undetermined;
1185 Объявляет — uint32 TotalNumChildren = ValidCollisionChannels.Num();
1186 Если (TotalNumChildren >= 1)
1188   Записывает в State значение IsCollisionChannelChecked(0, InCollisionResponse)
1190   Цикл — for (uint32 Index = 1; Index < TotalNumChildren; ++Index)
1192     Если (State != IsCollisionChannelChecked(Index, InCollisionResponse))
1194       Записывает в State значение ECheckBoxState::Undetermined
1195       Выходит из ближайшего цикла или switch — break;
1200 Возвращает State
```

<a id="sym-1026020"></a>

## FBodyInstanceCustomization::SetCollisionResponseContainer

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1203 · function

```
void FBodyInstanceCustomization::SetCollisionResponseContainer(const FCollisionResponseContainer & ResponseContainer)
```

AST · строки 1203–1252

```
1206 Объявляет — uint32 TotalNumChildren = ValidCollisionChannels.Num();
1208 Если (TotalNumChildren)
1210   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Collision", "Collision Channel Changes"));
1212   Вызывает CollisionResponsesHandle->NotifyPreChange()
1216   Если (PrimComponents.Num())
1219     Перебор — for (UPrimitiveComponent* PrimComponent : PrimComponents)
1221       Объявляет — FUpdateCollisionResponseHelper UpdateCollisionResponseHelper(PrimComponent, CollisionResponsesHandle);
1223       Объявляет — FBodyInstance& BodyInstance = PrimComponent->BodyInstance;
1225       Цикл — for (uint32 Index = 0; Index < TotalNumChildren; ++Index)
1227         Объявляет — ECollisionChannel Channel = ValidCollisionChannels[Index].CollisionChannel;
1228         Объявляет — ECollisionResponse Response = ResponseContainer.GetResponse(Channel);
1230         Вызывает BodyInstance.CollisionResponses.SetResponse(Channel, Response)
1234   Иначе
1236     Перебор — for (FBodyInstance* BodyInstance : BodyInstances)
1239       Цикл — for (uint32 Index = 0; Index < TotalNumChildren; ++Index)
1241         Объявляет — ECollisionChannel Channel = ValidCollisionChannels[Index].CollisionChannel;
1242         Объявляет — ECollisionResponse Response = ResponseContainer.GetResponse(Channel);
1244         Вызывает BodyInstance->CollisionResponses.SetResponse(Channel, Response)
1249   Вызывает CollisionResponsesHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1026021"></a>

## FBodyInstanceCustomizationHelper::FBodyInstanceCustomizationHelper

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1254 · function

```
FBodyInstanceCustomizationHelper::FBodyInstanceCustomizationHelper(const TArray<TWeakObjectPtr<UObject>> & InObjectsCustomized)
```

AST · строки 1254–1257

```
1255 Инициализирует — : ObjectsCustomized(InObjectsCustomized)
1256 Пустое тело функции.
```

<a id="sym-1026022"></a>

## FBodyInstanceCustomizationHelper::UpdateFilters

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1259 · function

```
void FBodyInstanceCustomizationHelper::UpdateFilters()
```

AST · строки 1259–1320

```
1261 Записывает в bDisplayMass значение true
1262 Записывает в bDisplayConstraints значение true
1263 Записывает в bDisplayEnablePhysics значение true
1264 Записывает в bDisplayAsyncScene значение true
1265 Записывает в bDisplayLinearDamping значение true
1266 Записывает в bDisplayAngularDamping значение true
1267 Записывает в bDisplayEnableGravity значение true
1268 Записывает в bDisplayInertiaConditioning значение true
1269 Записывает в bDisplayInitialOverlapDepenetration значение true
1270 Записывает в bDisplayWalkableSlopeOverride значение true
1271 Записывает в bDisplayAutoWeld значение true
1272 Записывает в bDisplayStartAwake значение true
1273 Записывает в bDisplayCOMNudge значение true
1274 Записывает в bDisplayMassScale значение true
1275 Записывает в bDisplayMaxAngularVelocity значение true
1277 Цикл — for (int32 i = 0; i < ObjectsCustomized.Num(); ++i)
1279   Если (ObjectsCustomized[i].IsValid())
1281     Если (Cast<IDestructibleInterface>(ObjectsCustomized[i].Get()))
1283       Записывает в bDisplayMass значение false
1284       Записывает в bDisplayConstraints значение false
1286     Иначе
1286       Если (Cast<IDeformableInterface>(ObjectsCustomized[i].Get()))
1288         Записывает в bDisplayMass значение false
1289         Записывает в bDisplayConstraints значение false
1290         Записывает в bDisplayEnablePhysics значение false
1291         Записывает в bDisplayAsyncScene значение false
1292         Записывает в bDisplayLinearDamping значение false
1293         Записывает в bDisplayAngularDamping значение false
1294         Записывает в bDisplayEnableGravity значение false
1295         Записывает в bDisplayInertiaConditioning значение false
1296         Записывает в bDisplayInitialOverlapDepenetration значение false
1297         Записывает в bDisplayWalkableSlopeOverride значение false
1298         Записывает в bDisplayAutoWeld значение false
1299         Записывает в bDisplayStartAwake значение false
1300         Записывает в bDisplayCOMNudge значение false
1301         Записывает в bDisplayMassScale значение false
1302         Записывает в bDisplayMaxAngularVelocity значение false
1304       Иначе
1306         Если (ObjectsCustomized[i]->IsA(UBodySetup::StaticClass()))
1308           Записывает в bDisplayEnablePhysics значение false
1309           Записывает в bDisplayConstraints значение false
1313     Если (ObjectsCustomized[i]->IsA(USkeletalMeshComponent::StaticClass()))
1315       Записывает в bDisplayMass значение false
1316       Записывает в bDisplayAsyncScene значение false
```

<a id="sym-1026023"></a>

## FBodyInstanceCustomizationHelper::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1323 · function

```
void FBodyInstanceCustomizationHelper::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

AST · строки 1323–1326

```
1325 Вызывает CustomizeDetails(DetailBuilder, BodyInstanceHandler, TFunction<void(TSharedRef<IPropertyHandle>)>())
```

<a id="sym-1026024"></a>

## FBodyInstanceCustomizationHelper::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1328 · function

```
void FBodyInstanceCustomizationHelper::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler,TFunction<void (TSharedRef<IPropertyHandle>)> CustomizeCoMNudge)
```

AST · строки 1328–1406

```
1330 Если ( BodyInstanceHandler->IsValidHandle() )
1332   Вызывает UpdateFilters()
1334   Объявляет — IDetailCategoryBuilder& PhysicsCategory = DetailBuilder.EditCategory("Physics");
1336   Объявляет — TSharedRef<IPropertyHandle> PhysicsEnable = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bSimulatePhysics)).ToSharedRef();
1337   Если (bDisplayEnablePhysics)
1339     Вызывает PhysicsCategory.AddProperty(PhysicsEnable).EditCondition(TAttribute<bool>(this, &FBodyInstanceCustomizationHelper::IsSimulatePhysicsEditable), NULL)
1341   Иначе
1343     Вызывает PhysicsEnable->MarkHiddenByCustomization()
1346   Вызывает AddMassInKg(PhysicsCategory, BodyInstanceHandler)
1349   Объявляет — auto EnablePhysicsProperty = [BodyInstanceHandler, &PhysicsCategory](FName PropertyName, bool bEnable) { TSharedRef<IPropertyHandle> Property = BodyInstanceHandler->GetChildHandle(PropertyName).ToSharedRef(); if (bEnable) { PhysicsCategory.AddProperty(Property); } else { Property->MarkHiddenByCustomization(); } return Property; };
1362   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, LinearDamping), bDisplayLinearDamping)
1363   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, AngularDamping), bDisplayAngularDamping)
1364   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, bEnableGravity), bDisplayEnableGravity)
1365   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, bInertiaConditioning), bDisplayInertiaConditioning)
1366   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, WalkableSlopeOverride), bDisplayWalkableSlopeOverride)
1368   Вызывает AddBodyConstraint(PhysicsCategory, BodyInstanceHandler)
1371   Вызывает PhysicsCategory.AddProperty(BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bAutoWeld))) .Visibility(TAttribute<EVisibility>(this, &FBodyInstanceCustomizationHelper::IsAutoWeldVisible))
1374   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, bStartAwake), bDisplayStartAwake)
1376   Если (CustomizeCoMNudge && bDisplayCOMNudge)
1378     Вызывает CustomizeCoMNudge(BodyInstanceHandler)
1380   Иначе
1382     Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, COMNudge), bDisplayCOMNudge)
1385   Вызывает EnablePhysicsProperty(GET_MEMBER_NAME_CHECKED(FBodyInstance, MassScale), bDisplayMassScale)
1387   Если (bDisplayMaxAngularVelocity)
1389     Вызывает AddMaxAngularVelocity(PhysicsCategory, BodyInstanceHandler)
1393   Объявляет — uint32 NumChildren = 0;
1394   Вызывает BodyInstanceHandler->GetNumChildren(NumChildren)
1395   Цикл — for(uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
1397     Объявляет — TSharedPtr<IPropertyHandle> ChildProp = BodyInstanceHandler->GetChildHandle(ChildIdx);
1399     Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(ChildProp->GetProperty());
1400     Если (ChildProp->IsCustomized() == false && CategoryName == FName(TEXT("Physics")))
1402       Вызывает PhysicsCategory.AddProperty(ChildProp)
```

<a id="sym-1026025"></a>

## FBodyInstanceCustomizationHelper::CustomizeDetails::__anon6950be400702

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1350 · function

```
FBodyInstanceCustomizationHelper::CustomizeDetails::__anon6950be400702(FName PropertyName, bool bEnable)
```

Лямбда AST · строки 1350–1361

```
1349 Захват лямбды — [BodyInstanceHandler, &PhysicsCategory]
1351 Объявляет — TSharedRef<IPropertyHandle> Property = BodyInstanceHandler->GetChildHandle(PropertyName).ToSharedRef();
1352 Если (bEnable)
1354   Вызывает PhysicsCategory.AddProperty(Property)
1356 Иначе
1358   Вызывает Property->MarkHiddenByCustomization()
1360 Возвращает Property
```

<a id="sym-1026026"></a>

## FBodyInstanceCustomizationHelper::IsSimulatePhysicsEditable

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1408 · function

```
bool FBodyInstanceCustomizationHelper::IsSimulatePhysicsEditable() const
```

AST · строки 1408–1425

```
1411 Объявляет — bool bEnableSimulatePhysics = ObjectsCustomized.Num() > 0;
1412 Перебор — for (TWeakObjectPtr<UObject> CustomizedObject : ObjectsCustomized)
1414   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(CustomizedObject.Get()))
1416     Если (!PrimitiveComponent->CanEditSimulatePhysics())
1418       Записывает в bEnableSimulatePhysics значение false
1419       Выходит из ближайшего цикла или switch — break;
1424 Возвращает bEnableSimulatePhysics
```

<a id="sym-1026027"></a>

## FBodyInstanceCustomizationHelper::IsMassVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1428 · function

```
EVisibility FBodyInstanceCustomizationHelper::IsMassVisible(bool bOverrideMass) const
```

AST · строки 1428–1439

```
1430 Объявляет — bool bIsMassReadOnly = IsBodyMassReadOnly();
1431 Если (bOverrideMass)
1433   Возвращает bIsMassReadOnly ? EVisibility::Collapsed : EVisibility::Visible
1435 Иначе
1437   Возвращает bIsMassReadOnly ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026028"></a>

## FBodyInstanceCustomizationHelper::IsBodyMassReadOnly

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1441 · function

```
bool FBodyInstanceCustomizationHelper::IsBodyMassReadOnly() const
```

AST · строки 1441–1462

```
1443 Цикл — for (auto ObjectIt = ObjectsCustomized.CreateConstIterator(); ObjectIt; ++ObjectIt)
1445   Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UPrimitiveComponent::StaticClass()))
1447     Если (UPrimitiveComponent* Comp = Cast<UPrimitiveComponent>(ObjectIt->Get()))
1449       Если (Comp->BodyInstance.bOverrideMass == false)
1449         Возвращает true
1451   Иначе
1451     Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UBodySetup::StaticClass()))
1453       Объявляет — UBodySetup* BS = Cast<UBodySetup>(ObjectIt->Get());
1454       Если (BS->DefaultInstance.bOverrideMass == false)
1456         Возвращает true
1461 Возвращает false
```

<a id="sym-1026029"></a>

## FBodyInstanceCustomizationHelper::OnGetBodyMaxAngularVelocity

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1464 · function

```
TOptional<float> FBodyInstanceCustomizationHelper::OnGetBodyMaxAngularVelocity() const
```

AST · строки 1464–1495

```
1466 Объявляет — UPrimitiveComponent* Comp = nullptr;
1468 Объявляет — const float DefaultMaxAngularVelocity = UPhysicsSettings::Get()->MaxAngularVelocity;
1469 Объявляет — float MaxAngularVelocity = DefaultMaxAngularVelocity;
1470 Объявляет — bool bFoundComponent = false;
1472 Цикл — for (auto ObjectIt = ObjectsCustomized.CreateConstIterator(); ObjectIt; ++ObjectIt)
1474   Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UPrimitiveComponent::StaticClass()))
1476     Записывает в Comp значение Cast<UPrimitiveComponent>(ObjectIt->Get())
1478     Объявляет — const float CompMaxAngularVelocity = Comp->BodyInstance.bOverrideMaxAngularVelocity ? Comp->BodyInstance.MaxAngularVelocity : DefaultMaxAngularVelocity;
1482     Если (!bFoundComponent)
1484       Записывает в bFoundComponent значение true
1485       Записывает в MaxAngularVelocity значение CompMaxAngularVelocity
1487     Иначе
1487       Если (MaxAngularVelocity != CompMaxAngularVelocity)
1489         Возвращает TOptional<float>()
1494 Возвращает MaxAngularVelocity
```

<a id="sym-1026030"></a>

## FBodyInstanceCustomizationHelper::IsMaxAngularVelocityReadOnly

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1497 · function

```
bool FBodyInstanceCustomizationHelper::IsMaxAngularVelocityReadOnly() const
```

AST · строки 1497–1511

```
1499 Цикл — for (auto ObjectIt = ObjectsCustomized.CreateConstIterator(); ObjectIt; ++ObjectIt)
1501   Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UPrimitiveComponent::StaticClass()))
1503     Если (UPrimitiveComponent* Comp = Cast<UPrimitiveComponent>(ObjectIt->Get()))
1505       Если (Comp->BodyInstance.bOverrideMaxAngularVelocity == false)
1505         Возвращает true
1510 Возвращает false
```

<a id="sym-1026031"></a>

## FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1513 · function

```
EVisibility FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible(bool bOverrideMaxAngularVelocity) const
```

AST · строки 1513–1524

```
1515 Объявляет — bool bIsMaxAngularVelocityReadOnly = IsMaxAngularVelocityReadOnly();
1516 Если (bOverrideMaxAngularVelocity)
1518   Возвращает bIsMaxAngularVelocityReadOnly ? EVisibility::Collapsed : EVisibility::Visible
1520 Иначе
1522   Возвращает bIsMaxAngularVelocityReadOnly ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026032"></a>

## FBodyInstanceCustomizationHelper::IsAutoWeldVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1526 · function

```
EVisibility FBodyInstanceCustomizationHelper::IsAutoWeldVisible() const
```

AST · строки 1526–1537

```
1528 Цикл — for (int32 i = 0; i < ObjectsCustomized.Num(); ++i)
1530   Если (ObjectsCustomized[i].IsValid() && !(ObjectsCustomized[i]->IsA(UStaticMeshComponent::StaticClass()) || ObjectsCustomized[i]->IsA(UShapeComponent::StaticClass())))
1532     Возвращает EVisibility::Collapsed
1536 Возвращает EVisibility::Visible
```

<a id="sym-1026033"></a>

## FBodyInstanceCustomizationHelper::OnSetBodyMass

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1539 · function

```
void FBodyInstanceCustomizationHelper::OnSetBodyMass(float BodyMass,ETextCommit::Type Commit)
```

Передаёт управление MassInKgOverrideHandle->SetValue с аргументами BodyMass. Сам вызов записан как отдельная инструкция.

AST · строки 1539–1542

```
1541 Вызывает MassInKgOverrideHandle->SetValue(BodyMass)
```

<a id="sym-1026034"></a>

## FBodyInstanceCustomizationHelper::OnGetBodyMass

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1545 · function

```
TOptional<float> FBodyInstanceCustomizationHelper::OnGetBodyMass() const
```

AST · строки 1545–1585

```
1547 Объявляет — UPrimitiveComponent* Comp = nullptr;
1548 Объявляет — UBodySetup* BS = nullptr;
1550 Объявляет — float Mass = 0.0f;
1551 Объявляет — bool bMultipleValue = false;
1553 Цикл — for (auto ObjectIt = ObjectsCustomized.CreateConstIterator(); ObjectIt; ++ObjectIt)
1555   Объявляет — float NewMass = 0.f;
1556   Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UPrimitiveComponent::StaticClass()))
1558     Записывает в Comp значение Cast<UPrimitiveComponent>(ObjectIt->Get())
1559     Записывает в NewMass значение Comp->CalculateMass()
1561   Иначе
1561     Если (ObjectIt->IsValid() && (*ObjectIt)->IsA(UBodySetup::StaticClass()))
1563       Записывает в BS значение Cast<UBodySetup>(ObjectIt->Get())
1565       Записывает в NewMass значение BS->CalculateMass()
1568   Если (Mass == 0.0f || FMath::Abs(Mass - NewMass) < SMALL_NUMBER)
1570     Записывает в Mass значение NewMass
1572   Иначе
1574     Записывает в bMultipleValue значение true
1575     Выходит из ближайшего цикла или switch — break;
1579 Если (bMultipleValue)
1581   Возвращает TOptional<float>()
1584 Возвращает Mass
```

<a id="sym-1026035"></a>

## FBodyInstanceCustomizationHelper::IsDOFMode

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1587 · function

```
EVisibility FBodyInstanceCustomizationHelper::IsDOFMode(EDOFMode::Type Mode) const
```

AST · строки 1587–1601

```
1589 Объявляет — bool bVisible = false;
1590 Если (DOFModeProperty.IsValid() && bDisplayConstraints)
1592   Объявляет — uint8 CurrentMode;
1593   Если (DOFModeProperty->GetValue(CurrentMode) == FPropertyAccess::Success)
1595     Объявляет — EDOFMode::Type PropertyDOF = FBodyInstance::ResolveDOFMode(static_cast<EDOFMode::Type>(CurrentMode));
1596     Записывает в bVisible значение PropertyDOF == Mode
1600 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026036"></a>

## FBodyInstanceCustomizationHelper::AddMassInKg

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1604 · function

```
void FBodyInstanceCustomizationHelper::AddMassInKg(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

AST · строки 1604–1629

```
1606 Записывает в MassInKgOverrideHandle значение BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, MassInKgOverride)).ToSharedRef()
1608 Если (bDisplayMass)
1610   Операция — PhysicsCategory.AddProperty(MassInKgOverrideHandle).CustomWidget() .NameContent() [ MassInKgOverrideHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled(this, &FBodyInstanceCustomizationHelper::IsBodyMassEnabled) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FBodyInstanceCustomizationHelper::OnGetBodyMass) .OnValueCommitted(this, &FBodyInstanceCustomizationHelper::OnSetBodyMass) ]
1625 Иначе
1627   Вызывает MassInKgOverrideHandle->MarkHiddenByCustomization()
```

<a id="sym-1026037"></a>

## FBodyInstanceCustomizationHelper::AddMaxAngularVelocity

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1631 · function

```
void FBodyInstanceCustomizationHelper::AddMaxAngularVelocity(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

AST · строки 1631–1665

```
1633 Объявляет — TSharedRef<IPropertyHandle> MaxAngularVelocityHandle = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, MaxAngularVelocity)).ToSharedRef();
1635 Операция — PhysicsCategory.AddProperty(MaxAngularVelocityHandle).CustomWidget() .NameContent() [ MaxAngularVelocityHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .IsEnabled(false) .Font(IDetailLayoutBuilder::GetDetailFont()) .Value(this, &FBodyInstanceCustomizationHelper::OnGetBodyMaxAngularVelocity) .Visibility(this, &FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible, false) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(SVerticalBox) .Visibility(this, &FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible, true) + SVerticalBox::Slot() .AutoHeight() [ MaxAngularVelocityHandle->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-1026038"></a>

## FBodyInstanceCustomizationHelper::AddBodyConstraint

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 1667 · function

```
void FBodyInstanceCustomizationHelper::AddBodyConstraint(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

AST · строки 1667–1842

```
1669 Объявляет — const float XYZPadding = 5.f;
1671 Объявляет — TSharedPtr<IPropertyHandle> bLockXTranslation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockXTranslation));
1672 Вызывает bLockXTranslation->MarkHiddenByCustomization()
1674 Объявляет — TSharedPtr<IPropertyHandle> bLockYTranslation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockYTranslation));
1675 Вызывает bLockYTranslation->MarkHiddenByCustomization()
1677 Объявляет — TSharedPtr<IPropertyHandle> bLockZTranslation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockZTranslation));
1678 Вызывает bLockZTranslation->MarkHiddenByCustomization()
1680 Объявляет — TSharedPtr<IPropertyHandle> bLockXRotation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockXRotation));
1681 Вызывает bLockXRotation->MarkHiddenByCustomization()
1683 Объявляет — TSharedPtr<IPropertyHandle> bLockYRotation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockYRotation));
1684 Вызывает bLockYRotation->MarkHiddenByCustomization()
1686 Объявляет — TSharedPtr<IPropertyHandle> bLockZRotation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockZRotation));
1687 Вызывает bLockZRotation->MarkHiddenByCustomization()
1689 Записывает в DOFModeProperty значение BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, DOFMode)).ToSharedRef()
1690 Вызывает DOFModeProperty->MarkHiddenByCustomization()
1692 Объявляет — TSharedRef<IPropertyHandle> bLockRotation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockRotation)).ToSharedRef();
1693 Вызывает bLockRotation->MarkHiddenByCustomization()
1695 Объявляет — TSharedRef<IPropertyHandle> bLockTranslation = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bLockTranslation)).ToSharedRef();
1696 Вызывает bLockTranslation->MarkHiddenByCustomization()
1698 Объявляет — TSharedRef<IPropertyHandle> CustomDOFPlaneNormal = BodyInstanceHandler->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, CustomDOFPlaneNormal)).ToSharedRef();
1699 Вызывает CustomDOFPlaneNormal->MarkHiddenByCustomization()
1703 Если (bDisplayConstraints)
1705   Объявляет — IDetailGroup& ConstraintsGroup = PhysicsCategory.AddGroup(TEXT("ConstraintsGroup"), LOCTEXT("Constraints", "Constraints"));
1707   Операция — ConstraintsGroup.AddWidgetRow() .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBodyInstanceCustomizationHelper::IsDOFMode, EDOFMode::SixDOF))) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LockPositionLabel", "Lock Position")) .ToolTipText(LOCTEXT("LockPositionTooltip", "Locks movement along the specified axis")) .Font(IDetailLayoutBuilder::GetDetailFont()) .Justification(ETextJustify::Right) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockXTranslation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockXTranslation->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockYTranslation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockYTranslation->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockZTranslation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockZTranslation->CreatePropertyValueWidget() ] ] ]
1772   Операция — ConstraintsGroup.AddWidgetRow() .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBodyInstanceCustomizationHelper::IsDOFMode, EDOFMode::SixDOF))) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LockRotationLabel", "Lock Rotation")) .ToolTipText(LOCTEXT("LockRotationTooltip", "Locks rotation about the specified axis")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockXRotation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockXRotation->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockYRotation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockYRotation->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bLockZRotation->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bLockZRotation->CreatePropertyValueWidget() ] ] ]
1837   Вызывает ConstraintsGroup.AddPropertyRow(CustomDOFPlaneNormal).Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBodyInstanceCustomizationHelper::IsDOFMode, EDOFMode::CustomPlane)))
1838   Вызывает ConstraintsGroup.AddPropertyRow(bLockTranslation).Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBodyInstanceCustomizationHelper::IsDOFMode, EDOFMode::CustomPlane)))
1839   Вызывает ConstraintsGroup.AddPropertyRow(bLockRotation).Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBodyInstanceCustomizationHelper::IsDOFMode, EDOFMode::CustomPlane)))
1840   Вызывает ConstraintsGroup.AddPropertyRow(DOFModeProperty.ToSharedRef())
```

<a id="sym-1026039"></a>

## FBodyInstanceCustomization::FBodyInstanceCustomization

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 55 · prototype

```
FBodyInstanceCustomization::FBodyInstanceCustomization()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025975)

<a id="sym-1026040"></a>

## FBodyInstanceCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 57 · function

```
TSharedRef<IPropertyTypeCustomization> FBodyInstanceCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBodyInstanceCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MakeShareable( new FBodyInstanceCustomization )
```

<a id="sym-1026041"></a>

## FBodyInstanceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 63 · prototype

```
void FBodyInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026042"></a>

## FBodyInstanceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 64 · prototype

```
void FBodyInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025982)

<a id="sym-1026043"></a>

## FBodyInstanceCustomization::OnSimulatePhysicsChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 69 · prototype

```
void FBodyInstanceCustomization::OnSimulatePhysicsChanged()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025998)

Комментарий исходника

```
Simulate physics toggle
```

<a id="sym-1026044"></a>

## FBodyInstanceCustomization::MakeCollisionProfileComboWidget

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 72 · prototype

```
TSharedRef<SWidget> FBodyInstanceCustomization::MakeCollisionProfileComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025997)

Комментарий исходника

```
Profile combo related
```

<a id="sym-1026045"></a>

## FBodyInstanceCustomization::OnCollisionProfileChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 73 · prototype

```
void FBodyInstanceCustomization::OnCollisionProfileChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026001)

<a id="sym-1026046"></a>

## FBodyInstanceCustomization::GetCollisionProfileComboBoxContent

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 74 · prototype

```
FText FBodyInstanceCustomization::GetCollisionProfileComboBoxContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026011)

<a id="sym-1026047"></a>

## FBodyInstanceCustomization::GetCollisionProfileComboBoxToolTip

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 75 · prototype

```
FText FBodyInstanceCustomization::GetCollisionProfileComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026012)

<a id="sym-1026048"></a>

## FBodyInstanceCustomization::OnCollisionProfileComboOpening

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 76 · prototype

```
void FBodyInstanceCustomization::OnCollisionProfileComboOpening()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025999)

<a id="sym-1026049"></a>

## FBodyInstanceCustomization::MakeObjectTypeComboWidget

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 79 · prototype

```
TSharedRef<SWidget> FBodyInstanceCustomization::MakeObjectTypeComboWidget(TSharedPtr<FString> InItem)
```

Комментарий исходника

```
Movement channel related
```

<a id="sym-1026050"></a>

## FBodyInstanceCustomization::OnObjectTypeChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 80 · prototype

```
void FBodyInstanceCustomization::OnObjectTypeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025995)

<a id="sym-1026051"></a>

## FBodyInstanceCustomization::GetObjectTypeComboBoxContent

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 81 · prototype

```
FText FBodyInstanceCustomization::GetObjectTypeComboBoxContent() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025996)

<a id="sym-1026052"></a>

## FBodyInstanceCustomization::InitializeObjectTypeComboList

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 82 · prototype

```
int32 FBodyInstanceCustomization::InitializeObjectTypeComboList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1026053"></a>

## FBodyInstanceCustomization::SetToDefaultProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 85 · prototype

```
void FBodyInstanceCustomization::SetToDefaultProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026003)

Комментарий исходника

```
set to default for profile setting
```

<a id="sym-1026054"></a>

## FBodyInstanceCustomization::ShouldShowResetToDefaultProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 86 · prototype

```
bool FBodyInstanceCustomization::ShouldShowResetToDefaultProfile() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026004)

<a id="sym-1026055"></a>

## FBodyInstanceCustomization::SetToDefaultResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 88 · prototype

```
void FBodyInstanceCustomization::SetToDefaultResponse(int32 ValidIndex)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026005)

<a id="sym-1026056"></a>

## FBodyInstanceCustomization::ShouldShowResetToDefaultResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 89 · prototype

```
bool FBodyInstanceCustomization::ShouldShowResetToDefaultResponse(int32 ValidIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026006)

<a id="sym-1026057"></a>

## FBodyInstanceCustomization::OnCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 92 · prototype

```
void FBodyInstanceCustomization::OnCollisionChannelChanged(ECheckBoxState InNewValue,int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026013)

Комментарий исходника

```
collision channel check boxes
```

<a id="sym-1026058"></a>

## FBodyInstanceCustomization::IsCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 93 · prototype

```
ECheckBoxState FBodyInstanceCustomization::IsCollisionChannelChecked(int32 ValidIndex,ECollisionResponse InCollisionResponse) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026017)

<a id="sym-1026059"></a>

## FBodyInstanceCustomization::OnAllCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 95 · prototype

```
void FBodyInstanceCustomization::OnAllCollisionChannelChanged(ECheckBoxState InNewValue,ECollisionResponse InCollisionResponse)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026018)

Комментарий исходника

```
all collision channel check boxes
```

<a id="sym-1026060"></a>

## FBodyInstanceCustomization::IsAllCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 96 · prototype

```
ECheckBoxState FBodyInstanceCustomization::IsAllCollisionChannelChecked(ECollisionResponse InCollisionResponse) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026019)

<a id="sym-1026061"></a>

## FBodyInstanceCustomization::ShouldEnableCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 99 · prototype

```
bool FBodyInstanceCustomization::ShouldEnableCustomCollisionSetup() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026009)

Комментарий исходника

```
should show custom prop
```

<a id="sym-1026062"></a>

## FBodyInstanceCustomization::ShouldShowCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 100 · prototype

```
EVisibility FBodyInstanceCustomization::ShouldShowCustomCollisionSetup() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026010)

<a id="sym-1026063"></a>

## FBodyInstanceCustomization::IsCollisionEnabled

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 102 · prototype

```
bool FBodyInstanceCustomization::IsCollisionEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026008)

<a id="sym-1026064"></a>

## FBodyInstanceCustomization::AreAllCollisionUsingDefault

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 105 · prototype

```
bool FBodyInstanceCustomization::AreAllCollisionUsingDefault() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026007)

Комментарий исходника

```
whether we can edit collision or if we're getting it from a default
```

<a id="sym-1026065"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 108 · prototype

```
void FBodyInstanceCustomization::CreateCustomCollisionSetup(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder)
```

Комментарий исходника

```
utility functions between property and struct
```

<a id="sym-1026066"></a>

## FBodyInstanceCustomization::SetCollisionResponseContainer

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 109 · prototype

```
void FBodyInstanceCustomization::SetCollisionResponseContainer(const FCollisionResponseContainer & ResponseContainer)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026020)

<a id="sym-1026067"></a>

## FBodyInstanceCustomization::SetResponse

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 110 · prototype

```
void FBodyInstanceCustomization::SetResponse(int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026016)

<a id="sym-1026068"></a>

## FBodyInstanceCustomization::UpdateCollisionProfile

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 111 · prototype

```
void FBodyInstanceCustomization::UpdateCollisionProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026002)

<a id="sym-1026069"></a>

## FBodyInstanceCustomization::GetProfileString

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 112 · prototype

```
TSharedPtr<FString> FBodyInstanceCustomization::GetProfileString(FName ProfileName) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025987)

<a id="sym-1026070"></a>

## FBodyInstanceCustomization::UpdateValidCollisionChannels

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 114 · prototype

```
void FBodyInstanceCustomization::UpdateValidCollisionChannels()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025988)

<a id="sym-1026071"></a>

## FBodyInstanceCustomization::RefreshCollisionProfiles

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 116 · prototype

```
void FBodyInstanceCustomization::RefreshCollisionProfiles()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025978)

<a id="sym-1026072"></a>

## FBodyInstanceCustomization::GetDefaultCollisionProvider

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 118 · prototype

```
UStaticMeshComponent * FBodyInstanceCustomization::GetDefaultCollisionProvider(const FBodyInstance * BI) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025976)

<a id="sym-1026073"></a>

## FBodyInstanceCustomization::MarkAllBodiesDefaultCollision

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 119 · prototype

```
void FBodyInstanceCustomization::MarkAllBodiesDefaultCollision(bool bUseDefaultCollision)
```

[Разбор связанной реализации](symbols-1026.md#sym-1026000)

<a id="sym-1026074"></a>

## FBodyInstanceCustomization::CanUseDefaultCollision

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 120 · prototype

```
bool FBodyInstanceCustomization::CanUseDefaultCollision() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025977)

<a id="sym-1026075"></a>

## FBodyInstanceCustomization::CanShowDefaultCollision

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 121 · prototype

```
bool FBodyInstanceCustomization::CanShowDefaultCollision() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1026076"></a>

## FBodyInstanceCustomization::GetNumberOfSpecialProfiles

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 122 · prototype

```
int32 FBodyInstanceCustomization::GetNumberOfSpecialProfiles() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025984)

<a id="sym-1026077"></a>

## FBodyInstanceCustomization::GetCustomIndex

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 123 · prototype

```
int32 FBodyInstanceCustomization::GetCustomIndex() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025985)

<a id="sym-1026078"></a>

## FBodyInstanceCustomization::GetDefaultIndex

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 124 · prototype

```
int32 FBodyInstanceCustomization::GetDefaultIndex() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025986)

<a id="sym-1026079"></a>

## FBodyInstanceCustomizationHelper::FBodyInstanceCustomizationHelper

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 160 · prototype

```
FBodyInstanceCustomizationHelper::FBodyInstanceCustomizationHelper(const TArray<TWeakObjectPtr<UObject>> & InObjectsCustomized)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026021)

<a id="sym-1026080"></a>

## FBodyInstanceCustomizationHelper::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 161 · prototype

```
void FBodyInstanceCustomizationHelper::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026023)

<a id="sym-1026081"></a>

## FBodyInstanceCustomizationHelper::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 162 · prototype

```
void FBodyInstanceCustomizationHelper::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler,TFunction<void (TSharedRef<IPropertyHandle>)> CustomizeCoMNudge)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026024)

<a id="sym-1026082"></a>

## FBodyInstanceCustomizationHelper::UpdateFilters

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 165 · prototype

```
void FBodyInstanceCustomizationHelper::UpdateFilters()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026022)

<a id="sym-1026083"></a>

## FBodyInstanceCustomizationHelper::IsSimulatePhysicsEditable

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 166 · prototype

```
bool FBodyInstanceCustomizationHelper::IsSimulatePhysicsEditable() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026026)

<a id="sym-1026084"></a>

## FBodyInstanceCustomizationHelper::OnGetBodyMass

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 168 · prototype

```
TOptional<float> FBodyInstanceCustomizationHelper::OnGetBodyMass() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026034)

<a id="sym-1026085"></a>

## FBodyInstanceCustomizationHelper::OnSetBodyMass

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 169 · prototype

```
void FBodyInstanceCustomizationHelper::OnSetBodyMass(float InBodyMass,ETextCommit::Type Commit)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026033)

<a id="sym-1026086"></a>

## FBodyInstanceCustomizationHelper::IsBodyMassReadOnly

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 170 · prototype

```
bool FBodyInstanceCustomizationHelper::IsBodyMassReadOnly() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026028)

<a id="sym-1026087"></a>

## FBodyInstanceCustomizationHelper::IsMassVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 171 · prototype

```
EVisibility FBodyInstanceCustomizationHelper::IsMassVisible(bool bOverrideMass) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026027)

<a id="sym-1026088"></a>

## FBodyInstanceCustomizationHelper::IsBodyMassEnabled

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 172 · function

```
bool FBodyInstanceCustomizationHelper::IsBodyMassEnabled() const
```

AST · строки 172–172

```
172 Возвращает !IsBodyMassReadOnly()
```

<a id="sym-1026089"></a>

## FBodyInstanceCustomizationHelper::AddMassInKg

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 173 · prototype

```
void FBodyInstanceCustomizationHelper::AddMassInKg(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026036)

<a id="sym-1026090"></a>

## FBodyInstanceCustomizationHelper::AddBodyConstraint

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 174 · prototype

```
void FBodyInstanceCustomizationHelper::AddBodyConstraint(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026038)

<a id="sym-1026091"></a>

## FBodyInstanceCustomizationHelper::AddMaxAngularVelocity

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 175 · prototype

```
void FBodyInstanceCustomizationHelper::AddMaxAngularVelocity(IDetailCategoryBuilder & PhysicsCategory,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026037)

<a id="sym-1026092"></a>

## FBodyInstanceCustomizationHelper::IsAutoWeldVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 177 · prototype

```
EVisibility FBodyInstanceCustomizationHelper::IsAutoWeldVisible() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026032)

<a id="sym-1026093"></a>

## FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 179 · prototype

```
EVisibility FBodyInstanceCustomizationHelper::IsMaxAngularVelocityVisible(bool bOverrideMaxAngularVelocity) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026031)

<a id="sym-1026094"></a>

## FBodyInstanceCustomizationHelper::OnGetBodyMaxAngularVelocity

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 180 · prototype

```
TOptional<float> FBodyInstanceCustomizationHelper::OnGetBodyMaxAngularVelocity() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026029)

<a id="sym-1026095"></a>

## FBodyInstanceCustomizationHelper::IsMaxAngularVelocityReadOnly

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 182 · prototype

```
bool FBodyInstanceCustomizationHelper::IsMaxAngularVelocityReadOnly() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026030)

<a id="sym-1026096"></a>

## FBodyInstanceCustomizationHelper::IsDOFMode

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.h, строка 183 · prototype

```
EVisibility FBodyInstanceCustomizationHelper::IsDOFMode(EDOFMode::Type Mode) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026035)

<a id="sym-1026097"></a>

## FBodySetupDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 40 · function

```
TSharedRef<IDetailCustomization> FBodySetupDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBodySetupDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable( new FBodySetupDetails )
```

<a id="sym-1026098"></a>

## FBodySetupDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 45 · function

```
void FBodySetupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 45–114

```
49 Объявляет — static const FName CollisionCategoryName(TEXT("Collision"));
51 Если ( DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, DefaultInstance))->IsValidHandle() )
53   Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
54   Объявляет — TSharedPtr<IPropertyHandle> BodyInstanceHandler = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, DefaultInstance));
56   Записывает в BodyInstanceCustomizationHelper значение MakeShareable(new FBodyInstanceCustomizationHelper(ObjectsCustomized))
57   Вызывает BodyInstanceCustomizationHelper->CustomizeDetails(DetailBuilder, BodyInstanceHandler.ToSharedRef(), [this, &DetailBuilder](TSharedRef<IPropertyHandle> BodyInstanceHandle) { this->CustomizeCoMNudge(DetailBuilder, BodyInstanceHandle); })
59   Объявляет — IDetailCategoryBuilder& CollisionCategory = DetailBuilder.EditCategory("Collision");
60   Вызывает DetailBuilder.HideProperty(BodyInstanceHandler)
62   Объявляет — TSharedPtr<IPropertyHandle> CollisionTraceHandler = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, CollisionTraceFlag));
63   Вызывает DetailBuilder.HideProperty(CollisionTraceHandler)
66   Объявляет — uint32 NumChildren = 0;
67   Вызывает BodyInstanceHandler->GetNumChildren(NumChildren)
70   Цикл — for (uint32 ChildIndex=0; ChildIndex < NumChildren; ++ChildIndex)
72     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = BodyInstanceHandler->GetChildHandle(ChildIndex);
73     Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(ChildProperty->GetProperty());
74     Если (CategoryName == CollisionCategoryName)
76       Вызывает CollisionCategory.AddProperty(ChildProperty)
81 Записывает в CollisionReponseHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBodySetup, CollisionReponse))
82 Объявляет — TWeakPtr<IPropertyHandle> WeakCollisionReponseHandle = CollisionReponseHandle;
84 Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(CollisionCategoryName);
85 Операция — DetailCategoryBuilder.AddProperty(CollisionReponseHandle) .CustomWidget() .NameContent() [ CollisionReponseHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([WeakCollisionReponseHandle]() { int Value = 0; if(WeakCollisionReponseHandle.IsValid() && WeakCollisionReponseHandle.Pin()->GetValue(Value) == FPropertyAccess::Success) { return (Value == EBodyCollisionResponse::BodyCollision_Enabled) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([WeakCollisionReponseHandle](ECheckBoxState InCheckBoxState) { if(WeakCollisionReponseHandle.IsValid()) { int Value = InCheckBoxState == ECheckBoxState::Checked ? EBodyCollisionResponse::BodyCollision_Enabled : EBodyCollisionResponse::BodyCollision_Disabled; WeakCollisionReponseHandle.Pin()->SetValue(Value); } }) ]
```

<a id="sym-1026099"></a>

## FBodySetupDetails::CustomizeDetails::__anondfdac8290102

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 57 · function

```
FBodySetupDetails::CustomizeDetails::__anondfdac8290102(TSharedRef<IPropertyHandle> BodyInstanceHandle)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this, &DetailBuilder]
57 Вызывает this->CustomizeCoMNudge(DetailBuilder, BodyInstanceHandle)
```

<a id="sym-1026100"></a>

## FBodySetupDetails::CustomizeDetails::__anondfdac8290202

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 95 · function

```
FBodySetupDetails::CustomizeDetails::__anondfdac8290202()
```

Лямбда AST · строки 95–103

```
94 Захват лямбды — [WeakCollisionReponseHandle]
96 Объявляет — int Value = 0;
97 Если (WeakCollisionReponseHandle.IsValid() && WeakCollisionReponseHandle.Pin()->GetValue(Value) == FPropertyAccess::Success)
99   Возвращает (Value == EBodyCollisionResponse::BodyCollision_Enabled) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
102 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1026101"></a>

## FBodySetupDetails::CustomizeDetails::__anondfdac8290302

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 105 · function

```
FBodySetupDetails::CustomizeDetails::__anondfdac8290302(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [WeakCollisionReponseHandle]
106 Если (WeakCollisionReponseHandle.IsValid())
108   Объявляет — int Value = InCheckBoxState == ECheckBoxState::Checked ? EBodyCollisionResponse::BodyCollision_Enabled : EBodyCollisionResponse::BodyCollision_Disabled;
109   Вызывает WeakCollisionReponseHandle.Pin()->SetValue(Value)
```

<a id="sym-1026102"></a>

## FSkeletalBodySetupDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 117 · function

```
TSharedRef<IDetailCustomization> FSkeletalBodySetupDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSkeletalBodySetupDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает MakeShareable(new FSkeletalBodySetupDetails)
```

<a id="sym-1026103"></a>

## FSkeletalBodySetupDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 123 · function

```
void FSkeletalBodySetupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 123–218

```
125 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
127 Объявляет — IDetailCategoryBuilder& Cat = DetailBuilder.EditCategory(TEXT("PhysicalAnimation"));
129 Объявляет — const TArray<TWeakObjectPtr<UObject>>& ObjectsCustomizedLocal = ObjectsCustomized;
130 Объявляет — auto PhysAnimEditable = [ObjectsCustomizedLocal]() -> bool { bool bVisible = ObjectsCustomizedLocal.Num() > 0; for (TWeakObjectPtr<UObject> WeakObj : ObjectsCustomizedLocal) { if (USkeletalBodySetup* BS = Cast<USkeletalBodySetup>(WeakObj.Get())) { if (!BS->FindPhysicalAnimationProfile(BS->GetCurrentPhysicalAnimationProfileName())) { bVisible = false; break; } } else { bVisible = false; break; } } return bVisible; };
153 Объявляет — TAttribute<EVisibility> PhysAnimVisible = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([PhysAnimEditable]() { return PhysAnimEditable() == true ? EVisibility::Visible : EVisibility::Collapsed; }));
158 Объявляет — TAttribute<EVisibility> NewPhysAnimButtonVisible = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([PhysAnimEditable]() { return PhysAnimEditable() == true ? EVisibility::Collapsed : EVisibility::Visible; }));
163 Объявляет — IDetailCategoryBuilder& PhysicsCat = DetailBuilder.EditCategory(TEXT("Physics"));
164 Вызывает PhysicsCat.HeaderContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text_Lambda([ObjectsCustomizedLocal]() { if (ObjectsCustomizedLocal.Num() > 0) { if (USkeletalBodySetup* BS = Cast<USkeletalBodySetup>(ObjectsCustomizedLocal[0].Get())) { FName CurrentProfileName = BS->GetCurrentPhysicalAnimationProfileName(); if(CurrentProfileName != NAME_None) { if(BS->FindPhysicalAnimationProfile(CurrentProfileName) != nullptr) { return FText::Format(LOCTEXT("ProfileFormatAssigned", "Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName)); } else { return FText::Format(LOCTEXT("ProfileFormatNotAssigned", "Not Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName)); } } else { return LOCTEXT("ProfileFormatNone", "Current Profile: <RichTextBlock.Bold>None</>"); } } } return FText(); }) ] )
203 Объявляет — TSharedPtr<IPropertyHandle> PhysicalAnimationProfile = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USkeletalBodySetup, CurrentPhysicalAnimationProfile));
204 Вызывает PhysicalAnimationProfile->MarkHiddenByCustomization()
206 Объявляет — uint32 NumChildren = 0;
207 Объявляет — TSharedPtr<IPropertyHandle> ProfileData = PhysicalAnimationProfile->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPhysicalAnimationProfile, PhysicalAnimationData));
208 Вызывает ProfileData->GetNumChildren(NumChildren)
209 Цикл — for(uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
211   Объявляет — TSharedPtr<IPropertyHandle> Child = ProfileData->GetChildHandle(ChildIdx);
212   Если (!Child->IsCustomized())
214     Вызывает Cat.AddProperty(Child) .Visibility(PhysAnimVisible)
```

<a id="sym-1026104"></a>

## FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290402

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 131 · function

```
bool FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290402()
```

Лямбда AST · строки 131–151

```
130 Захват лямбды — [ObjectsCustomizedLocal]
132 Объявляет — bool bVisible = ObjectsCustomizedLocal.Num() > 0;
133 Перебор — for (TWeakObjectPtr<UObject> WeakObj : ObjectsCustomizedLocal)
135   Если (USkeletalBodySetup* BS = Cast<USkeletalBodySetup>(WeakObj.Get()))
137     Если (!BS->FindPhysicalAnimationProfile(BS->GetCurrentPhysicalAnimationProfileName()))
139       Записывает в bVisible значение false
140       Выходит из ближайшего цикла или switch — break;
143   Иначе
145     Записывает в bVisible значение false
146     Выходит из ближайшего цикла или switch — break;
150 Возвращает bVisible
```

<a id="sym-1026105"></a>

## FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290502

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 154 · function

```
FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290502()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [PhysAnimEditable]
155 Возвращает PhysAnimEditable() == true ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026106"></a>

## FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290602

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 159 · function

```
FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290602()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [PhysAnimEditable]
160 Возвращает PhysAnimEditable() == true ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1026107"></a>

## FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290702

Source/Editor/DetailCustomizations/Private/BodySetupDetails.cpp, строка 174 · function

```
FSkeletalBodySetupDetails::CustomizeDetails::__anondfdac8290702()
```

Лямбда AST · строки 174–199

```
173 Захват лямбды — [ObjectsCustomizedLocal]
175 Если (ObjectsCustomizedLocal.Num() > 0)
177   Если (USkeletalBodySetup* BS = Cast<USkeletalBodySetup>(ObjectsCustomizedLocal[0].Get()))
179     Объявляет — FName CurrentProfileName = BS->GetCurrentPhysicalAnimationProfileName();
180     Если (CurrentProfileName != NAME_None)
182       Если (BS->FindPhysicalAnimationProfile(CurrentProfileName) != nullptr)
184         Возвращает FText::Format(LOCTEXT("ProfileFormatAssigned", "Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName))
186       Иначе
188         Возвращает FText::Format(LOCTEXT("ProfileFormatNotAssigned", "Not Assigned to Profile: <RichTextBlock.Bold>{0}</>"), FText::FromName(CurrentProfileName))
191     Иначе
193       Возвращает LOCTEXT("ProfileFormatNone", "Current Profile: <RichTextBlock.Bold>None</>")
198 Возвращает FText()
```

<a id="sym-1026108"></a>

## FBodySetupDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 21 · prototype

```
UE_API TSharedRef<IDetailCustomization> FBodySetupDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026097)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026109"></a>

## FBodySetupDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 24 · prototype

```
UE_API void FBodySetupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026098)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026110"></a>

## FBodySetupDetails::CustomizeCoMNudge

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 26 · function

```
void FBodySetupDetails::CustomizeCoMNudge(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> BodyInstanceHandler)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1026111"></a>

## FBodySetupDetails::AddPhysicalAnimation

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 29 · prototype

```
UE_API void FBodySetupDetails::AddPhysicalAnimation(IDetailLayoutBuilder & DetailBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1026112"></a>

## FSkeletalBodySetupDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 43 · prototype

```
TSharedRef<IDetailCustomization> FSkeletalBodySetupDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026102)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026113"></a>

## FSkeletalBodySetupDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BodySetupDetails.h, строка 46 · prototype

```
void FSkeletalBodySetupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026103)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026114"></a>

## FBoundsCopyComponentDetailsCustomization::FBoundsCopyComponentDetailsCustomization

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 34 · function

```
FBoundsCopyComponentDetailsCustomization::FBoundsCopyComponentDetailsCustomization()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1026115"></a>

## FBoundsCopyComponentDetailsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 38 · function

```
TSharedRef<IDetailCustomization> FBoundsCopyComponentDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBoundsCopyComponentDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MakeShareable(new FBoundsCopyComponentDetailsCustomization)
```

<a id="sym-1026116"></a>

## FBoundsCopyComponentDetailsCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 43 · function

```
void FBoundsCopyComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 43–178

```
46 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
47 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
48 Если (ObjectsBeingCustomized.Num() > 1)
50   Завершает вызов без значения
52 Записывает в BoundsCopyComponent значение Cast<UBoundsCopyComponent>(ObjectsBeingCustomized[0].Get())
53 Если (!BoundsCopyComponent.IsValid())
55   Завершает вызов без значения
59 Объявляет — IDetailCategoryBuilder& BoundsCategory = DetailBuilder.EditCategory("TransformFromBounds", FText::GetEmpty(), ECategoryPriority::Important);
62 Объявляет — TSharedPtr<IPropertyHandle> SourceActorValue = DetailBuilder.GetProperty("BoundsSourceActor");
63 Вызывает DetailBuilder.HideProperty(SourceActorValue)
65 Операция — BoundsCategory.AddCustomRow(SourceActorValue->GetPropertyDisplayName()) .NameContent() [ SourceActorValue->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) [ SourceActorValue->CreatePropertyValueWidget() ]
77 Операция — BoundsCategory .AddCustomRow(LOCTEXT("Button_CopyRotation", "Copy Rotation")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_CopyRotation", "Copy Rotation")) ] .ValueContent() .MinDesiredWidth(125.f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2.f) .Text(LOCTEXT("Button_Copy", "Copy")) .ToolTipText(LOCTEXT("Button_CopyRotation_Tooltip", "Set the actor rotation to match the source actor")) .OnClicked(this, &FBoundsCopyComponentDetailsCustomization::SetRotation) .IsEnabled(this, &FBoundsCopyComponentDetailsCustomization::IsCopyEnabled) ]
98 Объявляет — const FText CheckboxCopy_X_Tooltip = LOCTEXT("CheckboxCopy_X_Tooltip", "Limit the change to the X component of the bounds");
99 Объявляет — const FText CheckboxCopy_Y_Tooltip = LOCTEXT("CheckboxCopy_Y_Tooltip", "Limit the change to the Y component of the bounds");
100 Объявляет — const FText CheckboxCopy_Z_Tooltip = LOCTEXT("CheckboxCopy_Z_Tooltip", "Limit the change to the Z component of the bounds");
102 Операция — BoundsCategory .AddCustomRow(LOCTEXT("Button_CopyBounds", "Copy Bounds")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_CopyBounds", "Copy Bounds")) ] .ValueContent() .MinDesiredWidth(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2.f) .Text(LOCTEXT("Button_Copy", "Copy")) .ToolTipText(LOCTEXT("Button_CopyBounds_Tooltip", "Set the actor transform so that it includes the full bounds of the source actor")) .OnClicked(this, &FBoundsCopyComponentDetailsCustomization::SetTransformToBounds) .IsEnabled(this, &FBoundsCopyComponentDetailsCustomization::IsCopyEnabled) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsXChanged) .IsChecked(this, &FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsXChecked) .IsEnabled(this, &FBoundsCopyComponentDetailsCustomization::IsCopyEnabled) .ToolTipText(CheckboxCopy_X_Tooltip) [ SNew(STextBlock) .Text(LOCTEXT("CheckboxCopy_X", "X")) .ToolTipText(CheckboxCopy_X_Tooltip) .MinDesiredWidth(10.0f) ] ] + SHorizontalBox::Slot() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsYChanged) .IsChecked(this, &FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsYChecked) .IsEnabled(this, &FBoundsCopyComponentDetailsCustomization::IsCopyEnabled) .ToolTipText(CheckboxCopy_Y_Tooltip) [ SNew(STextBlock) .Text(LOCTEXT("CheckboxCopy_Y", "Y")) .ToolTipText(CheckboxCopy_Y_Tooltip) .MinDesiredWidth(10.0f) ] ] + SHorizontalBox::Slot() [ SNew(SCheckBox) .OnCheckStateChanged(this, &FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsZChanged) .IsChecked(this, &FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsZChecked) .IsEnabled(this, &FBoundsCopyComponentDetailsCustomization::IsCopyEnabled) .ToolTipText(CheckboxCopy_Z_Tooltip) [ SNew(STextBlock) .Text(LOCTEXT("CheckboxCopy_Z", "Z")) .ToolTipText(CheckboxCopy_Z_Tooltip) .MinDesiredWidth(10.0f) ] ] ] ] ]
```

<a id="sym-1026117"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsXChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 180 · function

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsXChanged(ECheckBoxState NewState)
```

AST · строки 180–186

```
182 Если (BoundsCopyComponent.IsValid())
184   Записывает в BoundsCopyComponent->bCopyXBounds значение !BoundsCopyComponent->bCopyXBounds
```

<a id="sym-1026118"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsYChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 188 · function

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsYChanged(ECheckBoxState NewState)
```

AST · строки 188–194

```
190 Если (BoundsCopyComponent.IsValid())
192   Записывает в BoundsCopyComponent->bCopyYBounds значение !BoundsCopyComponent->bCopyYBounds
```

<a id="sym-1026119"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsZChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 196 · function

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsZChanged(ECheckBoxState NewState)
```

AST · строки 196–202

```
198 Если (BoundsCopyComponent.IsValid())
200   Записывает в BoundsCopyComponent->bCopyZBounds значение !BoundsCopyComponent->bCopyZBounds
```

<a id="sym-1026120"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsXChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 204 · function

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsXChecked() const
```

AST · строки 204–207

```
206 Возвращает BoundsCopyComponent.IsValid() ? (BoundsCopyComponent->bCopyXBounds ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
```

<a id="sym-1026121"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsYChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 209 · function

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsYChecked() const
```

AST · строки 209–212

```
211 Возвращает BoundsCopyComponent.IsValid() ? (BoundsCopyComponent->bCopyYBounds ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
```

<a id="sym-1026122"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsZChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 214 · function

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsZChecked() const
```

AST · строки 214–217

```
216 Возвращает BoundsCopyComponent.IsValid() ? (BoundsCopyComponent->bCopyZBounds ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) : ECheckBoxState::Undetermined
```

<a id="sym-1026123"></a>

## FBoundsCopyComponentDetailsCustomization::IsCopyEnabled

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 219 · function

```
bool FBoundsCopyComponentDetailsCustomization::IsCopyEnabled() const
```

AST · строки 219–222

```
221 Возвращает BoundsCopyComponent.IsValid() && BoundsCopyComponent->BoundsSourceActor.IsValid()
```

<a id="sym-1026124"></a>

## FBoundsCopyComponentDetailsCustomization::SetRotation

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 224 · function

```
FReply FBoundsCopyComponentDetailsCustomization::SetRotation()
```

AST · строки 224–229

```
226 Объявляет — FScopedTransaction BakeTransaction(LOCTEXT("Transaction_CopyRotation", "Copy Rotation"));
227 Вызывает BoundsCopyComponent->SetRotation()
228 Возвращает FReply::Handled()
```

<a id="sym-1026125"></a>

## FBoundsCopyComponentDetailsCustomization::SetTransformToBounds

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.cpp, строка 231 · function

```
FReply FBoundsCopyComponentDetailsCustomization::SetTransformToBounds()
```

AST · строки 231–236

```
233 Объявляет — FScopedTransaction BakeTransaction(LOCTEXT("Transaction_CopyBounds", "Copy Bounds"));
234 Вызывает BoundsCopyComponent->SetTransformToBounds()
235 Возвращает FReply::Handled()
```

<a id="sym-1026126"></a>

## FBoundsCopyComponentDetailsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FBoundsCopyComponentDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026115)

<a id="sym-1026127"></a>

## FBoundsCopyComponentDetailsCustomization::FBoundsCopyComponentDetailsCustomization

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 24 · prototype

```
FBoundsCopyComponentDetailsCustomization::FBoundsCopyComponentDetailsCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026114)

<a id="sym-1026128"></a>

## FBoundsCopyComponentDetailsCustomization::SetRotation

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 27 · prototype

```
FReply FBoundsCopyComponentDetailsCustomization::SetRotation()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026124)

Комментарий исходника

```
Callback for Copy Rotation button
```

<a id="sym-1026129"></a>

## FBoundsCopyComponentDetailsCustomization::SetTransformToBounds

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 29 · prototype

```
FReply FBoundsCopyComponentDetailsCustomization::SetTransformToBounds()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026125)

Комментарий исходника

```
Callback for Copy Bounds button
```

<a id="sym-1026130"></a>

## FBoundsCopyComponentDetailsCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 32 · prototype

```
void FBoundsCopyComponentDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026116)

Комментарий исходника

```
~ Begin IDetailCustomization Interface.
```

<a id="sym-1026131"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsXChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 36 · prototype

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsXChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026117)

<a id="sym-1026132"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsYChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 37 · prototype

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsYChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026118)

<a id="sym-1026133"></a>

## FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsZChanged

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 38 · prototype

```
void FBoundsCopyComponentDetailsCustomization::OnBoundsComponentsZChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026119)

<a id="sym-1026134"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsXChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 39 · prototype

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsXChecked() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026120)

<a id="sym-1026135"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsYChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 40 · prototype

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsYChecked() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026121)

<a id="sym-1026136"></a>

## FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsZChecked

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 41 · prototype

```
ECheckBoxState FBoundsCopyComponentDetailsCustomization::IsBoundsComponentsZChecked() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026122)

<a id="sym-1026137"></a>

## FBoundsCopyComponentDetailsCustomization::IsCopyEnabled

Source/Editor/DetailCustomizations/Private/BoundsCopyComponentDetails.h, строка 42 · prototype

```
bool FBoundsCopyComponentDetailsCustomization::IsCopyEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026123)

<a id="sym-1026138"></a>

## FBrushDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 64 · function

```
TSharedRef<IDetailCustomization> FBrushDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBrushDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MakeShareable( new FBrushDetails )
```

<a id="sym-1026139"></a>

## FBrushDetails::~FBrushDetails

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 69 · function

```
FBrushDetails::~FBrushDetails()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1026140"></a>

## FBrushDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 74 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBrushDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 74–261

```
76 Записывает в PropertyUtils значение InDetailLayout.GetPropertyUtilities()
79 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
80 Объявляет — TSharedRef<const FUICommandList> CommandBindings = LevelEditor.GetGlobalLevelEditorActions();
81 Объявляет — const FLevelEditorCommands& Commands = LevelEditor.GetLevelEditorCommands();
84 Объявляет — bool bHaveAVolume = false;
85 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = InDetailLayout.GetSelectedObjects();
86 Цикл — for (int32 ObjIdx = 0; ObjIdx < SelectedObjects.Num(); ObjIdx++)
88   Если (ABrush* Brush = Cast<ABrush>(SelectedObjects[ObjIdx].Get()))
90     Если (AVolume* Volume = Cast<AVolume>(Brush))
92       Записывает в bHaveAVolume значение true
95     Если (!FActorEditorUtils::IsABuilderBrush(Brush))
99       Вызывает SelectedBrushes.Add(Brush)
104 Объявляет — FMenuBuilder PolygonsMenuBuilder( true, CommandBindings );
106 Вызывает PolygonsMenuBuilder.BeginSection("BrushDetailsPolygons")
108 Вызывает PolygonsMenuBuilder.AddMenuEntry( Commands.MergePolys )
109 Вызывает PolygonsMenuBuilder.AddMenuEntry( Commands.SeparatePolys )
111 Вызывает PolygonsMenuBuilder.EndSection()
114 Объявляет — FMenuBuilder SolidityMenuBuilder( true, CommandBindings );
116 Вызывает SolidityMenuBuilder.AddMenuEntry( Commands.MakeSolid )
117 Вызывает SolidityMenuBuilder.AddMenuEntry( Commands.MakeSemiSolid )
118 Вызывает SolidityMenuBuilder.AddMenuEntry( Commands.MakeNonSolid )
121 Объявляет — FMenuBuilder OrderMenuBuilder( true, CommandBindings );
123 Вызывает OrderMenuBuilder.AddMenuEntry( Commands.OrderFirst )
124 Вызывает OrderMenuBuilder.AddMenuEntry( Commands.OrderLast )
128 Записывает в BrushBuilderHandle значение InDetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ABrush, BrushBuilder))
129 Объявляет — UObject* BrushBuilderObject = nullptr;
130 Вызывает BrushBuilderHandle->GetValue(BrushBuilderObject)
131 Если (BrushBuilderObject == nullptr)
133   Вызывает InDetailLayout.HideProperty("BrushBuilder")
135 Иначе
137   Вызывает BrushBuilderObject->SetFlags( RF_Transactional )
140 Объявляет — IDetailCategoryBuilder& BrushBuilderCategory = InDetailLayout.EditCategory( "BrushSettings", FText::GetEmpty() );
142 Вызывает BrushBuilderCategory.AddProperty( GET_MEMBER_NAME_CHECKED(ABrush, BrushType) )
143 Операция — BrushBuilderCategory.AddCustomRow( LOCTEXT("BrushShape", "Brush Shape") ) .NameContent() [ SNew( STextBlock ) .Text( LOCTEXT("BrushShape", "Brush Shape")) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() .MinDesiredWidth(105.f) .MaxDesiredWidth(105.f) [ SNew(SComboButton) .ToolTipText(LOCTEXT("BspModeBuildTooltip", "Rebuild this brush from a parametric builder.")) .OnGetMenuContent(this, &FBrushDetails::GenerateBuildMenuContent) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBrushDetails::GetBuilderText) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
166 Операция — BrushBuilderCategory.AddCustomRow( FText::GetEmpty(), true ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.0f) [ SNew(SComboButton) .ContentPadding(2.f) .ButtonContent() [ SNew(STextBlock) .Text(NSLOCTEXT("BrushDetails", "PolygonsMenu", "Polygons")) .ToolTipText(NSLOCTEXT("BrushDetails", "PolygonsMenu_ToolTip", "Polygon options")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .MenuContent() [ PolygonsMenuBuilder.MakeWidget() ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.0f) [ SNew(SComboButton) .ContentPadding(2.f) .Visibility(bHaveAVolume ? EVisibility::Collapsed : EVisibility::Visible) .ButtonContent() [ SNew(STextBlock) .Text(NSLOCTEXT("BrushDetails", "SolidityMenu", "Solidity")) .ToolTipText(NSLOCTEXT("BrushDetails", "SolidityMenu_ToolTip", "Solidity options")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .MenuContent() [ SolidityMenuBuilder.MakeWidget() ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.0f) [ SNew(SComboButton) .ContentPadding(2.f) .Visibility(bHaveAVolume ? EVisibility::Collapsed : EVisibility::Visible) .ButtonContent() [ SNew(STextBlock) .Text(NSLOCTEXT("BrushDetails", "OrderMenu", "Order")) .ToolTipText(NSLOCTEXT("BrushDetails", "OrderMenu_ToolTip", "Order options")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .MenuContent() [ OrderMenuBuilder.MakeWidget() ] ] ]
227 Объявляет — TSharedPtr< SHorizontalBox > BrushHorizontalBox;
229 Операция — BrushBuilderCategory.AddCustomRow( FText::GetEmpty(), true) [ SAssignNew(BrushHorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() [ SNew( SButton ) .ToolTipText( LOCTEXT("AlignBrushVerts_Tooltip", "Aligns each vertex of the brush to the grid.") ) .OnClicked( FOnClicked::CreateSP(this, &FBrushDetails::ExecuteExecCommand, FString( TEXT("ACTOR ALIGN VERTS") ) ) ) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("AlignBrushVerts", "Align Brush Vertices") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] ]
246 Если (SelectedBrushes.Num() > 0)
248   Операция — BrushHorizontalBox->AddSlot() [ SNew( SButton ) .ToolTipText( LOCTEXT("CreateStaticMeshActor_Tooltip", "Creates a static mesh from selected brushes or volumes and replaces them in the scene with the new static mesh") ) .OnClicked( this, &FBrushDetails::OnCreateStaticMesh ) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("CreateStaticMeshActor", "Create Static Mesh") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
```

<a id="sym-1026141"></a>

## FBrushDetails::ExecuteExecCommand

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 263 · function

```
FReply FBrushDetails::ExecuteExecCommand(FString InCommand)
```

AST · строки 263–267

```
265 Вызывает GUnrealEd->Exec(GWorld, *InCommand)
266 Возвращает FReply::Handled()
```

<a id="sym-1026142"></a>

## FBrushDetails::GenerateBuildMenuContent

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 269 · function

```
TSharedRef<SWidget> FBrushDetails::GenerateBuildMenuContent()
```

AST · строки 269–290

```
271 Операция — class FBrushFilter : public IClassViewerFilter { public: virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) { return !InClass->HasAnyClassFlags(CLASS_NotPlaceable) && !InClass->HasAnyClassFlags(CLASS_Abstract) && InClass->IsChildOf(UBrushBuilder::StaticClass()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const class IUnloadedBlueprintData > InUnloadedClassData, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) { return false; } }
285 Объявляет — FClassViewerInitializationOptions Options;
286 Вызывает Options.ClassFilters.Add(MakeShareable(new FBrushFilter))
287 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
288 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::ListView
289 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &FBrushDetails::OnClassPicked))
```

<a id="sym-1026143"></a>

## FBrushDetails::GenerateBuildMenuContent::FBrushFilter::IsClassAllowed

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 274 · function

```
bool FBrushDetails::GenerateBuildMenuContent::FBrushFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 274–277

```
276 Возвращает !InClass->HasAnyClassFlags(CLASS_NotPlaceable) && !InClass->HasAnyClassFlags(CLASS_Abstract) && InClass->IsChildOf(UBrushBuilder::StaticClass())
```

<a id="sym-1026144"></a>

## FBrushDetails::GenerateBuildMenuContent::FBrushFilter::IsUnloadedClassAllowed

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 279 · function

```
bool FBrushDetails::GenerateBuildMenuContent::FBrushFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–282

```
281 Возвращает false
```

<a id="sym-1026145"></a>

## FBrushDetails::OnClassPicked

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 292 · function

```
void FBrushDetails::OnClassPicked(UClass * InChosenClass)
```

AST · строки 292–338

```
294 Вызывает FSlateApplication::Get().DismissAllMenus()
296 Объявляет — TArray<UObject*> OuterObjects;
297 Вызывает BrushBuilderHandle->GetOuterObjects(OuterObjects)
299 Операция — struct FNewBrushBuilder { UBrushBuilder* Builder; ABrush* Brush; }
305 Объявляет — TArray<FNewBrushBuilder> NewBuilders;
306 Объявляет — TArray<FString> NewObjectPaths;
308 Если (BrushBuilderHandle->IsValidHandle() && OuterObjects.Num() > 0)
310   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BrushSet", "Brush Set"));
311   Перебор — for (UObject* OuterObject : OuterObjects)
313     Объявляет — UBrushBuilder* NewUObject = NewObject<UBrushBuilder>(OuterObject, InChosenClass, NAME_None, RF_Transactional);
315     Объявляет — FNewBrushBuilder NewBuilder;
316     Записывает в NewBuilder.Builder значение NewUObject
317     Записывает в NewBuilder.Brush значение CastChecked<ABrush>(OuterObject)
319     Вызывает NewBuilders.Add(NewBuilder)
320     Вызывает NewObjectPaths.Add(NewUObject->GetPathName())
324   Перебор — for (FNewBrushBuilder& NewObject : NewBuilders)
326     Вызывает NewObject.Builder->Build(NewObject.Brush->GetWorld(), NewObject.Brush)
329   Вызывает BrushBuilderHandle->SetPerObjectValues(NewObjectPaths)
331   Вызывает GEditor->RebuildAlteredBSP()
333   Если (PropertyUtils.IsValid())
335     Вызывает PropertyUtils.Pin()->ForceRefresh()
```

<a id="sym-1026146"></a>

## FBrushDetails::GetBuilderText

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 340 · function

```
FText FBrushDetails::GetBuilderText() const
```

AST · строки 340–359

```
342 Объявляет — UObject* Object = nullptr;
343 Вызывает BrushBuilderHandle->GetValue(Object)
344 Если (Object != nullptr)
346   Объявляет — UBrushBuilder* BrushBuilder = CastChecked<UBrushBuilder>(Object);
347   Объявляет — const FText NameText = BrushBuilder->GetClass()->GetDisplayNameText();
348   Если (!NameText.IsEmpty())
350     Возвращает NameText
352   Иначе
354     Возвращает FText::FromString(FName::NameToDisplayString(BrushBuilder->GetClass()->GetName(), false))
358 Возвращает LOCTEXT("None", "None")
```

<a id="sym-1026147"></a>

## FBrushDetails::OnCreateStaticMesh

Source/Editor/DetailCustomizations/Private/BrushDetails.cpp, строка 364 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply FBrushDetails::OnCreateStaticMesh()
```

AST · строки 364–372

```
366 Объявляет — TArray<AActor*> ValidSelectedBrushes;
367 Вызывает CopyFromWeakArray(ValidSelectedBrushes, SelectedBrushes)
369 Вызывает UEditorActorSubsystem::ConvertActors(ValidSelectedBrushes, AStaticMeshActor::StaticClass(), TSet<FString>(), true)
371 Возвращает FReply::Handled()
```

<a id="sym-1026148"></a>

## FBrushDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FBrushDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026138)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026149"></a>

## FBrushDetails::~FBrushDetails

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 27 · prototype

```
FBrushDetails::~FBrushDetails()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026139)

<a id="sym-1026150"></a>

## FBrushDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 30 · prototype

```
void FBrushDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026151"></a>

## FBrushDetails::OnCreateStaticMesh

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 34 · prototype

```
FReply FBrushDetails::OnCreateStaticMesh()
```

Комментарий исходника

```
Callback for creating a static mesh from valid selected brushes.
```

<a id="sym-1026152"></a>

## FBrushDetails::ExecuteExecCommand

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 36 · prototype

```
FReply FBrushDetails::ExecuteExecCommand(FString InCommand)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026141)

<a id="sym-1026153"></a>

## FBrushDetails::GenerateBuildMenuContent

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 38 · prototype

```
TSharedRef<SWidget> FBrushDetails::GenerateBuildMenuContent()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026142)

<a id="sym-1026154"></a>

## FBrushDetails::OnClassPicked

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 40 · prototype

```
void FBrushDetails::OnClassPicked(UClass * InChosenClass)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026145)

<a id="sym-1026155"></a>

## FBrushDetails::GetBuilderText

Source/Editor/DetailCustomizations/Private/BrushDetails.h, строка 42 · prototype

```
FText FBrushDetails::GetBuilderText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026146)

<a id="sym-1026156"></a>

## FCameraCropSettingsCustomization::FCameraCropSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 13 · function

```
FCameraCropSettingsCustomization::FCameraCropSettingsCustomization()
```

AST · строки 13–28

```
15 Объявляет — TArray<FNamedPlateCropPreset> const& Presets = UCineCameraSettings::GetCropPresets();
17 Объявляет — int32 const NumPresets = Presets.Num();
19 Вызывает PresetComboList.Empty(NumPresets + 1)
22 Перебор — for (FNamedPlateCropPreset const& P : Presets)
24   Вызывает PresetComboList.Add(MakeShareable(new FString(P.Name)))
27 Вызывает PresetComboList.Add(MakeShareable(new FString(TEXT("Custom..."))))
```

<a id="sym-1026157"></a>

## FCameraCropSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FCameraCropSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCameraCropSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable(new FCameraCropSettingsCustomization)
```

<a id="sym-1026158"></a>

## FCameraCropSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 35 · function

```
void FCameraCropSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 35–66

```
39 Объявляет — const bool bInSettingsClass = StructPropertyHandle->GetOuterBaseClass() == UCineCameraSettings::StaticClass();
41 Если (!bInSettingsClass)
43   Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.f) [ SAssignNew(PresetComboBox, SComboBox< TSharedPtr<FString> >) .OptionsSource(&PresetComboList) .OnGenerateWidget(this, &FCameraCropSettingsCustomization::MakePresetComboWidget) .OnSelectionChanged(this, &FCameraCropSettingsCustomization::OnPresetChanged) .IsEnabled(this, &FCameraCropSettingsCustomization::IsPresetEnabled) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &FCameraCropSettingsCustomization::GetPresetComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FCameraCropSettingsCustomization::GetPresetComboBoxContent) ] ]
```

<a id="sym-1026159"></a>

## FCameraCropSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 70 · function

```
void FCameraCropSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 70–90

```
73 Объявляет — uint32 NumChildren;
74 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
75 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
76 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
78   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
79   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
80   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
84 Записывает в AspectRatioHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FPlateCropSettings, AspectRatio))
86 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
88   Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
```

<a id="sym-1026160"></a>

## FCameraCropSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 92 · function

```
TSharedRef<SWidget> FCameraCropSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 92–98

```
94 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026161"></a>

## FCameraCropSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 100 · function

```
bool FCameraCropSettingsCustomization::IsPresetEnabled() const
```

AST · строки 100–109

```
102 Объявляет — bool bEnabled = false;
103 Если (AspectRatioHandle.IsValid())
105   Записывает в bEnabled значение (AspectRatioHandle->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get())
108 Возвращает bEnabled
```

<a id="sym-1026162"></a>

## FCameraCropSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 111 · function

```
void FCameraCropSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 111–138

```
114 Если (SelectInfo != ESelectInfo::Direct)
116   Объявляет — FString const NewPresetName = *NewSelection.Get();
119   Объявляет — TArray<FNamedPlateCropPreset> const& Presets = UCineCameraSettings::GetCropPresets();
120   Объявляет — int32 const NumPresets = Presets.Num();
121   Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
123     Объявляет — FNamedPlateCropPreset const& P = Presets[PresetIdx];
124     Если (P.Name == NewPresetName)
126       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeCropPreset", "Change Crop Preset"));
130       Вызывает ensure(AspectRatioHandle->SetValue(P.CropSettings.AspectRatio, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
132       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026163"></a>

## FCameraCropSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 141 · function

```
FText FCameraCropSettingsCustomization::GetPresetComboBoxContent() const
```

AST · строки 141–144

```
143 Возвращает FText::FromString(*GetPresetString().Get())
```

<a id="sym-1026164"></a>

## FCameraCropSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.cpp, строка 147 · function

```
TSharedPtr<FString> FCameraCropSettingsCustomization::GetPresetString() const
```

AST · строки 147–169

```
149 Объявляет — float AspectRatio;
150 Вызывает AspectRatioHandle->GetValue(AspectRatio)
153 Объявляет — TArray<FNamedPlateCropPreset> const& Presets = UCineCameraSettings::GetCropPresets();
154 Объявляет — int32 const NumPresets = Presets.Num();
155 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
157   Объявляет — FNamedPlateCropPreset const& P = Presets[PresetIdx];
158   Если (P.CropSettings.AspectRatio == AspectRatio)
161     Если (PresetComboList.IsValidIndex(PresetIdx))
163       Возвращает PresetComboList[PresetIdx]
168 Возвращает PresetComboList.Last()
```

<a id="sym-1026165"></a>

## FCameraCropSettingsCustomization::FCameraCropSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 16 · prototype

```
FCameraCropSettingsCustomization::FCameraCropSettingsCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026156)

<a id="sym-1026166"></a>

## FCameraCropSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCameraCropSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026157)

<a id="sym-1026167"></a>

## FCameraCropSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 21 · prototype

```
void FCameraCropSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026158)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1026168"></a>

## FCameraCropSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 22 · prototype

```
void FCameraCropSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026159)

<a id="sym-1026169"></a>

## FCameraCropSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 31 · prototype

```
bool FCameraCropSettingsCustomization::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026161)

<a id="sym-1026170"></a>

## FCameraCropSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 32 · prototype

```
void FCameraCropSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026162)

<a id="sym-1026171"></a>

## FCameraCropSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 33 · prototype

```
TSharedRef<SWidget> FCameraCropSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026160)

<a id="sym-1026172"></a>

## FCameraCropSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 35 · prototype

```
FText FCameraCropSettingsCustomization::GetPresetComboBoxContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026163)

<a id="sym-1026173"></a>

## FCameraCropSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraCropSettingsCustomization.h, строка 36 · prototype

```
TSharedPtr<FString> FCameraCropSettingsCustomization::GetPresetString() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026164)

<a id="sym-1026174"></a>

## FCameraDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 51 · function

```
TSharedRef<IDetailCustomization> FCameraDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCameraDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает MakeShareable( new FCameraDetails )
```

<a id="sym-1026175"></a>

## FCameraDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FCameraDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 58–193

```
60 Объявляет — FSlateFontInfo FontStyle = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
62 Записывает в LastParsedAspectRatioValue значение -1.0f
64 Объявляет — TSharedPtr<IPropertyHandle> bConstrainAspectRatioProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bConstrainAspectRatio));
65 Объявляет — TSharedPtr<IPropertyHandle> ProjectionModeProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, ProjectionMode));
66 Записывает в AspectRatioProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, AspectRatio))
67 Вызывает check(AspectRatioProperty.IsValid())
69 Если (AspectRatioProperty.IsValid() && AspectRatioProperty->IsValidHandle())
71   Объявляет — FSimpleDelegate OnAspectRatioChangedDelegate = FSimpleDelegate::CreateSP(this, &FCameraDetails::OnAspectRatioChanged);
72   Вызывает AspectRatioProperty->SetOnPropertyValueChanged(OnAspectRatioChangedDelegate)
76 Объявляет — bool bCameraSettingsHidden = false;
78 Объявляет — TArray< TWeakObjectPtr<UObject> > Objects;
79 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
81 Перебор — for (TWeakObjectPtr<UObject> ObjWP : Objects)
83   Объявляет — UObject* const Obj = ObjWP.Get();
84   Если (Obj && (FEditorCategoryUtils::IsCategoryHiddenFromClass(Obj->GetClass(), TEXT("CameraSettings"))))
86     Записывает в bCameraSettingsHidden значение true
87     Выходит из ближайшего цикла или switch — break;
92 Объявляет — IDetailCategoryBuilder& CurrentCameraSettingsCategory = DetailLayout.EditCategory("Current Camera Settings", FText::GetEmpty(), ECategoryPriority::Important);
94 Если (bCameraSettingsHidden == false)
96   Объявляет — IDetailCategoryBuilder& CameraCategory = DetailLayout.EditCategory( "CameraSettings", FText::GetEmpty(), ECategoryPriority::Important );
99   Вызывает CameraCategory.AddProperty(ProjectionModeProperty)
102   Объявляет — IDetailPropertyRow& FieldOfViewRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, FieldOfView)));
103   Вызывает FieldOfViewRow.Visibility( TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP( this, &FCameraDetails::ProjectionModeMatches, ProjectionModeProperty, ECameraProjectionMode::Perspective ) ) )
106   Объявляет — TAttribute<EVisibility> OrthographicVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FCameraDetails::ProjectionModeMatches, ProjectionModeProperty, ECameraProjectionMode::Orthographic));
108   Объявляет — IDetailPropertyRow& OrthoWidthRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, OrthoWidth)));
109   Вызывает OrthoWidthRow.Visibility(OrthographicVisibility)
111   Объявляет — IDetailPropertyRow& AutoCalculateOrthoPlanesRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bAutoCalculateOrthoPlanes)));
112   Вызывает AutoCalculateOrthoPlanesRow.Visibility(OrthographicVisibility)
114   Объявляет — IDetailPropertyRow& AutoPlanesShift = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, AutoPlaneShift)));
115   Вызывает AutoPlanesShift.Visibility(OrthographicVisibility)
117   Объявляет — IDetailPropertyRow& OrthoNearClipPlaneRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, OrthoNearClipPlane)));
118   Вызывает OrthoNearClipPlaneRow.Visibility(OrthographicVisibility)
120   Объявляет — IDetailPropertyRow& OrthoFarClipPlaneRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, OrthoFarClipPlane)));
121   Вызывает OrthoFarClipPlaneRow.Visibility(OrthographicVisibility)
123   Объявляет — IDetailPropertyRow& UpdateOrthoPlanesRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bUpdateOrthoPlanes)));
124   Вызывает UpdateOrthoPlanesRow.Visibility(OrthographicVisibility)
126   Объявляет — IDetailPropertyRow& CameraHeightAsViewTargetRow = CameraCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bUseCameraHeightAsViewTarget)));
127   Вызывает CameraHeightAsViewTargetRow.Visibility(OrthographicVisibility)
130   Объявляет — IDetailPropertyRow& AspectRatioRow = CameraCategory.AddProperty(AspectRatioProperty);
133   Операция — AspectRatioRow.CustomWidget() .NameContent() [ AspectRatioProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .Value(this, &FCameraDetails::GetAspectRatio) .Font(FontStyle) .MinValue(MinAspectRatio) .MaxValue(MaxAspectRatio) .MinSliderValue(LowestCommonAspectRatio) .MaxSliderValue(HighestCommonAspectRatio) .OnValueChanged(this, &FCameraDetails::OnAspectRatioSpinnerChanged) .ToolTipText(LOCTEXT("AspectFloatTooltip", "Aspect Ratio (Width/Height)")) ] +SHorizontalBox::Slot() [ SNew(SComboButton) .OnGetMenuContent( this, &FCameraDetails::OnGetComboContent ) .ContentPadding(0.0f) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) .ForegroundColor(FSlateColor::UseForeground()) .VAlign(VAlign_Center) .ButtonContent() [ SAssignNew(AspectTextBox, SEditableTextBox) .HintText( LOCTEXT("AspectTextHint", "width x height") ) .ToolTipText( LOCTEXT("AspectTextTooltip", "Enter a ratio in the form \'width x height\' or \'width:height\'") ) .Font(FontStyle) .OnTextCommitted(this, &FCameraDetails::OnCommitAspectRatioText) ] ] ]
174   Объявляет — IDetailGroup& OverscanGroup = CameraCategory.AddGroup(TEXT("Overscan"), LOCTEXT("OverscanGroup", "Overscan"));
175   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, Overscan)))
176   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bScaleResolutionWithOverscan)))
177   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bCropOverscan)))
179 Иначе
181   Объявляет — IDetailGroup& OverscanGroup = CurrentCameraSettingsCategory.AddGroup(TEXT("Overscan"), LOCTEXT("OverscanGroup", "Overscan"));
182   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, Overscan)))
183   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bScaleResolutionWithOverscan)))
184   Вызывает OverscanGroup.AddPropertyRow(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bCropOverscan)))
187 Объявляет — IDetailCategoryBuilder& CameraSettingsCategory = DetailLayout.EditCategory( "CameraOptions", FText::GetEmpty(), ECategoryPriority::Important );
188 Вызывает CameraSettingsCategory.AddProperty( bConstrainAspectRatioProperty )
189 Вызывает CameraSettingsCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, bUsePawnControlRotation)))
190 Вызывает CameraSettingsCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UCameraComponent, PostProcessBlendWeight)))
192 Вызывает UpdateAspectTextFromProperty()
```

<a id="sym-1026176"></a>

## FCameraDetails::OnAspectRatioChanged

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 196 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FCameraDetails::OnAspectRatioChanged()
```

Передаёт управление UpdateAspectTextFromProperty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–200

```
199 Вызывает UpdateAspectTextFromProperty()
```

<a id="sym-1026177"></a>

## FCameraDetails::GetAspectRatio

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 202 · function

```
TOptional<float> FCameraDetails::GetAspectRatio() const
```

AST · строки 202–211

```
205 Объявляет — float Value = 0.0f;
206 Если (AspectRatioProperty->GetValue(Value) == FPropertyAccess::Success)
208   Возвращает Value
210 Возвращает TOptional<float>()
```

<a id="sym-1026178"></a>

## FCameraDetails::OnAspectRatioSpinnerChanged

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 213 · function

```
void FCameraDetails::OnAspectRatioSpinnerChanged(float InValue)
```

AST · строки 213–218

```
216 Вызывает AspectRatioProperty->SetValue(InValue)
217 Вызывает UpdateAspectTextFromProperty()
```

<a id="sym-1026179"></a>

## FCameraDetails::UpdateAspectTextFromProperty

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 220 · function

```
void FCameraDetails::UpdateAspectTextFromProperty()
```

AST · строки 220–235

```
223 Если (AspectTextBox.IsValid())
225   Объявляет — TOptional<float> Value = GetAspectRatio();
226   Если (!Value.IsSet() || Value.GetValue() < LastParsedAspectRatioValue - DELTA || Value.GetValue() > LastParsedAspectRatioValue + DELTA)
228     Записывает в LastParsedAspectRatioValue значение -1.0f
229     Если (!AspectTextBox->GetText().IsEmpty())
231       Вызывает AspectTextBox->SetText(FText::GetEmpty())
```

<a id="sym-1026180"></a>

## FCameraDetails::OnGetComboContent

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 237 · function

```
TSharedRef<SWidget> FCameraDetails::OnGetComboContent() const
```

AST · строки 237–262

```
240 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
242 Объявляет — TArray<FText> Items;
243 Вызывает Items.Add(LOCTEXT("PresetRatio640x480", "640x480 (4:3, 1.33) SDTV"))
244 Вызывает Items.Add(LOCTEXT("PresetRatio852x480", "852x480 (16:9, 1.78) SDTV Widescreen"))
245 Вызывает Items.Add(LOCTEXT("PresetRatio1280x720", "1280x720 (16:9, 1.78) HDTV 720"))
246 Вызывает Items.Add(LOCTEXT("PresetRatio1920x1080", "1920x1080 (16:9, 1.78) HDTV 1080"))
247 Вызывает Items.Add(LOCTEXT("PresetRatio960x544", "960x544 (16:9, 1.76) PS Vita"))
248 Вызывает Items.Add(LOCTEXT("PresetRatio1024x640", "1024x640 (1.6)"))
249 Вызывает Items.Add(LOCTEXT("PresetRatio1024x76", "1024x768 (4:3, 1.33)"))
250 Вызывает Items.Add(LOCTEXT("PresetRatio1366x768", "1366x768 (16:9, 1.78)"))
251 Вызывает Items.Add(LOCTEXT("PresetRatio2048x1536", "2048x1536 (4:3, 1.33) iPad 3"))
252 Вызывает Items.Add(LOCTEXT("PresetRatio4096x2304", "4096x2304 (16:9, 1.78) 4K"))
254 Цикл — for (auto ItemIter = Items.CreateConstIterator(); ItemIter; ++ItemIter)
256   Объявляет — FText ItemText = *ItemIter;
257   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP( const_cast<FCameraDetails*>(this), &FCameraDetails::CommitAspectRatioText, ItemText ) );
258   Вызывает MenuBuilder.AddMenuEntry(ItemText, TAttribute<FText>(), FSlateIcon(), ItemAction)
261 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1026181"></a>

## FCameraDetails::CommitAspectRatioText

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 264 · function

```
void FCameraDetails::CommitAspectRatioText(FText ItemText)
```

AST · строки 264–269

```
267 Вызывает AspectTextBox->SetText(ItemText)
268 Вызывает OnCommitAspectRatioText(ItemText, ETextCommit::Default)
```

<a id="sym-1026182"></a>

## FCameraDetails::OnCommitAspectRatioText

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 271 · function

```
void FCameraDetails::OnCommitAspectRatioText(const FText & ItemFText,ETextCommit::Type CommitInfo)
```

AST · строки 271–329

```
275 Объявляет — FString ItemText = ItemFText.ToString();
276 Объявляет — float ParsedRatio = -1.0f;
277 Объявляет — int32 DelimIdx = INDEX_NONE;
279 Если (!ItemText.FindChar(TCHAR('x'), DelimIdx))
281   Если (!ItemText.FindChar(TCHAR('X'), DelimIdx))
283     Если (!ItemText.FindChar(TCHAR(':'), DelimIdx))
285       Вызывает ItemText.FindChar(TCHAR('/'), DelimIdx)
290 Если (DelimIdx != INDEX_NONE)
292   Объявляет — int32 Width;
293   Вызывает TTypeFromString<int32>::FromString(Width, *ItemText.Mid(0, DelimIdx).TrimStartAndEnd())
294   Если (Width > 0)
296     Объявляет — int32 WSIdx;
297     Объявляет — FString RemainingText = ItemText.Mid(DelimIdx + 1).TrimStart();
298     Если (RemainingText.FindChar(TCHAR(' '), WSIdx))
300       Вызывает RemainingText.LeftInline(WSIdx, EAllowShrinking::No)
302     Объявляет — int32 Height;
303     Вызывает TTypeFromString<int32>::FromString(Height, *RemainingText)
304     Если (Height > 0)
306       Записывает в ParsedRatio значение (float)Width / (float)Height
311 Если (ParsedRatio < 0.0f)
315 Иначе
315   Если (ParsedRatio < MinAspectRatio)
319   Иначе
319     Если (ParsedRatio > MaxAspectRatio)
323     Иначе
326       Записывает в LastParsedAspectRatioValue значение ParsedRatio
327       Вызывает AspectRatioProperty->SetValue(ParsedRatio)
```

<a id="sym-1026183"></a>

## FCameraDetails::ProjectionModeMatches

Source/Editor/DetailCustomizations/Private/CameraDetails.cpp, строка 331 · function

```
EVisibility FCameraDetails::ProjectionModeMatches(TSharedPtr<IPropertyHandle> Property,ECameraProjectionMode::Type DesiredMode) const
```

AST · строки 331–346

```
333 Если (Property.IsValid())
335   Объявляет — uint8 ValueAsByte;
336   Объявляет — FPropertyAccess::Result Result = Property->GetValue(/*out*/ ValueAsByte);
338   Если (Result == FPropertyAccess::Success)
340     Возвращает (((ECameraProjectionMode::Type)ValueAsByte) == DesiredMode) ? EVisibility::Visible : EVisibility::Collapsed
345 Возвращает EVisibility::Visible
```

<a id="sym-1026184"></a>

## FCameraDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FCameraDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026174)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026185"></a>

## FCameraDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 25 · prototype

```
void FCameraDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026186"></a>

## FCameraDetails::OnAspectRatioChanged

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 28 · prototype

```
void FCameraDetails::OnAspectRatioChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-1026187"></a>

## FCameraDetails::GetAspectRatio

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 29 · prototype

```
TOptional<float> FCameraDetails::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026177)

<a id="sym-1026188"></a>

## FCameraDetails::OnAspectRatioSpinnerChanged

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 30 · prototype

```
void FCameraDetails::OnAspectRatioSpinnerChanged(float InValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026178)

<a id="sym-1026189"></a>

## FCameraDetails::UpdateAspectTextFromProperty

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 31 · prototype

```
void FCameraDetails::UpdateAspectTextFromProperty()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026179)

<a id="sym-1026190"></a>

## FCameraDetails::OnGetComboContent

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 32 · prototype

```
TSharedRef<SWidget> FCameraDetails::OnGetComboContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026180)

<a id="sym-1026191"></a>

## FCameraDetails::CommitAspectRatioText

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 33 · prototype

```
void FCameraDetails::CommitAspectRatioText(FText ItemText)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026181)

<a id="sym-1026192"></a>

## FCameraDetails::OnCommitAspectRatioText

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 34 · prototype

```
void FCameraDetails::OnCommitAspectRatioText(const FText & ItemFText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026182)

<a id="sym-1026193"></a>

## FCameraDetails::ProjectionModeMatches

Source/Editor/DetailCustomizations/Private/CameraDetails.h, строка 36 · prototype

```
EVisibility FCameraDetails::ProjectionModeMatches(TSharedPtr<IPropertyHandle> Property,ECameraProjectionMode::Type DesiredMode) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026183)

<a id="sym-1026194"></a>

## FCameraFilmbackSettingsCustomization::BuildPresetComboList

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 30 · function

```
void FCameraFilmbackSettingsCustomization::BuildPresetComboList()
```

AST · строки 30–46

```
32 Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
34 Объявляет — int32 const NumPresets = Presets.Num();
36 Вызывает PresetComboList.Empty(NumPresets + 1)
39 Вызывает PresetComboList.Add(MakeShareable(new FString(TEXT("Custom..."))))
42 Перебор — for (FNamedFilmbackPreset const& P : Presets)
44   Вызывает PresetComboList.Add(MakeShareable(new FString(P.Name)))
```

<a id="sym-1026195"></a>

## FCameraFilmbackSettingsCustomization::FCameraFilmbackSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 48 · function

```
FCameraFilmbackSettingsCustomization::FCameraFilmbackSettingsCustomization()
```

Передаёт управление BuildPresetComboList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает BuildPresetComboList()
```

<a id="sym-1026196"></a>

## FCameraFilmbackSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 53 · function

```
TSharedRef<IPropertyTypeCustomization> FCameraFilmbackSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCameraFilmbackSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeShareable(new FCameraFilmbackSettingsCustomization)
```

<a id="sym-1026197"></a>

## FCameraFilmbackSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 58 · function

```
void FCameraFilmbackSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 58–92

```
60 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
68 Объявляет — const bool bInSettingsClass = StructPropertyHandle->GetOuterBaseClass() == UCineCameraSettings::StaticClass();
70 Если (!bInSettingsClass)
72   Операция — HeaderRow. ValueContent() .MaxDesiredWidth(0.f) [ SAssignNew(PresetComboBox, SComboBox< TSharedPtr<FString> >) .OptionsSource(&PresetComboList) .OnGenerateWidget(this, &FCameraFilmbackSettingsCustomization::MakePresetComboWidget) .OnSelectionChanged(this, &FCameraFilmbackSettingsCustomization::OnPresetChanged) .OnComboBoxOpening(this, &FCameraFilmbackSettingsCustomization::BuildPresetComboList) .IsEnabled(this, &FCameraFilmbackSettingsCustomization::IsPresetEnabled) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent) ] ]
```

<a id="sym-1026198"></a>

## FCameraFilmbackSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 94 · function

```
void FCameraFilmbackSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 94–118

```
97 Объявляет — uint32 NumChildren;
98 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
99 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
100 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
102   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle( ChildIndex ).ToSharedRef();
103   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
105   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
109 Записывает в SensorWidthHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFilmbackSettings, SensorWidth))
110 Записывает в SensorHeightHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFilmbackSettings, SensorHeight))
111 Записывает в SensorHorizontalOffsetHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFilmbackSettings, SensorHorizontalOffset))
112 Записывает в SensorVerticalOffsetHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFilmbackSettings, SensorVerticalOffset))
114 Цикл — for( auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter )
116   Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
```

<a id="sym-1026199"></a>

## FCameraFilmbackSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 120 · function

```
TSharedRef<SWidget> FCameraFilmbackSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 120–126

```
122 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026200"></a>

## FCameraFilmbackSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 128 · function

```
bool FCameraFilmbackSettingsCustomization::IsPresetEnabled() const
```

AST · строки 128–144

```
130 Объявляет — bool bEnabled = false;
131 Если (SensorHeightHandle.IsValid() && SensorWidthHandle.IsValid() && SensorHorizontalOffsetHandle.IsValid() && SensorVerticalOffsetHandle.IsValid())
136   Записывает в bEnabled значение ( SensorHeightHandle->IsEditable() && SensorWidthHandle->IsEditable() && SensorHorizontalOffsetHandle->IsEditable() && SensorVerticalOffsetHandle->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get())
143 Возвращает bEnabled
```

<a id="sym-1026201"></a>

## FCameraFilmbackSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 146 · function

```
void FCameraFilmbackSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 146–176

```
149 Если (SelectInfo != ESelectInfo::Direct)
151   Объявляет — FString const NewPresetName = *NewSelection.Get();
154   Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
155   Объявляет — int32 const NumPresets = Presets.Num();
156   Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
158     Объявляет — FNamedFilmbackPreset const& P = Presets[PresetIdx];
159     Если (P.Name == NewPresetName)
161       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeFilmbackPreset", "Change Filmback Preset"));
165       Вызывает ensure(SensorHeightHandle->SetValue(P.FilmbackSettings.SensorHeight, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
166       Вызывает ensure(SensorWidthHandle->SetValue(P.FilmbackSettings.SensorWidth, EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
167       Вызывает ensure(SensorHorizontalOffsetHandle->SetValue(P.FilmbackSettings.SensorHorizontalOffset, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
168       Вызывает ensure(SensorVerticalOffsetHandle->SetValue(P.FilmbackSettings.SensorVerticalOffset, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
170       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026202"></a>

## FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 179 · function

```
FText FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent() const
```

AST · строки 179–190

```
182 Объявляет — float CurSensorWidth;
183 Если (SensorWidthHandle->GetValue(CurSensorWidth) == FPropertyAccess::Result::MultipleValues)
186   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
189 Возвращает FText::FromString(*GetPresetString().Get())
```

<a id="sym-1026203"></a>

## FCameraFilmbackSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.cpp, строка 193 · function

```
TSharedPtr<FString> FCameraFilmbackSettingsCustomization::GetPresetString() const
```

AST · строки 193–227

```
195 Объявляет — float CurSensorWidth;
196 Вызывает SensorWidthHandle->GetValue(CurSensorWidth)
198 Объявляет — float CurSensorHeight;
199 Вызывает SensorHeightHandle->GetValue(CurSensorHeight)
201 Объявляет — float CurSensorHorizontalOffset;
202 Вызывает SensorHorizontalOffsetHandle->GetValue(CurSensorHorizontalOffset)
204 Объявляет — float CurSensorVerticalOffset;
205 Вызывает SensorVerticalOffsetHandle->GetValue(CurSensorVerticalOffset)
208 Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
209 Объявляет — int32 const NumPresets = Presets.Num();
210 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
212   Объявляет — FNamedFilmbackPreset const& P = Presets[PresetIdx];
213   Если ((P.FilmbackSettings.SensorWidth == CurSensorWidth) && (P.FilmbackSettings.SensorHeight == CurSensorHeight) && (P.FilmbackSettings.SensorHorizontalOffset == CurSensorHorizontalOffset) && (P.FilmbackSettings.SensorVerticalOffset == CurSensorVerticalOffset))
219     Если (PresetComboList.IsValidIndex(PresetIdx + 1))
221       Возвращает PresetComboList[PresetIdx + 1]
226 Возвращает PresetComboList[0]
```

<a id="sym-1026204"></a>

## FCameraFilmbackSettingsCustomization::FCameraFilmbackSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 29 · prototype

```
FCameraFilmbackSettingsCustomization::FCameraFilmbackSettingsCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026195)

<a id="sym-1026205"></a>

## FCameraFilmbackSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 31 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCameraFilmbackSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026196)

<a id="sym-1026206"></a>

## FCameraFilmbackSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 34 · prototype

```
void FCameraFilmbackSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026197)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1026207"></a>

## FCameraFilmbackSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 35 · prototype

```
void FCameraFilmbackSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026198)

<a id="sym-1026208"></a>

## FCameraFilmbackSettingsCustomization::BuildPresetComboList

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 47 · prototype

```
void FCameraFilmbackSettingsCustomization::BuildPresetComboList()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026194)

<a id="sym-1026209"></a>

## FCameraFilmbackSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 49 · prototype

```
bool FCameraFilmbackSettingsCustomization::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026200)

<a id="sym-1026210"></a>

## FCameraFilmbackSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 50 · prototype

```
void FCameraFilmbackSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026201)

<a id="sym-1026211"></a>

## FCameraFilmbackSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 51 · prototype

```
TSharedRef<SWidget> FCameraFilmbackSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026199)

<a id="sym-1026212"></a>

## FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 53 · prototype

```
FText FCameraFilmbackSettingsCustomization::GetPresetComboBoxContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026202)

<a id="sym-1026213"></a>

## FCameraFilmbackSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraFilmbackSettingsCustomization.h, строка 54 · prototype

```
TSharedPtr<FString> FCameraFilmbackSettingsCustomization::GetPresetString() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026203)

<a id="sym-1026214"></a>

## FCameraFocusSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 43 · function

```
TSharedRef<IPropertyTypeCustomization> FCameraFocusSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCameraFocusSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FCameraFocusSettingsCustomization)
```

<a id="sym-1026215"></a>

## FCameraFocusSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 48 · function

```
void FCameraFocusSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 48–59

```
50 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1026216"></a>

## FCameraFocusSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 61 · function

```
void FCameraFocusSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 61–131

```
64 Объявляет — uint32 NumChildren;
65 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
66 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
67 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
69   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
70   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
72   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
76 Записывает в FocusMethodHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFocusSettings, FocusMethod))
77 Записывает в ManualFocusDistanceHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraFocusSettings, ManualFocusDistance))
79 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
82   Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
85   Объявляет — FString const& Category = Iter.Value()->GetMetaData(NAME_Category);
86   Если (Category == ManualFocusSettingsString)
88     Вызывает PropertyRow.Visibility(TAttribute<EVisibility>(this, &FCameraFocusSettingsCustomization::IsManualSettingGroupVisible))
90   Иначе
90     Если (Category == TrackingFocusSettingsString)
92       Вызывает PropertyRow.Visibility(TAttribute<EVisibility>(this, &FCameraFocusSettingsCustomization::IsTrackingSettingGroupVisible))
94     Иначе
94       Если (Category == GeneralFocusSettingsString)
96         Вызывает PropertyRow.Visibility(TAttribute<EVisibility>(this, &FCameraFocusSettingsCustomization::IsGeneralSettingGroupVisible))
100   Если (Iter.Value() == ManualFocusDistanceHandle)
102     Объявляет — TSharedPtr<SWidget> NameWidget;
103     Объявляет — TSharedPtr<SWidget> ValueWidget;
104     Объявляет — FDetailWidgetRow Row;
105     Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
107     Операция — PropertyRow.CustomWidget(/*bShowChildren*/ true) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeSceneDepthPicker(FOnSceneDepthLocationSelected::CreateSP(this, &FCameraFocusSettingsCustomization::OnSceneDepthLocationSelected)) ] ]
```

<a id="sym-1026217"></a>

## FCameraFocusSettingsCustomization::OnSceneDepthLocationSelected

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 133 · function

```
void FCameraFocusSettingsCustomization::OnSceneDepthLocationSelected(FVector PickedSceneLoc)
```

AST · строки 133–168

```
135 Если (PickedSceneLoc != FVector::ZeroVector)
138   Объявляет — UCameraComponent* OuterCameraComponent = nullptr;
140   Объявляет — TArray<UObject*> OuterObjects;
141   Вызывает ManualFocusDistanceHandle->GetOuterObjects(OuterObjects)
142   Перебор — for (UObject* Obj : OuterObjects)
144     Объявляет — UCameraComponent* const CamComp = dynamic_cast<UCameraComponent*>(Obj);
145     Если (CamComp)
147       Записывает в OuterCameraComponent значение CamComp
148       Выходит из ближайшего цикла или switch — break;
153   Если (OuterCameraComponent)
155     Объявляет — FVector const CamToPickedLoc = PickedSceneLoc - OuterCameraComponent->GetComponentLocation();
156     Объявляет — FVector const CamForward = OuterCameraComponent->GetComponentRotation().Vector();
159     Если ((CamToPickedLoc | CamForward) > 0.f)
161       Объявляет — float const FinalSceneDepth = static_cast<float>(CamToPickedLoc.ProjectOnToNormal(CamForward).Size());
163       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PickedSceneDepth", "Pick Scene Depth"));
164       Вызывает ensure(ManualFocusDistanceHandle->SetValue(FinalSceneDepth, EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
```

<a id="sym-1026218"></a>

## FCameraFocusSettingsCustomization::IsManualSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 170 · function

```
EVisibility FCameraFocusSettingsCustomization::IsManualSettingGroupVisible() const
```

AST · строки 170–182

```
172 Объявляет — uint8 FocusMethodNumber;
173 Вызывает FocusMethodHandle->GetValue(FocusMethodNumber)
174 Объявляет — ECameraFocusMethod const FocusMethod = static_cast<ECameraFocusMethod>(FocusMethodNumber);
175 Если (FocusMethod == ECameraFocusMethod::Manual)
178   Возвращает EVisibility::Visible
181 Возвращает EVisibility::Collapsed
```

<a id="sym-1026219"></a>

## FCameraFocusSettingsCustomization::IsTrackingSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 184 · function

```
EVisibility FCameraFocusSettingsCustomization::IsTrackingSettingGroupVisible() const
```

AST · строки 184–196

```
186 Объявляет — uint8 FocusMethodNumber;
187 Вызывает FocusMethodHandle->GetValue(FocusMethodNumber)
188 Объявляет — ECameraFocusMethod const FocusMethod = static_cast<ECameraFocusMethod>(FocusMethodNumber);
189 Если (FocusMethod == ECameraFocusMethod::Tracking)
192   Возвращает EVisibility::Visible
195 Возвращает EVisibility::Collapsed
```

<a id="sym-1026220"></a>

## FCameraFocusSettingsCustomization::IsGeneralSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.cpp, строка 198 · function

```
EVisibility FCameraFocusSettingsCustomization::IsGeneralSettingGroupVisible() const
```

AST · строки 198–210

```
200 Объявляет — uint8 FocusMethodNumber;
201 Вызывает FocusMethodHandle->GetValue(FocusMethodNumber)
202 Объявляет — ECameraFocusMethod const FocusMethod = static_cast<ECameraFocusMethod>(FocusMethodNumber);
203 Если (FocusMethod != ECameraFocusMethod::Disable && FocusMethod != ECameraFocusMethod::DoNotOverride)
206   Возвращает EVisibility::Visible
209 Возвращает EVisibility::Collapsed
```

<a id="sym-1026221"></a>

## FCameraFocusSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCameraFocusSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026214)

<a id="sym-1026222"></a>

## FCameraFocusSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 19 · prototype

```
void FCameraFocusSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026215)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1026223"></a>

## FCameraFocusSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 20 · prototype

```
void FCameraFocusSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026216)

<a id="sym-1026224"></a>

## FCameraFocusSettingsCustomization::IsManualSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 27 · prototype

```
EVisibility FCameraFocusSettingsCustomization::IsManualSettingGroupVisible() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026218)

<a id="sym-1026225"></a>

## FCameraFocusSettingsCustomization::IsSpotSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 28 · prototype

```
EVisibility FCameraFocusSettingsCustomization::IsSpotSettingGroupVisible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1026226"></a>

## FCameraFocusSettingsCustomization::IsTrackingSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 29 · prototype

```
EVisibility FCameraFocusSettingsCustomization::IsTrackingSettingGroupVisible() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026219)

<a id="sym-1026227"></a>

## FCameraFocusSettingsCustomization::IsGeneralSettingGroupVisible

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 30 · prototype

```
EVisibility FCameraFocusSettingsCustomization::IsGeneralSettingGroupVisible() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026220)

<a id="sym-1026228"></a>

## FCameraFocusSettingsCustomization::OnSceneDepthLocationSelected

Source/Editor/DetailCustomizations/Private/CameraFocusSettingsCustomization.h, строка 32 · prototype

```
void FCameraFocusSettingsCustomization::OnSceneDepthLocationSelected(FVector PickedSceneLoc)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026217)

<a id="sym-1026229"></a>

## FCameraLensSettingsCustomization::BuildPresetComboList

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 30 · function

```
void FCameraLensSettingsCustomization::BuildPresetComboList()
```

AST · строки 30–46

```
32 Объявляет — TArray<FNamedLensPreset> const& Presets = UCineCameraSettings::GetLensPresets();
34 Объявляет — int32 const NumPresets = Presets.Num();
36 Вызывает PresetComboList.Empty(NumPresets + 1)
39 Вызывает PresetComboList.Add(MakeShareable(new FString(TEXT("Custom..."))))
42 Перебор — for (FNamedLensPreset const& P : Presets)
44   Вызывает PresetComboList.Add(MakeShareable(new FString(P.Name)))
```

<a id="sym-1026230"></a>

## FCameraLensSettingsCustomization::FCameraLensSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 48 · function

```
FCameraLensSettingsCustomization::FCameraLensSettingsCustomization()
```

Передаёт управление BuildPresetComboList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает BuildPresetComboList()
```

<a id="sym-1026231"></a>

## FCameraLensSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 53 · function

```
TSharedRef<IPropertyTypeCustomization> FCameraLensSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCameraLensSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeShareable(new FCameraLensSettingsCustomization)
```

<a id="sym-1026232"></a>

## FCameraLensSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 58 · function

```
void FCameraLensSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 58–92

```
60 Операция — HeaderRow. NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
68 Объявляет — const bool bInSettingsClass = StructPropertyHandle->GetOuterBaseClass() == UCineCameraSettings::StaticClass();
70 Если (!bInSettingsClass)
72   Операция — HeaderRow. ValueContent() .MaxDesiredWidth(0.f) [ SAssignNew(PresetComboBox, SComboBox< TSharedPtr<FString> >) .OptionsSource(&PresetComboList) .OnGenerateWidget(this, &FCameraLensSettingsCustomization::MakePresetComboWidget) .OnSelectionChanged(this, &FCameraLensSettingsCustomization::OnPresetChanged) .OnComboBoxOpening(this, &FCameraLensSettingsCustomization::BuildPresetComboList) .IsEnabled(this, &FCameraLensSettingsCustomization::IsPresetEnabled) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &FCameraLensSettingsCustomization::GetPresetComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FCameraLensSettingsCustomization::GetPresetComboBoxContent) ] ]
```

<a id="sym-1026233"></a>

## FCameraLensSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 96 · function

```
void FCameraLensSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 96–128

```
99 Объявляет — uint32 NumChildren;
100 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
101 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle > > PropertyHandles;
102 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
104   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
105   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
106   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
110 Записывает в MinFocalLengthHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MinFocalLength))
111 Записывает в MaxFocalLengthHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MaxFocalLength))
112 Записывает в MinFStopHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MinFStop))
113 Записывает в MaxFStopHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MaxFStop))
114 Записывает в MinFocusDistanceHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MinimumFocusDistance))
115 Записывает в SqueezeFactorHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, SqueezeFactor))
116 Записывает в DiaphragmBladeCountHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FCameraLensSettings, DiaphragmBladeCount))
118 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
120   Если (Iter.Value() == MinFocusDistanceHandle)
123     Переходит к следующей итерации — continue;
126   Объявляет — IDetailPropertyRow& SettingsRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
```

<a id="sym-1026234"></a>

## FCameraLensSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 130 · function

```
TSharedRef<SWidget> FCameraLensSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 130–136

```
132 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026235"></a>

## FCameraLensSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 138 · function

```
bool FCameraLensSettingsCustomization::IsPresetEnabled() const
```

AST · строки 138–159

```
140 Объявляет — bool bEnabled = false;
141 Если (MinFocalLengthHandle.IsValid() && MaxFocalLengthHandle.IsValid() && MinFStopHandle.IsValid() && MaxFStopHandle.IsValid() && MinFocusDistanceHandle.IsValid() && SqueezeFactorHandle.IsValid() && DiaphragmBladeCountHandle.IsValid())
149   Записывает в bEnabled значение (MinFocalLengthHandle->IsEditable() && MaxFocalLengthHandle->IsEditable() && MinFStopHandle->IsEditable() && MaxFStopHandle->IsEditable() && MinFocusDistanceHandle->IsEditable() && SqueezeFactorHandle->IsEditable() && DiaphragmBladeCountHandle->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get())
158 Возвращает bEnabled
```

<a id="sym-1026236"></a>

## FCameraLensSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 161 · function

```
void FCameraLensSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 161–194

```
164 Если (SelectInfo != ESelectInfo::Direct)
166   Объявляет — FString const NewPresetName = *NewSelection.Get();
169   Объявляет — TArray<FNamedLensPreset> const& Presets = UCineCameraSettings::GetLensPresets();
170   Объявляет — int32 const NumPresets = Presets.Num();
171   Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
173     Объявляет — FNamedLensPreset const& P = Presets[PresetIdx];
174     Если (P.Name == NewPresetName)
176       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeLensPreset", "Change Lens Preset"));
180       Вызывает ensure(MinFocalLengthHandle->SetValue(P.LensSettings.MinFocalLength, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
181       Вызывает ensure(MaxFocalLengthHandle->SetValue(P.LensSettings.MaxFocalLength, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
182       Вызывает ensure(MinFStopHandle->SetValue(P.LensSettings.MinFStop, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
183       Вызывает ensure(MaxFStopHandle->SetValue(P.LensSettings.MaxFStop, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
184       Вызывает ensure(MinFocusDistanceHandle->SetValue(P.LensSettings.MinimumFocusDistance, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
185       Вызывает ensure(SqueezeFactorHandle->SetValue(P.LensSettings.SqueezeFactor, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
186       Вызывает ensure(DiaphragmBladeCountHandle->SetValue(P.LensSettings.DiaphragmBladeCount, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable) == FPropertyAccess::Result::Success)
188       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026237"></a>

## FCameraLensSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 197 · function

```
FText FCameraLensSettingsCustomization::GetPresetComboBoxContent() const
```

AST · строки 197–208

```
200 Объявляет — float MaxFocalLength;
201 Если (MinFocalLengthHandle->GetValue(MaxFocalLength) == FPropertyAccess::Result::MultipleValues)
204   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
207 Возвращает FText::FromString(*GetPresetString().Get())
```

<a id="sym-1026238"></a>

## FCameraLensSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.cpp, строка 211 · function

```
TSharedPtr<FString> FCameraLensSettingsCustomization::GetPresetString() const
```

AST · строки 211–252

```
213 Объявляет — float MinFocalLength;
214 Вызывает MinFocalLengthHandle->GetValue(MinFocalLength)
216 Объявляет — float MaxFocalLength;
217 Вызывает MaxFocalLengthHandle->GetValue(MaxFocalLength)
219 Объявляет — float MinFStop;
220 Вызывает MinFStopHandle->GetValue(MinFStop)
222 Объявляет — float MaxFStop;
223 Вызывает MaxFStopHandle->GetValue(MaxFStop)
225 Объявляет — float MinFocusDistance;
226 Вызывает MinFocusDistanceHandle->GetValue(MinFocusDistance)
228 Объявляет — float SqueezeFactor;
229 Вызывает SqueezeFactorHandle->GetValue(SqueezeFactor)
231 Объявляет — int32 DiaphragmBladeCount;
232 Вызывает DiaphragmBladeCountHandle->GetValue(DiaphragmBladeCount)
235 Объявляет — TArray<FNamedLensPreset> const& Presets = UCineCameraSettings::GetLensPresets();
236 Объявляет — int32 const NumPresets = Presets.Num();
237 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
239   Объявляет — FNamedLensPreset const& P = Presets[PresetIdx];
240   Если ((P.LensSettings.MinFocalLength == MinFocalLength) && (P.LensSettings.MaxFocalLength == MaxFocalLength) && (P.LensSettings.MinFStop == MinFStop) && (P.LensSettings.MaxFStop == MaxFStop) && (P.LensSettings.MinimumFocusDistance == MinFocusDistance) && (P.LensSettings.SqueezeFactor == SqueezeFactor) && (P.LensSettings.DiaphragmBladeCount == DiaphragmBladeCount) )
244     Если (PresetComboList.IsValidIndex(PresetIdx + 1))
246       Возвращает PresetComboList[PresetIdx + 1]
251 Возвращает PresetComboList[0]
```

<a id="sym-1026239"></a>

## FCameraLensSettingsCustomization::FCameraLensSettingsCustomization

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 29 · prototype

```
FCameraLensSettingsCustomization::FCameraLensSettingsCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026230)

<a id="sym-1026240"></a>

## FCameraLensSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 31 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCameraLensSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026231)

<a id="sym-1026241"></a>

## FCameraLensSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 34 · prototype

```
void FCameraLensSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026232)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-1026242"></a>

## FCameraLensSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 35 · prototype

```
void FCameraLensSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026233)

<a id="sym-1026243"></a>

## FCameraLensSettingsCustomization::BuildPresetComboList

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 50 · prototype

```
void FCameraLensSettingsCustomization::BuildPresetComboList()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026229)

<a id="sym-1026244"></a>

## FCameraLensSettingsCustomization::IsPresetEnabled

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 52 · prototype

```
bool FCameraLensSettingsCustomization::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026235)

<a id="sym-1026245"></a>

## FCameraLensSettingsCustomization::OnPresetChanged

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 53 · prototype

```
void FCameraLensSettingsCustomization::OnPresetChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026236)

<a id="sym-1026246"></a>

## FCameraLensSettingsCustomization::MakePresetComboWidget

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 54 · prototype

```
TSharedRef<SWidget> FCameraLensSettingsCustomization::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026234)

<a id="sym-1026247"></a>

## FCameraLensSettingsCustomization::GetPresetComboBoxContent

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 56 · prototype

```
FText FCameraLensSettingsCustomization::GetPresetComboBoxContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026237)

<a id="sym-1026248"></a>

## FCameraLensSettingsCustomization::GetPresetString

Source/Editor/DetailCustomizations/Private/CameraLensSettingsCustomization.h, строка 57 · prototype

```
TSharedPtr<FString> FCameraLensSettingsCustomization::GetPresetString() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026238)

<a id="sym-1026249"></a>

## FCaptureResolutionCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 34 · function

```
TSharedRef<IPropertyTypeCustomization> FCaptureResolutionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCaptureResolutionCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable( new FCaptureResolutionCustomization )
```

<a id="sym-1026250"></a>

## FCaptureResolutionCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 39 · function

```
void FCaptureResolutionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 39–158

```
41 Записывает в PropertyHandle значение InPropertyHandle
43 Записывает в ResXHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCaptureResolution, ResX))
44 Записывает в ResYHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCaptureResolution, ResY))
47 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionA", "320 x 240 (4:3)"), 320, 240} ))
48 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionB", "640 x 480 (4:3)"), 640, 480} ))
49 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionC", "640 x 360 (16:9)"), 640, 360} ))
50 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionD", "1280 x 720 (16:9)"), 1280, 720} ))
51 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionE", "1920 x 1080 (16:9)"), 1920, 1080} ))
52 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionF", "3840 x 2160 (16:9)"), 3840, 2160} ))
53 Вызывает Resolutions.Add(MakeShareable( new FPredefinedResolution{LOCTEXT("ResolutionG", "Custom"), 1920, 1080} ))
55 Объявляет — int32 CurrentResX = 0, CurrentResY = 0;
56 Вызывает ResXHandle->GetValue(CurrentResX)
57 Вызывает ResYHandle->GetValue(CurrentResY)
59 Записывает в CurrentIndex значение Resolutions.IndexOfByPredicate([&](const TSharedPtr<FPredefinedResolution>& In){ return In->ResX == CurrentResX && In->ResY == CurrentResY; })
63 Если (CurrentIndex == INDEX_NONE)
65   Записывает в CurrentIndex значение Resolutions.Num() - 1
68 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(SComboBox<TSharedPtr<FPredefinedResolution>>) .OptionsSource(&Resolutions) .OnSelectionChanged_Lambda([&](TSharedPtr<FPredefinedResolution> Resolution, ESelectInfo::Type){ CurrentIndex = Resolutions.IndexOfByPredicate([&](const TSharedPtr<FPredefinedResolution>& In){ return In == Resolution; }); if (CurrentIndex == INDEX_NONE) { CurrentIndex = Resolutions.Num() - 1; } UpdateProperty(); }) .OnGenerateWidget_Lambda([&](TSharedPtr<FPredefinedResolution> Resolution){ return SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Resolution->DisplayName); }) .InitiallySelectedItem(Resolutions[CurrentIndex]) [ SAssignNew(CurrentText, STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Resolutions[CurrentIndex]->DisplayName) ] ] + SVerticalBox::Slot() .Padding(FMargin(0,4.f)) .AutoHeight() [ SAssignNew(CustomSliders, SHorizontalBox) .Visibility(CurrentIndex == Resolutions.Num() - 1 ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0,0,4.f,0)) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Width", "Width")) ] + SHorizontalBox::Slot() .Padding(FMargin(0,0,4.f,0)) [ ResXHandle->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0,0,4.f,0)) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Height", "Height")) ] + SHorizontalBox::Slot() .Padding(FMargin(0,0,4.f,0)) [ ResYHandle->CreatePropertyValueWidget() ] ] ] ]
```

<a id="sym-1026251"></a>

## FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250102

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 59 · function

```
FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250102(const TSharedPtr<FPredefinedResolution>& In)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [&]
60 Возвращает In->ResX == CurrentResX && In->ResY == CurrentResY
```

<a id="sym-1026252"></a>

## FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250202

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 85 · function

```
FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250202(TSharedPtr<FPredefinedResolution> Resolution, ESelectInfo::Type)
```

Лямбда AST · строки 85–96

```
85 Захват лямбды — [&]
87 Записывает в CurrentIndex значение Resolutions.IndexOfByPredicate([&](const TSharedPtr<FPredefinedResolution>& In){ return In == Resolution; })
90 Если (CurrentIndex == INDEX_NONE)
92   Записывает в CurrentIndex значение Resolutions.Num() - 1
95 Вызывает UpdateProperty()
```

<a id="sym-1026253"></a>

## FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250202::__anon0f83f5250302

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 87 · function

```
FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250202::__anon0f83f5250302(const TSharedPtr<FPredefinedResolution>& In)
```

Лямбда AST · строки 87–89

```
87 Захват лямбды — [&]
88 Возвращает In == Resolution
```

<a id="sym-1026254"></a>

## FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250402

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 97 · function

```
FCaptureResolutionCustomization::CustomizeHeader::__anon0f83f5250402(TSharedPtr<FPredefinedResolution> Resolution)
```

Лямбда AST · строки 97–101

```
97 Захват лямбды — [&]
98 Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Resolution->DisplayName)
```

<a id="sym-1026255"></a>

## FCaptureResolutionCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 160 · function

```
void FCaptureResolutionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 160–163

```
161 Пустое тело функции.
```

<a id="sym-1026256"></a>

## FCaptureResolutionCustomization::UpdateProperty

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.cpp, строка 165 · function

```
void FCaptureResolutionCustomization::UpdateProperty()
```

AST · строки 165–183

```
167 Объявляет — const TSharedPtr<FPredefinedResolution>& Resolution = Resolutions[CurrentIndex];
169 Если (CurrentIndex == Resolutions.Num() - 1)
172   Вызывает CustomSliders->SetVisibility(EVisibility::Visible)
174 Иначе
177   Вызывает CustomSliders->SetVisibility(EVisibility::Collapsed)
178   Вызывает ResXHandle->SetValue(Resolution->ResX)
179   Вызывает ResYHandle->SetValue(Resolution->ResY)
182 Вызывает CurrentText->SetText(Resolution->DisplayName)
```

<a id="sym-1026257"></a>

## FCaptureResolutionCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCaptureResolutionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026249)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026258"></a>

## FCaptureResolutionCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.h, строка 25 · prototype

```
void FCaptureResolutionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026250)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026259"></a>

## FCaptureResolutionCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.h, строка 26 · prototype

```
void FCaptureResolutionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026255)

<a id="sym-1026260"></a>

## FCaptureResolutionCustomization::UpdateProperty

Source/Editor/DetailCustomizations/Private/CaptureResolutionCustomization.h, строка 31 · prototype

```
void FCaptureResolutionCustomization::UpdateProperty()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026256)

Комментарий исходника

```
Respond to a selection change event from the combo box
```

<a id="sym-1026261"></a>

## FCollectionReferenceStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.cpp, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FCollectionReferenceStructCustomization::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShareable(new FCollectionReferenceStructCustomization())
```

<a id="sym-1026262"></a>

## FCollectionReferenceStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.cpp, строка 41 · function

```
void FCollectionReferenceStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 41–82

```
43 Объявляет — TSharedPtr<IPropertyHandle> CollectionNameProperty = StructPropertyHandle->GetChildHandle("CollectionName");
45 Если (CollectionNameProperty.IsValid())
47   Операция — HeaderRow.ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(600.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ CollectionNameProperty->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(PickerButton, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("ComboToolTipText", "Choose a collection")) .OnClicked(FOnClicked::CreateSP(this, &FCollectionReferenceStructCustomization::OnPickContent, CollectionNameProperty.ToSharedRef())) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1026263"></a>

## FCollectionReferenceStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.cpp, строка 84 · function

```
void FCollectionReferenceStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1026264"></a>

## FCollectionReferenceStructCustomization::OnPickContent

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.cpp, строка 88 · function

```
FReply FCollectionReferenceStructCustomization::OnPickContent(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 88–113

```
90 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
91 Объявляет — FCollectionPickerConfig PickerConfig;
92 Записывает в PickerConfig.AllowCollectionButtons значение false
93 Записывает в PickerConfig.AllowRightClickMenu значение false
94 Записывает в PickerConfig.OnCollectionSelected значение FOnCollectionSelected::CreateSP(this, &FCollectionReferenceStructCustomization::OnCollectionPicked, PropertyHandle)
96 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
97 Вызывает MenuBuilder.AddWidget(SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ ContentBrowserModule.Get().CreateCollectionPicker(PickerConfig) ], FText())
105 Записывает в PickerMenu значение FSlateApplication::Get().PushMenu(PickerButton.ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
112 Возвращает FReply::Handled()
```

<a id="sym-1026265"></a>

## FCollectionReferenceStructCustomization::OnCollectionPicked

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.cpp, строка 115 · function

```
void FCollectionReferenceStructCustomization::OnCollectionPicked(const FCollectionNameType & CollectionType,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 115–124

```
117 Если (PickerMenu.IsValid())
119   Вызывает PickerMenu->Dismiss()
120   Вызывает PickerMenu.Reset()
123 Вызывает PropertyHandle->SetValue(CollectionType.Name)
```

<a id="sym-1026266"></a>

## FCollectionReferenceStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCollectionReferenceStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026261)

<a id="sym-1026267"></a>

## FCollectionReferenceStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 21 · prototype

```
void FCollectionReferenceStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026262)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026268"></a>

## FCollectionReferenceStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 23 · prototype

```
void FCollectionReferenceStructCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026263)

<a id="sym-1026269"></a>

## FCollectionReferenceStructCustomization::GetDisplayedText

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 28 · prototype

```
FText FCollectionReferenceStructCustomization::GetDisplayedText(TSharedRef<IPropertyHandle> PropertyHandle) const
```

Комментарий исходника

```
Delegate for displaying text value of path
```

<a id="sym-1026270"></a>

## FCollectionReferenceStructCustomization::OnPickContent

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 31 · prototype

```
FReply FCollectionReferenceStructCustomization::OnPickContent(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026264)

Комментарий исходника

```
Delegate used to display a directory picker
```

<a id="sym-1026271"></a>

## FCollectionReferenceStructCustomization::OnCollectionPicked

Source/Editor/DetailCustomizations/Private/CollectionReferenceStructCustomization.h, строка 34 · prototype

```
void FCollectionReferenceStructCustomization::OnCollectionPicked(const FCollectionNameType & CollectionType,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026265)

Комментарий исходника

```
Called when a path is picked from the path picker
```

<a id="sym-1026272"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 59 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnValidateChannel,const FCustomChannelSetup *)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnValidateChannel,const FCustomChannelSetup *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1026273"></a>

## SChannelEditDialog::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 86 · function

```
SChannelEditDialog::SLATE_BEGIN_ARGS(SChannelEditDialog)
```

AST · строки 86–89

```
87 Инициализирует — : _ChannelSetup(NULL) , _CollisionChannel(ECC_MAX)
89 Пустое тело функции.
```

<a id="sym-1026274"></a>

## SChannelEditDialog::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 99 · prototype

```
void SChannelEditDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026286)

<a id="sym-1026275"></a>

## SChannelEditDialog::HandleResponseComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 102 · prototype

```
TSharedRef<SWidget> SChannelEditDialog::HandleResponseComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026294)

Комментарий исходника

```
widget event handlers
```

<a id="sym-1026276"></a>

## SChannelEditDialog::HandleResponseComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 103 · prototype

```
void SChannelEditDialog::HandleResponseComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026295)

<a id="sym-1026277"></a>

## SChannelEditDialog::HandleResponseComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 104 · prototype

```
FText SChannelEditDialog::HandleResponseComboBoxContentText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026296)

<a id="sym-1026278"></a>

## SChannelEditDialog::GetName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 106 · prototype

```
FText SChannelEditDialog::GetName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026293)

<a id="sym-1026279"></a>

## SChannelEditDialog::NewNameEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 107 · prototype

```
void SChannelEditDialog::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026292)

<a id="sym-1026280"></a>

## SChannelEditDialog::OnTextChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 108 · prototype

```
void SChannelEditDialog::OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026291)

<a id="sym-1026281"></a>

## SChannelEditDialog::OnAccept

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 111 · prototype

```
FReply SChannelEditDialog::OnAccept()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026288)

Комментарий исходника

```
window handler
```

<a id="sym-1026282"></a>

## SChannelEditDialog::OnCancel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 112 · prototype

```
FReply SChannelEditDialog::OnCancel()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026289)

<a id="sym-1026283"></a>

## SChannelEditDialog::IsAcceptAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 113 · prototype

```
bool SChannelEditDialog::IsAcceptAvailable() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026287)

<a id="sym-1026284"></a>

## SChannelEditDialog::CloseWindow

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 114 · prototype

```
void SChannelEditDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026290)

<a id="sym-1026285"></a>

## SChannelEditDialog::GetChannelSetup

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 117 · function

```
FCustomChannelSetup SChannelEditDialog::GetChannelSetup()
```

AST · строки 117–120

```
119 Возвращает ChannelSetup
```

<a id="sym-1026286"></a>

## SChannelEditDialog::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 134 · function

```
void SChannelEditDialog::Construct(const FArguments & InArgs)
```

AST · строки 134–255

```
136 Записывает в bApplyChange значение false
138 Если (InArgs._ChannelSetup)
140   Записывает в ChannelSetup значение *InArgs._ChannelSetup
142 Иначе
144   Записывает в ChannelSetup.Channel значение InArgs._CollisionChannel
145   Записывает в ChannelSetup.bTraceType значение InArgs._bTraceType
148 Вызывает check(ChannelSetup.Channel >= MinCustomCollisionChannel && ChannelSetup.Channel <= MaxCustomCollisionChannel)
150 Записывает в OnValidateChannel значение InArgs._OnValidateChannel
151 Записывает в WidgetWindow значение InArgs._WidgetWindow
153 Вызывает ResponseComboBoxString.Empty()
154 Вызывает ResponseComboBoxString.Add(MakeShareable(new FString(TEXT("Ignore"))))
155 Вызывает ResponseComboBoxString.Add(MakeShareable(new FString(TEXT("Overlap"))))
156 Вызывает ResponseComboBoxString.Add(MakeShareable(new FString(TEXT("Block"))))
158 Операция — this->ChildSlot [ SNew(SVerticalBox) // channel name + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Center) .Padding(3.f, 1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SChannelEditDialog_Name", "Name")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SAssignNew(NameBox, SEditableTextBox) .MinDesiredWidth(64.0f) .Text(this, &SChannelEditDialog::GetName) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextCommitted(this, &SChannelEditDialog::NewNameEntered) .OnTextChanged(this, &SChannelEditDialog::OnTextChanged) ] ] // default response + SVerticalBox::Slot() .FillHeight(1.f) .Padding(3.f, 1.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SChannelEditDialog_DefaultResponse", "Default Response")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SAssignNew(ResponseComboBox, SComboBox< TSharedPtr<FString> >) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&ResponseComboBoxString) .OnGenerateWidget(this, &SChannelEditDialog::HandleResponseComboBoxGenerateWidget) .OnSelectionChanged(this, &SChannelEditDialog::HandleResponseComboBoxSelectionChanged) [ SNew(STextBlock) .Text(this, &SChannelEditDialog::HandleResponseComboBoxContentText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] // accept or cancel button + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SChannelEditDialog_Accept", "Accept")) .OnClicked(this, &SChannelEditDialog::OnAccept) .IsEnabled(this, &SChannelEditDialog::IsAcceptAvailable) ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SChannelEditDialog_Cancel", "Cancel")) .OnClicked(this, &SChannelEditDialog::OnCancel) ] ] ]
```

<a id="sym-1026287"></a>

## SChannelEditDialog::IsAcceptAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 257 · function

```
bool SChannelEditDialog::IsAcceptAvailable() const
```

AST · строки 257–260

```
259 Возвращает (ChannelSetup.Name != NAME_None && ChannelSetup.Name.ToString().Find(TEXT(" "))==INDEX_NONE)
```

<a id="sym-1026288"></a>

## SChannelEditDialog::OnAccept

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 262 · function

```
FReply SChannelEditDialog::OnAccept()
```

AST · строки 262–284

```
264 Если (OnValidateChannel.IsBound())
266   Если (OnValidateChannel.Execute(&ChannelSetup))
268     Записывает в bApplyChange значение true
269     Вызывает CloseWindow()
271   Иначе
274     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SChannelEditDialog_InvalidAccept", "Duplicate Name found."))
277 Иначе
280   Вызывает CloseWindow()
283 Возвращает FReply::Handled()
```

<a id="sym-1026289"></a>

## SChannelEditDialog::OnCancel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 286 · function

```
FReply SChannelEditDialog::OnCancel()
```

AST · строки 286–290

```
288 Вызывает CloseWindow()
289 Возвращает FReply::Handled()
```

<a id="sym-1026290"></a>

## SChannelEditDialog::CloseWindow

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 292 · function

```
void SChannelEditDialog::CloseWindow()
```

AST · строки 292–298

```
294 Если (WidgetWindow.IsValid())
296   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1026291"></a>

## SChannelEditDialog::OnTextChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 300 · function

```
void SChannelEditDialog::OnTextChanged(const FText & NewText)
```

AST · строки 300–314

```
302 Объявляет — FString NewName = NewText.ToString();
304 Если (NewName.Find(TEXT(" "))!=INDEX_NONE)
307   Вызывает NameBox->SetError(LOCTEXT("ChannelNameValidationWhitespaceError", "No white space is allowed"))
309 Иначе
311   Вызывает NameBox->SetError(FText::GetEmpty())
312   Вызывает NewNameEntered(NewText, ETextCommit::Default)
```

<a id="sym-1026292"></a>

## SChannelEditDialog::NewNameEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 316 · function

```
void SChannelEditDialog::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 316–328

```
319 Объявляет — FName NewName = FName(*NewText.ToString());
321 Если (NewName != ChannelSetup.Name)
323   Записывает в ChannelSetup.Name значение NewName
325   Вызывает NameBox->SetError(FText::GetEmpty())
```

<a id="sym-1026293"></a>

## SChannelEditDialog::GetName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 330 · function

```
FText SChannelEditDialog::GetName() const
```

AST · строки 330–338

```
332 Если (ChannelSetup.Name == NAME_None)
334   Возвращает FText::GetEmpty()
337 Возвращает FText::FromName(ChannelSetup.Name)
```

<a id="sym-1026294"></a>

## SChannelEditDialog::HandleResponseComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 339 · function

```
TSharedRef<SWidget> SChannelEditDialog::HandleResponseComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

AST · строки 339–344

```
341 Возвращает SNew(STextBlock) .Text(FText::FromString(*StringItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026295"></a>

## SChannelEditDialog::HandleResponseComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 346 · function

```
void SChannelEditDialog::HandleResponseComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

AST · строки 346–361

```
348 Цикл — for (auto Iter = ResponseComboBoxString.CreateConstIterator(); Iter; ++Iter)
350   Если (*Iter == StringItem)
352     Объявляет — ECollisionResponse NewResponse = (ECollisionResponse) Iter.GetIndex();
353     Вызывает check(NewResponse >= ECR_Ignore && NewResponse <= ECR_Block)
354     Записывает в ChannelSetup.DefaultResponse значение NewResponse
355     Завершает вызов без значения
360 Вызывает check(false)
```

<a id="sym-1026296"></a>

## SChannelEditDialog::HandleResponseComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 363 · function

```
FText SChannelEditDialog::HandleResponseComboBoxContentText() const
```

AST · строки 363–372

```
365 Объявляет — int32 Index = (int32)ChannelSetup.DefaultResponse;
366 Если (ResponseComboBoxString.IsValidIndex(Index))
368   Возвращает FText::FromString(*ResponseComboBoxString[Index])
371 Возвращает LOCTEXT("ChannelResponseTypeMessage", "Select Response")
```

<a id="sym-1026297"></a>

## SProfileEditDialog::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 381 · function

```
SProfileEditDialog::SLATE_BEGIN_ARGS(SProfileEditDialog)
```

AST · строки 381–385

```
382 Инициализирует — : _ProfileTemplate(NULL) , _CollisionProfile(NULL) , _ProfileIndex(INDEX_NONE)
385 Пустое тело функции.
```

<a id="sym-1026298"></a>

## SProfileEditDialog::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 396 · prototype

```
void SProfileEditDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026323)

<a id="sym-1026299"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 399 · prototype

```
TSharedRef<SWidget> SProfileEditDialog::HandleCollisionEnabledComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026335)

Комментарий исходника

```
widget event handlers
```

<a id="sym-1026300"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 400 · prototype

```
void SProfileEditDialog::HandleCollisionEnabledComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026336)

<a id="sym-1026301"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 401 · prototype

```
FText SProfileEditDialog::HandleCollisionEnabledComboBoxContentText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026337)

<a id="sym-1026302"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 403 · prototype

```
TSharedRef<SWidget> SProfileEditDialog::HandleObjectTypeComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026338)

<a id="sym-1026303"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 404 · prototype

```
void SProfileEditDialog::HandleObjectTypeComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026339)

<a id="sym-1026304"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 405 · prototype

```
FText SProfileEditDialog::HandleObjectTypeComboBoxContentText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026340)

<a id="sym-1026305"></a>

## SProfileEditDialog::GetName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 407 · prototype

```
FText SProfileEditDialog::GetName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026332)

<a id="sym-1026306"></a>

## SProfileEditDialog::NewNameEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 408 · prototype

```
void SProfileEditDialog::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026331)

<a id="sym-1026307"></a>

## SProfileEditDialog::OnTextChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 409 · prototype

```
void SProfileEditDialog::OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026330)

<a id="sym-1026308"></a>

## SProfileEditDialog::GetDescription

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 411 · prototype

```
FText SProfileEditDialog::GetDescription() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026334)

<a id="sym-1026309"></a>

## SProfileEditDialog::NewDescriptionEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 412 · prototype

```
void SProfileEditDialog::NewDescriptionEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026333)

<a id="sym-1026310"></a>

## SProfileEditDialog::OnAccept

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 415 · prototype

```
FReply SProfileEditDialog::OnAccept()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026327)

Комментарий исходника

```
window handler
```

<a id="sym-1026311"></a>

## SProfileEditDialog::OnCancel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 416 · prototype

```
FReply SProfileEditDialog::OnCancel()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026328)

<a id="sym-1026312"></a>

## SProfileEditDialog::IsAcceptAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 417 · prototype

```
bool SProfileEditDialog::IsAcceptAvailable() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026326)

<a id="sym-1026313"></a>

## SProfileEditDialog::CloseWindow

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 418 · prototype

```
void SProfileEditDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026329)

<a id="sym-1026314"></a>

## SProfileEditDialog::CanModify

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 420 · function

```
bool SProfileEditDialog::CanModify()
```

AST · строки 420–423

```
422 Возвращает ProfileTemplate.bCanModify
```

<a id="sym-1026315"></a>

## SProfileEditDialog::FillCollisionEnabledString

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 447 · prototype

```
void SProfileEditDialog::FillCollisionEnabledString()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026325)

<a id="sym-1026316"></a>

## SProfileEditDialog::FillObjectTypeString

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 448 · prototype

```
void SProfileEditDialog::FillObjectTypeString()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026324)

<a id="sym-1026317"></a>

## SProfileEditDialog::AddCollisionResponse

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 450 · prototype

```
void SProfileEditDialog::AddCollisionResponse()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026341)

<a id="sym-1026318"></a>

## SProfileEditDialog::AddCollisionChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 451 · prototype

```
void SProfileEditDialog::AddCollisionChannel(TArray<FCollisionChannelInfo> ValidCollisionChannels,bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026342)

<a id="sym-1026319"></a>

## SProfileEditDialog::OnCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 454 · prototype

```
void SProfileEditDialog::OnCollisionChannelChanged(ECheckBoxState InNewValue,int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026343)

Комментарий исходника

```
collision channel check boxes
```

<a id="sym-1026320"></a>

## SProfileEditDialog::IsCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 455 · prototype

```
ECheckBoxState SProfileEditDialog::IsCollisionChannelChecked(int32 ValidIndex,ECollisionResponse InCollisionResponse) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026344)

<a id="sym-1026321"></a>

## SProfileEditDialog::OnAllCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 457 · prototype

```
void SProfileEditDialog::OnAllCollisionChannelChanged(ECheckBoxState InNewValue,ECollisionResponse InCollisionResponse)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026345)

Комментарий исходника

```
all collision channel check boxes
```

<a id="sym-1026322"></a>

## SProfileEditDialog::IsAllCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 458 · prototype

```
ECheckBoxState SProfileEditDialog::IsAllCollisionChannelChecked(ECollisionResponse InCollisionResponse) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026346)

<a id="sym-1026323"></a>

## SProfileEditDialog::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 461 · function

```
void SProfileEditDialog::Construct(const FArguments & InArgs)
```

AST · строки 461–660

```
463 Записывает в bApplyChange значение false
465 Вызывает check(InArgs._CollisionProfile)
467 Если (InArgs._ProfileTemplate)
469   Записывает в ProfileTemplate значение *InArgs._ProfileTemplate
472 Записывает в CollisionProfile значение InArgs._CollisionProfile
473 Записывает в ProfileIndex значение InArgs._ProfileIndex
475 Записывает в OnValidateProfile значение InArgs._OnValidateProfile
476 Записывает в WidgetWindow значение InArgs._WidgetWindow
478 Записывает в ObjectTypeMapping значение InArgs._ObjectTypeMapping
480 Вызывает FillObjectTypeString()
481 Вызывает FillCollisionEnabledString()
483 Операция — this->ChildSlot [ SNew(SVerticalBox) // Profile name + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SProfileEditDialog_Name", "Name")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SAssignNew(NameBox, SEditableTextBox) .MinDesiredWidth(64.0f) .Text(this, &SProfileEditDialog::GetName) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(SProfileEditDialog::CanModify()) .OnTextCommitted(this, &SProfileEditDialog::NewNameEntered) .OnTextChanged(this, &SProfileEditDialog::OnTextChanged) ] ] // default CollisionEnabled + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SProfileEditDialog_CollisionEnabled", "CollisionEnabled")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SAssignNew(CollisionEnabledComboBox, SComboBox< TSharedPtr<FString> >) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&CollisionEnabledComboBoxString) .OnGenerateWidget(this, &SProfileEditDialog::HandleCollisionEnabledComboBoxGenerateWidget) .OnSelectionChanged(this, &SProfileEditDialog::HandleCollisionEnabledComboBoxSelectionChanged) [ SNew(STextBlock) .Text(this, &SProfileEditDialog::HandleCollisionEnabledComboBoxContentText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] // default ObjectType + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SProfileEditDialog_ObjectType", "ObjectType")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SAssignNew(ObjectTypeComboBox, SComboBox< TSharedPtr<FString> >) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&ObjectTypeComboBoxString) .OnGenerateWidget(this, &SProfileEditDialog::HandleObjectTypeComboBoxGenerateWidget) .OnSelectionChanged(this, &SProfileEditDialog::HandleObjectTypeComboBoxSelectionChanged) [ SNew(STextBlock) .Text(this, &SProfileEditDialog::HandleObjectTypeComboBoxContentText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] // Profile Description + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(100.f) [ SNew(STextBlock) .Text(LOCTEXT("SProfileEditDialog_Description", "Description")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) [ SNew(SEditableTextBox) .MinDesiredWidth(128.0f) .Text(this, &SProfileEditDialog::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnTextCommitted(this, &SProfileEditDialog::NewDescriptionEntered) ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(SCollisionPanel, SVerticalBox) ] ] // accept or cancel button + SVerticalBox::Slot() .AutoHeight() .Padding(1.f,3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SProfileEditDialog_Accept", "Accept")) .OnClicked(this, &SProfileEditDialog::OnAccept) .IsEnabled(this, &SProfileEditDialog::IsAcceptAvailable) ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SProfileEditDialog_Cancel", "Cancel")) .OnClicked(this, &SProfileEditDialog::OnCancel) ] ] ]
659 Вызывает AddCollisionResponse()
```

<a id="sym-1026324"></a>

## SProfileEditDialog::FillObjectTypeString

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 662 · function

```
void SProfileEditDialog::FillObjectTypeString()
```

AST · строки 662–673

```
664 Вызывает ObjectTypeComboBoxString.Empty()
665 Цикл — for(auto Iter = ObjectTypeMapping.CreateConstIterator(); Iter; ++Iter)
667   Объявляет — ECollisionChannel Channel = *Iter;
668   Объявляет — FName ChannelName = CollisionProfile->ReturnChannelNameFromContainerIndex((int32)Channel);
670   Вызывает ObjectTypeComboBoxString.Add(MakeShareable(new FString(ChannelName.ToString())))
```

<a id="sym-1026325"></a>

## SProfileEditDialog::FillCollisionEnabledString

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 675 · function

```
void SProfileEditDialog::FillCollisionEnabledString()
```

AST · строки 675–684

```
677 Вызывает CollisionEnabledComboBoxString.Empty()
678 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("No Collision"))))
679 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("Query Only (No Physics Collision)"))))
680 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("Physics Only (No Query Collision)"))))
681 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("Collision Enabled (Query and Physics)"))))
682 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("Probe Only (No Query or Physics Collision)"))))
683 Вызывает CollisionEnabledComboBoxString.Add(MakeShareable(new FString(TEXT("Query and Probe (No Physics Collision)"))))
```

<a id="sym-1026326"></a>

## SProfileEditDialog::IsAcceptAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 686 · function

```
bool SProfileEditDialog::IsAcceptAvailable() const
```

AST · строки 686–689

```
688 Возвращает (ProfileTemplate.Name != NAME_None && ProfileTemplate.Name.ToString().Find(TEXT(" "))==INDEX_NONE)
```

<a id="sym-1026327"></a>

## SProfileEditDialog::OnAccept

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 691 · function

```
FReply SProfileEditDialog::OnAccept()
```

AST · строки 691–713

```
693 Если (OnValidateProfile.IsBound())
695   Если (OnValidateProfile.Execute(&ProfileTemplate, ProfileIndex))
697     Записывает в bApplyChange значение true
698     Вызывает CloseWindow()
700   Иначе
703     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SProfileEditDialog_InvalidAccept", "Duplicate Name found."))
706 Иначе
709   Вызывает CloseWindow()
712 Возвращает FReply::Handled()
```

<a id="sym-1026328"></a>

## SProfileEditDialog::OnCancel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 715 · function

```
FReply SProfileEditDialog::OnCancel()
```

AST · строки 715–719

```
717 Вызывает CloseWindow()
718 Возвращает FReply::Handled()
```

<a id="sym-1026329"></a>

## SProfileEditDialog::CloseWindow

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 721 · function

```
void SProfileEditDialog::CloseWindow()
```

AST · строки 721–727

```
723 Если (WidgetWindow.IsValid())
725   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1026330"></a>

## SProfileEditDialog::OnTextChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 729 · function

```
void SProfileEditDialog::OnTextChanged(const FText & NewText)
```

AST · строки 729–743

```
731 Объявляет — FString NewName = NewText.ToString();
733 Если (NewName.Find(TEXT(" "))!=INDEX_NONE)
736   Вызывает NameBox->SetError(TEXT("No white space is allowed"))
738 Иначе
740   Вызывает NameBox->SetError(TEXT(""))
741   Вызывает NewNameEntered(NewText, ETextCommit::Default)
```

<a id="sym-1026331"></a>

## SProfileEditDialog::NewNameEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 745 · function

```
void SProfileEditDialog::NewNameEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 745–759

```
749 Объявляет — FName NewName = FName(*NewText.ToString());
752 Если (NewName != ProfileTemplate.Name)
754   Записывает в ProfileTemplate.Name значение NewName
756   Вызывает NameBox->SetError(TEXT(""))
```

<a id="sym-1026332"></a>

## SProfileEditDialog::GetName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 761 · function

```
FText SProfileEditDialog::GetName() const
```

AST · строки 761–769

```
763 Если (ProfileTemplate.Name == NAME_None)
765   Возвращает FText::FromString(TEXT(""))
768 Возвращает FText::FromName(ProfileTemplate.Name)
```

<a id="sym-1026333"></a>

## SProfileEditDialog::NewDescriptionEntered

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 771 · function

```
void SProfileEditDialog::NewDescriptionEntered(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 771–778

```
774 Если ((CommitInfo == ETextCommit::OnEnter) || (CommitInfo == ETextCommit::OnUserMovedFocus))
776   Записывает в ProfileTemplate.HelpMessage значение *NewText.ToString()
```

<a id="sym-1026334"></a>

## SProfileEditDialog::GetDescription

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 780 · function

```
FText SProfileEditDialog::GetDescription() const
```

Возвращает результат FText::FromString с аргументами ProfileTemplate.HelpMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает FText::FromString(ProfileTemplate.HelpMessage)
```

<a id="sym-1026335"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 785 · function

```
TSharedRef<SWidget> SProfileEditDialog::HandleCollisionEnabledComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

AST · строки 785–790

```
787 Возвращает SNew(STextBlock) .Text(FText::FromString(*StringItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026336"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 792 · function

```
void SProfileEditDialog::HandleCollisionEnabledComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

AST · строки 792–807

```
794 Цикл — for(auto Iter = CollisionEnabledComboBoxString.CreateConstIterator(); Iter; ++Iter)
796   Если (*Iter == StringItem)
798     Объявляет — ECollisionEnabled::Type NewCollisionEnabled = (ECollisionEnabled::Type)Iter.GetIndex();
799     Вызывает check(NewCollisionEnabled >= ECollisionEnabled::NoCollision && NewCollisionEnabled <= ECollisionEnabled::QueryAndProbe)
800     Записывает в ProfileTemplate.CollisionEnabled значение NewCollisionEnabled
801     Завершает вызов без значения
806 Вызывает check(false)
```

<a id="sym-1026337"></a>

## SProfileEditDialog::HandleCollisionEnabledComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 809 · function

```
FText SProfileEditDialog::HandleCollisionEnabledComboBoxContentText() const
```

AST · строки 809–818

```
811 Объявляет — int32 Index = (int32)ProfileTemplate.CollisionEnabled;
812 Если (CollisionEnabledComboBoxString.IsValidIndex(Index))
814   Возвращает FText::FromString(*CollisionEnabledComboBoxString[Index])
817 Возвращает LOCTEXT("ProfileCollisionEnabledMessage", "Select CollisionEnabled")
```

<a id="sym-1026338"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 821 · function

```
TSharedRef<SWidget> SProfileEditDialog::HandleObjectTypeComboBoxGenerateWidget(TSharedPtr<FString> StringItem)
```

AST · строки 821–826

```
823 Возвращает SNew(STextBlock) .Text(FText::FromString(*StringItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026339"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 828 · function

```
void SProfileEditDialog::HandleObjectTypeComboBoxSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

AST · строки 828–851

```
830 Цикл — for(auto Iter = ObjectTypeComboBoxString.CreateConstIterator(); Iter; ++Iter)
832   Если (*Iter == StringItem)
834     Объявляет — int32 Index = Iter.GetIndex();
835     Если (ObjectTypeMapping.IsValidIndex(Index))
837       Объявляет — FName ObjectTypeName = CollisionProfile->ReturnChannelNameFromContainerIndex(ObjectTypeMapping[Index]);
838       Записывает в ProfileTemplate.ObjectTypeName значение ObjectTypeName
839       Записывает в ProfileTemplate.ObjectType значение ObjectTypeMapping[Index]
841     Иначе
845     Завершает вызов без значения
850 Вызывает check(false)
```

<a id="sym-1026340"></a>

## SProfileEditDialog::HandleObjectTypeComboBoxContentText

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 853 · function

```
FText SProfileEditDialog::HandleObjectTypeComboBoxContentText() const
```

AST · строки 853–868

```
855 Цикл — for(auto Iter = ObjectTypeMapping.CreateConstIterator(); Iter; ++Iter)
857   Если (*Iter == ProfileTemplate.ObjectType)
859     Объявляет — int32 Index = Iter.GetIndex();
860     Если (ObjectTypeComboBoxString.IsValidIndex(Index))
862       Возвращает FText::FromString(*ObjectTypeComboBoxString[Index])
867 Возвращает LOCTEXT("ProfileObjectTypeMessage", "Select ObjectType")
```

<a id="sym-1026341"></a>

## SProfileEditDialog::AddCollisionResponse

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 870 · function

```
void SProfileEditDialog::AddCollisionResponse()
```

AST · строки 870–1052

```
872 Вызывает check(SCollisionPanel.IsValid())
875 Объявляет — TArray<FCollisionChannelInfo> ValidCollisionChannels;
876 Объявляет — UEnum * Enum = StaticEnum<ECollisionChannel>();
878 Вызывает check(Enum)
879 Объявляет — const FString KeyName = TEXT("DisplayName");
880 Объявляет — const FString TraceType = TEXT("TraceQuery");
883 Объявляет — int32 NumEnum = Enum->NumEnums();
884 Вызывает ValidCollisionChannels.Empty(NumEnum)
887 Цикл — for(int32 EnumIndex=0; EnumIndex<NumEnum; ++EnumIndex)
889   Объявляет — const FString& EnumMetaData = Enum->GetMetaData(*KeyName, EnumIndex);
890   Если (EnumMetaData.Len() > 0)
892     Объявляет — FCollisionChannelInfo Info;
893     Записывает в Info.DisplayName значение EnumMetaData
894     Записывает в Info.CollisionChannel значение (ECollisionChannel)EnumIndex
895     Если (Enum->GetMetaData(*TraceType, EnumIndex) == TEXT("1"))
897       Записывает в Info.TraceType значение true
899     Иначе
901       Записывает в Info.TraceType значение false
904     Вызывает ValidCollisionChannels.Add(Info)
908 Операция — SCollisionPanel->AddSlot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) ]
916 Операция — SCollisionPanel->AddSlot() .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1) [ SNew( STextBlock ) .Text(LOCTEXT("SProfileEditDialog_CR_Label", "Collision Responses")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .ToolTipText(LOCTEXT("SProfileEditDialog_CR_LabelToolTip", "When trace by channel, this information will be used for filtering.")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ IDocumentation::Get()->CreateAnchor( TEXT("Engine/Physics/Collision") ) ] ] +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .HAlign( HAlign_Left ) .Content() [ SNew (STextBlock) .Text(LOCTEXT("IgnoreCollisionLabel", "Ignore")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign( HAlign_Left ) .WidthOverride(RowWidth_Customization) .Content() [ SNew (STextBlock) .Text(LOCTEXT("OverlapCollisionLabel", "Overlap")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .HAlign( HAlign_Left ) .Content() [ SNew (STextBlock) .Text(LOCTEXT("BlockCollisionLabel", "Block")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] ] ]
987 Операция — SCollisionPanel->AddSlot() .Padding(3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(TEXT(""))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &SProfileEditDialog::OnAllCollisionChannelChanged, ECR_Ignore ) .IsChecked( this, &SProfileEditDialog::IsAllCollisionChannelChecked, ECR_Ignore ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &SProfileEditDialog::OnAllCollisionChannelChanged, ECR_Overlap ) .IsChecked( this, &SProfileEditDialog::IsAllCollisionChannelChecked, ECR_Overlap ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &SProfileEditDialog::OnAllCollisionChannelChanged, ECR_Block ) .IsChecked( this, &SProfileEditDialog::IsAllCollisionChannelChecked, ECR_Block ) ] ] ] ]
1043 Операция — SCollisionPanel->AddSlot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) ]
1050 Вызывает AddCollisionChannel(ValidCollisionChannels, true)
1051 Вызывает AddCollisionChannel(ValidCollisionChannels, false)
```

<a id="sym-1026342"></a>

## SProfileEditDialog::AddCollisionChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1054 · function

```
void SProfileEditDialog::AddCollisionChannel(TArray<FCollisionChannelInfo> ValidCollisionChannels,bool bTraceType)
```

AST · строки 1054–1142

```
1057 Объявляет — FText TitleText, TitleToolTip;
1058 Если (bTraceType)
1060   Записывает в TitleText значение LOCTEXT("SProfileEditDialog_CR_TraceType", "Trace Type")
1061   Записывает в TitleToolTip значение LOCTEXT("SProfileEditDialog_CR_TraceTypeTooltip", "Trace Type Channels")
1063 Иначе
1065   Записывает в TitleText значение LOCTEXT("SProfileEditDialog_CR_ObjectType", "Object Type")
1066   Записывает в TitleToolTip значение LOCTEXT("SProfileEditDialog_CR_ObjectTypeTooltip", "Object Type Channels")
1069 Операция — SCollisionPanel->AddSlot() .Padding(3.f) [ SNew(STextBlock) .Text(TitleText) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .ToolTipText(TitleToolTip) ]
1078 Цикл — for ( int32 Index=0; Index<ValidCollisionChannels.Num(); ++Index )
1080   Если (ValidCollisionChannels[Index].TraceType == bTraceType)
1082     Объявляет — const FString& DisplayName = ValidCollisionChannels[Index].DisplayName;
1083     Объявляет — int32 ChannelIndex = (int32)ValidCollisionChannels[Index].CollisionChannel;
1085     Операция — SCollisionPanel->AddSlot() .Padding(6.f, 3.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew( STextBlock ) .Text(FText::FromString(DisplayName)) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("SProfileEditDialog_CR_ToolTip", "When trace by channel, this information will be used for filtering.")) ] +SHorizontalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SProfileEditDialog::OnCollisionChannelChanged, ChannelIndex, ECR_Ignore) .IsChecked(this, &SProfileEditDialog::IsCollisionChannelChecked, ChannelIndex, ECR_Ignore) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SProfileEditDialog::OnCollisionChannelChanged, ChannelIndex, ECR_Overlap) .IsChecked(this, &SProfileEditDialog::IsCollisionChannelChecked, ChannelIndex, ECR_Overlap) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(COLLIISION_COLUMN_WIDTH) .Content() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SProfileEditDialog::OnCollisionChannelChanged, ChannelIndex, ECR_Block) .IsChecked(this, &SProfileEditDialog::IsCollisionChannelChecked, ChannelIndex, ECR_Block) ] ] ] ]
```

<a id="sym-1026343"></a>

## SProfileEditDialog::OnCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1144 · function

```
void SProfileEditDialog::OnCollisionChannelChanged(ECheckBoxState InNewValue,int32 ValidIndex,ECollisionResponse InCollisionResponse)
```

AST · строки 1144–1150

```
1146 Если (ValidIndex >= 0 && ValidIndex < MaxNumCollisionChannels)
1148   Записывает в ProfileTemplate.ResponseToChannels.EnumArray[ValidIndex] значение static_cast<uint8>(InCollisionResponse)
```

<a id="sym-1026344"></a>

## SProfileEditDialog::IsCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1152 · function

```
ECheckBoxState SProfileEditDialog::IsCollisionChannelChecked(int32 ValidIndex,ECollisionResponse InCollisionResponse) const
```

AST · строки 1152–1165

```
1154 Объявляет — TArray<uint8> CollisionResponses;
1156 Если ( ValidIndex >= 0 && ValidIndex < MaxNumCollisionChannels )
1158   Если (ProfileTemplate.ResponseToChannels.EnumArray[ValidIndex] == static_cast<uint8>(InCollisionResponse))
1160     Возвращает ECheckBoxState::Checked
1164 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1026345"></a>

## SProfileEditDialog::OnAllCollisionChannelChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1167 · function

```
void SProfileEditDialog::OnAllCollisionChannelChanged(ECheckBoxState InNewValue,ECollisionResponse InCollisionResponse)
```

AST · строки 1167–1173

```
1169 Цикл — for(int32 Index=0; Index<MaxNumCollisionChannels; ++Index)
1171   Записывает в ProfileTemplate.ResponseToChannels.EnumArray[Index] значение static_cast<uint8>(InCollisionResponse)
```

<a id="sym-1026346"></a>

## SProfileEditDialog::IsAllCollisionChannelChecked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1175 · function

```
ECheckBoxState SProfileEditDialog::IsAllCollisionChannelChecked(ECollisionResponse InCollisionResponse) const
```

AST · строки 1175–1186

```
1177 Цикл — for(int32 Index=0; Index<MaxNumCollisionChannels; ++Index)
1179   Если (ProfileTemplate.ResponseToChannels.EnumArray[Index] != static_cast<uint8>(InCollisionResponse))
1181     Возвращает ECheckBoxState::Unchecked
1185 Возвращает ECheckBoxState::Checked
```

<a id="sym-1026347"></a>

## SChannelListItem::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1191 · function

```
void SChannelListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1191–1196

```
1193 Записывает в ChannelSetup значение InArgs._ChannelSetup
1194 Вызывает check(ChannelSetup.IsValid())
1195 Вызывает SMultiColumnTableRow< TSharedPtr<FChannelListItem> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1026348"></a>

## SChannelListItem::GetDefaultResponse

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1198 · function

```
FText SChannelListItem::GetDefaultResponse() const
```

AST · строки 1198–1211

```
1200 Выбор ветви — switch (ChannelSetup->DefaultResponse)
1202   Ветка ECR_Ignore
1203     Возвращает LOCTEXT("ECR_Ignore", "Ignore")
1204   Ветка ECR_Overlap
1205     Возвращает LOCTEXT("ECR_Overlap", "Overlap")
1206   Ветка ECR_Block
1207     Возвращает LOCTEXT("ECR_Block", "Block")
1210 Возвращает LOCTEXT("ECR_Error", "ERROR")
```

<a id="sym-1026349"></a>

## SChannelListItem::GenerateWidgetForColumn

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1213 · function

```
TSharedRef<SWidget> SChannelListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1213–1241

```
1215 Если (ColumnName == TEXT("Name"))
1217   Возвращает SNew(SBox) .HeightOverride(20.f) .Padding(FMargin(3.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(ChannelSetup->Name)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1227 Иначе
1227   Если (ColumnName == TEXT("DefaultResponse"))
1229     Возвращает SNew(SBox) .HeightOverride(20.f) .Padding(FMargin(3.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SChannelListItem::GetDefaultResponse()) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1240 Возвращает SNullWidget::NullWidget
```

<a id="sym-1026350"></a>

## SProfileListItem::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1248 · function

```
void SProfileListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1248–1253

```
1250 Записывает в ProfileTemplate значение InArgs._ProfileTemplate
1251 Вызывает check(ProfileTemplate.IsValid())
1252 Вызывает SMultiColumnTableRow< TSharedPtr<FProfileListItem> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1026351"></a>

## SProfileListItem::GetObjectType

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1255 · function

```
FText SProfileListItem::GetObjectType() const
```

Возвращает результат FText::FromName с аргументами ProfileTemplate->ObjectTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает FText::FromName(ProfileTemplate->ObjectTypeName)
```

<a id="sym-1026352"></a>

## SProfileListItem::GetCollsionEnabled

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1260 · function

```
FText SProfileListItem::GetCollsionEnabled() const
```

AST · строки 1260–1279

```
1262 Выбор ветви — switch(ProfileTemplate->CollisionEnabled)
1264   Ветка ECollisionEnabled::NoCollision
1265     Возвращает LOCTEXT("ECollisionEnabled_NoCollision", "No Collision")
1266   Ветка ECollisionEnabled::QueryOnly
1267     Возвращает LOCTEXT("ECollisionEnabled_QueryOnly", "Query Only (No Physics Collision)")
1268   Ветка ECollisionEnabled::PhysicsOnly
1269     Возвращает LOCTEXT("ECollisionEnabled_PhysicsOnly", "Physics Only (No Query Collision)")
1270   Ветка ECollisionEnabled::QueryAndPhysics
1271     Возвращает LOCTEXT("ECollisionEnabled_QueryAndPhysics", "Collision Enabled (Query and Physics)")
1272   Ветка ECollisionEnabled::ProbeOnly
1273     Возвращает LOCTEXT("ECollisionEnabled_Probe", "Probe Only (No Query or Physics Collision)")
1274   Ветка ECollisionEnabled::QueryAndProbe
1275     Возвращает LOCTEXT("ECollisionEnabled_QueryAndProbe", "Query and Probe (No Physics Collision)")
1278 Возвращает LOCTEXT("ECollisionEnabled_Error", "ERROR")
```

<a id="sym-1026353"></a>

## SProfileListItem::GenerateWidgetForColumn

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1281 · function

```
TSharedRef<SWidget> SProfileListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1281–1354

```
1283 Если (ColumnName == TEXT("Engine"))
1285   Если (ProfileTemplate->bCanModify == false)
1287     Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.Collision_Engine")) .ToolTipText(LOCTEXT("CantModify_Tooltip", "You can't modify the name of Engine profiles")) ]
1296   Иначе
1298     Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.Collision_Game")) .ToolTipText(LOCTEXT("CanModify_Tooltip", "This is your custom project profile")) ]
1308 Иначе
1308   Если (ColumnName == TEXT("Name"))
1310     Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(ProfileTemplate->Name)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1319   Иначе
1319     Если (ColumnName == TEXT("Collision"))
1321       Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SProfileListItem::GetCollsionEnabled()) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1330     Иначе
1330       Если (ColumnName == TEXT("ObjectType"))
1332         Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SProfileListItem::GetObjectType()) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1341       Иначе
1341         Если (ColumnName == TEXT("Description"))
1343           Возвращает SNew(SBox) .HeightOverride(20.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ProfileTemplate->HelpMessage)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
1353 Возвращает SNullWidget::NullWidget
```

<a id="sym-1026354"></a>

## FCollisionProfileDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1358 · function

```
TSharedRef<IDetailCustomization> FCollisionProfileDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCollisionProfileDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1361

```
1360 Возвращает MakeShareable( new FCollisionProfileDetails )
```

<a id="sym-1026355"></a>

## FCollisionProfileDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1363 · function

```
void FCollisionProfileDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1363–1713

```
1365 Объявляет — IDetailCategoryBuilder& ObjectChannelCategory = DetailBuilder.EditCategory("Object Channels");
1366 Объявляет — IDetailCategoryBuilder& TraceChannelCategory = DetailBuilder.EditCategory("Trace Channels");
1367 Объявляет — IDetailCategoryBuilder& PresetCategory = DetailBuilder.EditCategory("Preset");
1369 Записывает в CollisionProfile значение UCollisionProfile::Get()
1370 Вызывает check(CollisionProfile)
1373 Вызывает SavedData.Save(CollisionProfile)
1375 Вызывает RefreshChannelList(true)
1376 Вызывает RefreshChannelList(false)
1377 Вызывает RefreshProfileList()
1379 Вызывает PresetCategory.InitiallyCollapsed(true)
1380 Вызывает PresetCategory.RestoreExpansionState(false)
1382 Объявляет — const FString ObjectChannelDocLink = TEXT("Shared/Collision");
1383 Объявляет — const FString TraceChannelDocLink = TEXT("Shared/Collision");
1384 Объявляет — const FString PresetsDocLink = TEXT("Shared/Collision");
1386 Объявляет — TSharedPtr<SToolTip> ObjectChannelTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditCollisionObject", "Edit collision object types."), NULL, ObjectChannelDocLink, TEXT("ObjectChannel"));
1387 Объявляет — TSharedPtr<SToolTip> TraceChannelTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditCollisionChannel", "Edit collision trace channels."), NULL, TraceChannelDocLink, TEXT("TraceChannel"));
1388 Объявляет — TSharedPtr<SToolTip> ProfileTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("EditCollisionPreset", "Edit collision presets."), NULL, PresetsDocLink, TEXT("Preset"));
1391 Операция — ObjectChannelCategory.AddCustomRow(LOCTEXT("CustomCollisionObjectChannels", "ObjectChannels")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 10.f) .FillWidth(1.f) [ SNew(STextBlock) .AutoWrapText(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(ObjectChannelTooltip) .Text(LOCTEXT("ObjectChannel_Menu_Description", "You can have up to 50 custom channels including object and trace channels. This is the list of object types for your project. If you delete an object type that is being used by the game, any uses of that type will revert to WorldStatic.")) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_NewObject", "New Object Channel...")) .OnClicked(this, &FCollisionProfileDetails::OnNewChannel, false) .IsEnabled(this, &FCollisionProfileDetails::IsNewChannelAvailable) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_Edit", "Edit...")) .OnClicked(this, &FCollisionProfileDetails::OnEditChannel, false) .IsEnabled(this, &FCollisionProfileDetails::IsAnyChannelSelected, false) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_Delete", "Delete...")) .OnClicked(this, &FCollisionProfileDetails::OnDeleteChannel, false) .IsEnabled(this, &FCollisionProfileDetails::IsAnyChannelSelected, false) ] ] +SVerticalBox::Slot() .Padding(5.f) .FillHeight(1.f) [ SNew(SBox) .MaxDesiredHeight(200.f) [ SAssignNew(ObjectChannelListView, SChannelListView) .ListItemsSource(&ObjectChannelList) .OnGenerateRow(this, &FCollisionProfileDetails::HandleGenerateChannelWidget) .OnMouseButtonDoubleClick(this, &FCollisionProfileDetails::OnObjectChannelListItemDoubleClicked) .SelectionMode(ESelectionMode::Single) .HeaderRow( SNew(SHeaderRow) // Name + SHeaderRow::Column("Name") .HAlignCell(HAlign_Left) .FillWidth(1.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ChannelListHeader_Name", "Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Default Response + SHeaderRow::Column("DefaultResponse") .HAlignCell(HAlign_Left) .FillWidth(1.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ChannelListHeader_DefaultResponse", "Default Response")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ) ] ] ]
1487 Операция — TraceChannelCategory.AddCustomRow(LOCTEXT("CustomCollisionTraceChannels", "TraceChannels")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 10.f) .FillWidth(1.f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .AutoWrapText(true) .ToolTip(TraceChannelTooltip) .Text(LOCTEXT("TraceChannel_Menu_Description", "You can have up to 50 custom channels including object and trace channels. This is the list of trace channels for your project. If you delete a trace channel that is being used by the game, the behavior of the trace is undefined.")) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_NewTrace", "New Trace Channel...")) .OnClicked(this, &FCollisionProfileDetails::OnNewChannel, true) .IsEnabled(this, &FCollisionProfileDetails::IsNewChannelAvailable) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_Edit", "Edit...")) .OnClicked(this, &FCollisionProfileDetails::OnEditChannel, true) .IsEnabled(this, &FCollisionProfileDetails::IsAnyChannelSelected, true) ] +SHorizontalBox::Slot() .Padding(2.f, 10.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ChannelMenu_Delete", "Delete...")) .OnClicked(this, &FCollisionProfileDetails::OnDeleteChannel, true) .IsEnabled(this, &FCollisionProfileDetails::IsAnyChannelSelected, true) ] ] +SVerticalBox::Slot() .Padding(5.f) .FillHeight(1.f) [ SNew(SBox) .MaxDesiredHeight(400.f) [ SAssignNew(TraceChannelListView, SChannelListView) .ListItemsSource(&TraceChannelList) .OnGenerateRow(this, &FCollisionProfileDetails::HandleGenerateChannelWidget) .OnMouseButtonDoubleClick(this, &FCollisionProfileDetails::OnTraceChannelListItemDoubleClicked) .SelectionMode(ESelectionMode::Single) .HeaderRow( SNew(SHeaderRow) // Name + SHeaderRow::Column("Name") .HAlignCell(HAlign_Left) .FillWidth(1.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ChannelListHeader_Name", "Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Default Response + SHeaderRow::Column("DefaultResponse") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ChannelListHeader_DefaultResponse", "Default Response")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ) ] ] ]
1584 Операция — PresetCategory.AddCustomRow(LOCTEXT("CustomCollisionProfiles", "Presets")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.f, 2.f) .FillWidth(1.f) [ SNew(STextBlock) .AutoWrapText(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(ProfileTooltip) .Text(LOCTEXT("Profile_Menu_Description", "You can modify any of your project profiles. Please note that if you modify profile, it can change collision behavior. Please be careful when you change currently exisiting (used) collision profiles.")) ] +SHorizontalBox::Slot() .Padding(2.f, 2.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ProfileMenu_New", "New...")) .OnClicked(this, &FCollisionProfileDetails::OnNewProfile) ] +SHorizontalBox::Slot() .Padding(2.f, 2.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ProfileMenu_Edit", "Edit...")) .OnClicked(this, &FCollisionProfileDetails::OnEditProfile) .IsEnabled(this, &FCollisionProfileDetails::IsAnyProfileSelected) ] +SHorizontalBox::Slot() .Padding(2.f, 2.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ProfileMenu_Delete", "Delete...")) .OnClicked(this, &FCollisionProfileDetails::OnDeleteProfile) .IsEnabled(this, &FCollisionProfileDetails::IsAnyProfileSelected) ] ] +SVerticalBox::Slot() .Padding(5.f) .FillHeight(1.f) [ SNew(SBox) .MaxDesiredHeight(600.f) [ SAssignNew(ProfileListView, SProfileListView) .ListItemsSource(&ProfileList) .OnGenerateRow(this, &FCollisionProfileDetails::HandleGenerateProfileWidget) .OnMouseButtonDoubleClick(this, &FCollisionProfileDetails::OnProfileListItemDoubleClicked) .SelectionMode(ESelectionMode::Single) .HeaderRow( SNew(SHeaderRow) // Name + SHeaderRow::Column("Engine") .HAlignCell(HAlign_Left) .FixedWidth(30.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::GetEmpty()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // Name + SHeaderRow::Column("Name") .HAlignCell(HAlign_Left) .FillWidth(1.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ProfileListHeader_Name", "Name")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Default Response + SHeaderRow::Column("Collision") .HAlignCell(HAlign_Left) .FillWidth(1) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ProfileListHeader_Collision", "Collision")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Trace Type + SHeaderRow::Column("ObjectType") .HAlignCell(HAlign_Left) .FillWidth(1.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ProfileListHeader_ObjectType", "Object Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Static Object + SHeaderRow::Column("Description") .HAlignCell(HAlign_Left) .FillWidth(2.f) .HeaderContentPadding(FMargin(0.f, 3.f)) [ SNew(STextBlock) .Text(LOCTEXT("ProfileListHeader_Description", "Description")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ) ] ] ]
```

<a id="sym-1026356"></a>

## FCollisionProfileDetails::CommitProfileChange

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1715 · function

```
void FCollisionProfileDetails::CommitProfileChange(int32 ProfileIndex,FCollisionResponseTemplate & NewProfile)
```

AST · строки 1715–1807

```
1717 Объявляет — FCollisionResponseTemplate & SourceProfile = CollisionProfile->Profiles[ProfileIndex];
1720 Если (SourceProfile.Name != NewProfile.Name)
1722   Вызывает CollisionProfile->AddProfileRedirect(SourceProfile.Name, NewProfile.Name)
1725 Если (SourceProfile.bCanModify)
1728   Вызывает CollisionProfile->SaveCustomResponses(NewProfile)
1729   Записывает в SourceProfile значение (NewProfile)
1731 Иначе
1735   Записывает в SourceProfile.CollisionEnabled значение NewProfile.CollisionEnabled
1736   Записывает в SourceProfile.ObjectTypeName значение NewProfile.ObjectTypeName
1737   Записывает в SourceProfile.HelpMessage значение NewProfile.HelpMessage
1741   Объявляет — FCollisionResponseTemplate & SavedProfile = SavedData.Profiles[ProfileIndex];
1742   Объявляет — TArray<FResponseChannel> NewCustomResponses;
1744   Операция — struct FFindByName { FName Name; FFindByName(FName InName): Name(InName) { } bool operator() (const FResponseChannel& Element) const { return (Name == Element.Channel); } bool operator() (const FCustomProfile& Element) const { return (Name == Element.Name); } }
1762   Цикл — for (int32 Index = 0; Index<MaxNumCollisionChannels; ++Index)
1764     Если (NewProfile.ResponseToChannels.EnumArray[Index] != SavedProfile.ResponseToChannels.EnumArray[Index])
1766       Объявляет — FName ChannelName = CollisionProfile->ChannelDisplayNames[Index];
1767       Вызывает NewCustomResponses.Add( FResponseChannel(ChannelName, (ECollisionResponse) NewProfile.ResponseToChannels.EnumArray[Index]) )
1772   Если ( NewCustomResponses.Num() > 0 )
1774     Объявляет — FCustomProfile * CurrentProfile = CollisionProfile->EditProfiles.FindByPredicate(FFindByName(NewProfile.Name));
1775     Если ( !CurrentProfile )
1778       Объявляет — FCustomProfile NewCustomProfile;
1779       Записывает в NewCustomProfile.Name значение NewProfile.Name
1780       Записывает в NewCustomProfile.CustomResponses значение NewCustomResponses
1781       Вызывает CollisionProfile->EditProfiles.Add(NewCustomProfile)
1783     Иначе
1786       Перебор — for (auto & Iter : NewCustomResponses)
1788         Объявляет — FResponseChannel * CurrentChannel = CurrentProfile->CustomResponses.FindByPredicate(FFindByName(Iter.Channel));
1790         Если (CurrentChannel)
1792           Если (CurrentChannel->Response != Iter.Response)
1794             Записывает в CurrentChannel->Response значение Iter.Response
1797         Иначе
1800           Вызывает CurrentProfile->CustomResponses.Add(Iter)
```

<a id="sym-1026357"></a>

## FCollisionProfileDetails::CommitProfileChange::FFindByName::FFindByName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1748 · function

```
FCollisionProfileDetails::CommitProfileChange::FFindByName::FFindByName(FName InName)
```

AST · строки 1748–1748

```
1748 Инициализирует — : Name(InName)
1748 Пустое тело функции.
```

<a id="sym-1026358"></a>

## FCollisionProfileDetails::CommitProfileChange::FFindByName::operator () 

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1750 · function

```
bool FCollisionProfileDetails::CommitProfileChange::FFindByName::operator () (const FResponseChannel & Element) const
```

AST · строки 1750–1753

```
1752 Возвращает (Name == Element.Channel)
```

<a id="sym-1026359"></a>

## FCollisionProfileDetails::CommitProfileChange::FFindByName::operator () 

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1755 · function

```
bool FCollisionProfileDetails::CommitProfileChange::FFindByName::operator () (const FCustomProfile & Element) const
```

AST · строки 1755–1758

```
1757 Возвращает (Name == Element.Name)
```

<a id="sym-1026360"></a>

## FCollisionProfileDetails::UpdateChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1809 · function

```
void FCollisionProfileDetails::UpdateChannel(bool bTraceType)
```

AST · строки 1809–1822

```
1811 Вызывает RefreshChannelList(bTraceType)
1812 Если (bTraceType)
1814   Вызывает TraceChannelListView->RequestListRefresh()
1816 Иначе
1818   Вызывает ObjectChannelListView->RequestListRefresh()
1821 Вызывает UpdateProfile()
```

<a id="sym-1026361"></a>

## FCollisionProfileDetails::UpdateProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1824 · function

```
void FCollisionProfileDetails::UpdateProfile()
```

AST · строки 1824–1834

```
1826 Вызывает CollisionProfile->LoadProfileConfig(true)
1827 Объявляет — const FString SpecificFileLocation;
1828 Объявляет — const bool bWarnIfFail = false;
1829 Вызывает CollisionProfile->TryUpdateDefaultConfigFile(SpecificFileLocation, bWarnIfFail)
1830 Вызывает SavedData.Save(CollisionProfile)
1832 Вызывает RefreshProfileList()
1833 Вызывает ProfileListView->RequestListRefresh()
```

<a id="sym-1026362"></a>

## FCollisionProfileDetails::RefreshChannelList

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1836 · function

```
void FCollisionProfileDetails::RefreshChannelList(bool bTraceType)
```

AST · строки 1836–1864

```
1838 Если (bTraceType)
1840   Вызывает TraceChannelList.Empty()
1842   Цикл — for(auto Iter = CollisionProfile->DefaultChannelResponses.CreateIterator(); Iter; ++Iter)
1845     Если (Iter->Channel >= MinCustomCollisionChannel && Iter->bTraceType)
1847       Вызывает TraceChannelList.Add(MakeShareable(new FChannelListItem(MakeShareable(new FCustomChannelSetup(*Iter)))))
1851 Иначе
1853   Вызывает ObjectChannelList.Empty()
1855   Цикл — for(auto Iter = CollisionProfile->DefaultChannelResponses.CreateIterator(); Iter; ++Iter)
1858     Если (Iter->Channel >= MinCustomCollisionChannel && !Iter->bTraceType)
1860       Вызывает ObjectChannelList.Add(MakeShareable(new FChannelListItem(MakeShareable(new FCustomChannelSetup(*Iter)))))
```

<a id="sym-1026363"></a>

## FCollisionProfileDetails::RefreshProfileList

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1866 · function

```
void FCollisionProfileDetails::RefreshProfileList()
```

AST · строки 1866–1874

```
1868 Вызывает ProfileList.Empty()
1870 Цикл — for(auto Iter = CollisionProfile->Profiles.CreateIterator(); Iter; ++Iter)
1872   Вызывает ProfileList.Add(MakeShareable(new FProfileListItem(MakeShareable(new FCollisionResponseTemplate(*Iter)))))
```

<a id="sym-1026364"></a>

## FCollisionProfileDetails::HandleGenerateChannelWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1876 · function

```
TSharedRef<ITableRow> FCollisionProfileDetails::HandleGenerateChannelWidget(TSharedPtr<FChannelListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1876–1880

```
1878 Возвращает SNew(SChannelListItem, OwnerTable) .ChannelSetup(InItem->ChannelSetup)
```

<a id="sym-1026365"></a>

## FCollisionProfileDetails::HandleGenerateProfileWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1882 · function

```
TSharedRef<ITableRow> FCollisionProfileDetails::HandleGenerateProfileWidget(TSharedPtr<FProfileListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1882–1886

```
1884 Возвращает SNew(SProfileListItem, OwnerTable) .ProfileTemplate(InItem->ProfileTemplate)
```

<a id="sym-1026366"></a>

## FCollisionProfileDetails::RemoveChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1888 · function

```
void FCollisionProfileDetails::RemoveChannel(ECollisionChannel CollisionChannel) const
```

AST · строки 1888–1898

```
1890 Цикл — for(auto Iter = CollisionProfile->DefaultChannelResponses.CreateIterator(); Iter; ++Iter)
1892   Если (Iter->Channel == CollisionChannel)
1894     Вызывает CollisionProfile->DefaultChannelResponses.RemoveAt(Iter.GetIndex())
1895     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026367"></a>

## FCollisionProfileDetails::FindProfileIndexFromName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1900 · function

```
int32 FCollisionProfileDetails::FindProfileIndexFromName(FName Name) const
```

AST · строки 1900–1911

```
1902 Цикл — for(auto Iter = CollisionProfile->Profiles.CreateIterator(); Iter; ++Iter)
1904   Если (Iter->Name == Name)
1906     Возвращает Iter.GetIndex()
1910 Возвращает INDEX_NONE
```

<a id="sym-1026368"></a>

## FCollisionProfileDetails::FindFromChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1913 · function

```
FCustomChannelSetup * FCollisionProfileDetails::FindFromChannel(ECollisionChannel CollisionChannel) const
```

AST · строки 1913–1924

```
1915 Цикл — for(auto Iter = CollisionProfile->DefaultChannelResponses.CreateIterator(); Iter; ++Iter)
1917   Если (Iter->Channel == CollisionChannel)
1919     Возвращает &(*Iter)
1923 Возвращает NULL
```

<a id="sym-1026369"></a>

## FCollisionProfileDetails::FindAvailableChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1926 · function

```
ECollisionChannel FCollisionProfileDetails::FindAvailableChannel() const
```

AST · строки 1926–1941

```
1928 Если (CollisionProfile->DefaultChannelResponses.Num() < MaxNumCustomCollisionChannels)
1931   Цикл — for(int32 ChannelIndex = MinCustomCollisionChannel; ChannelIndex < MinCustomCollisionChannel + MaxNumCustomCollisionChannels; ++ChannelIndex)
1933     Если ( FindFromChannel((ECollisionChannel)ChannelIndex) == NULL)
1935       Возвращает (ECollisionChannel)ChannelIndex
1940 Возвращает ECC_MAX
```

<a id="sym-1026370"></a>

## FCollisionProfileDetails::IsValidChannelSetup

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1943 · function

```
bool FCollisionProfileDetails::IsValidChannelSetup(const FCustomChannelSetup * Channel) const
```

AST · строки 1943–1958

```
1945 Цикл — for(auto Iter = CollisionProfile->DefaultChannelResponses.CreateConstIterator(); Iter; ++Iter)
1947   Если (Iter->Channel != Channel->Channel)
1950     Если (Iter->Name == Channel->Name)
1952       Возвращает false
1957 Возвращает true
```

<a id="sym-1026371"></a>

## FCollisionProfileDetails::IsValidProfileSetup

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1960 · function

```
bool FCollisionProfileDetails::IsValidProfileSetup(const FCollisionResponseTemplate * Template,int32 ProfileIndex) const
```

AST · строки 1960–1975

```
1962 Цикл — for(auto Iter = CollisionProfile->Profiles.CreateConstIterator(); Iter; ++Iter)
1964   Если (ProfileIndex != Iter.GetIndex())
1967     Если (Iter->Name == Template->Name)
1969       Возвращает false
1974 Возвращает true
```

<a id="sym-1026372"></a>

## FCollisionProfileDetails::IsNewChannelAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1976 · function

```
bool FCollisionProfileDetails::IsNewChannelAvailable() const
```

AST · строки 1976–1979

```
1978 Возвращает (CollisionProfile && CollisionProfile->DefaultChannelResponses.Num() < MaxNumCustomCollisionChannels)
```

<a id="sym-1026373"></a>

## FCollisionProfileDetails::OnNewChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 1981 · function

```
FReply FCollisionProfileDetails::OnNewChannel(bool bTraceType)
```

AST · строки 1981–2023

```
1984 Объявляет — ECollisionChannel NewChannel = FindAvailableChannel();
1986 Если (ensure(NewChannel >= MinCustomCollisionChannel && NewChannel <= MaxCustomCollisionChannel))
1989   Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("CollisionProfileDetail_NewChannelTitle", "New Channel")) .ClientSize(FVector2f(CHANNEL_WINDOW_WIDTH, CHANNEL_WINDOW_HEIGHT)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized);
1996   Объявляет — TSharedPtr<SChannelEditDialog> ChannelEditor;
1997   Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ChannelEditor, SChannelEditDialog) .ChannelSetup(NULL) .CollisionChannel(NewChannel) .WidgetWindow(WidgetWindow) .bTraceType(bTraceType) .OnValidateChannel(this, &FCollisionProfileDetails::IsValidChannelSetup) ] )
2011   Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
2014   Если (ChannelEditor->bApplyChange && ensure(IsValidChannelSetup(&(ChannelEditor->ChannelSetup))))
2017     Вызывает CollisionProfile->DefaultChannelResponses.Add(ChannelEditor->ChannelSetup)
2018     Вызывает UpdateChannel(bTraceType)
2022 Возвращает FReply::Handled()
```

<a id="sym-1026374"></a>

## FCollisionProfileDetails::OnEditChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2025 · function

```
FReply FCollisionProfileDetails::OnEditChannel(bool bTraceType)
```

AST · строки 2025–2075

```
2027 Объявляет — TArray< TSharedPtr< FChannelListItem > > SelectedItems = (bTraceType)? TraceChannelListView->GetSelectedItems() : ObjectChannelListView->GetSelectedItems();
2029 Если (SelectedItems.Num() == 1)
2031   Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("CollisionProfileDetail_EditChannelTitle", "Edit Channel")) .ClientSize(FVector2f(CHANNEL_WINDOW_WIDTH, CHANNEL_WINDOW_HEIGHT)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized);
2038   Объявляет — TSharedPtr< FChannelListItem > SelectedItem = SelectedItems[0];
2039   Объявляет — TSharedPtr<SChannelEditDialog> ChannelEditor;
2040   Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ChannelEditor, SChannelEditDialog) .ChannelSetup(SelectedItem->ChannelSetup.Get()) .WidgetWindow(WidgetWindow) .OnValidateChannel(this, &FCollisionProfileDetails::IsValidChannelSetup) ] )
2052   Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
2055   Если (ChannelEditor->bApplyChange && ensure(IsValidChannelSetup(&(ChannelEditor->ChannelSetup))))
2058     Объявляет — FCustomChannelSetup * Item = FindFromChannel(ChannelEditor->ChannelSetup.Channel);
2059     Если (Item)
2062       Если (Item->Name != ChannelEditor->ChannelSetup.Name)
2064         Вызывает CollisionProfile->AddChannelRedirect(Item->Name, ChannelEditor->ChannelSetup.Name)
2067       Записывает в *Item значение ChannelEditor->ChannelSetup
2069       Вызывает UpdateChannel(Item->bTraceType)
2074 Возвращает FReply::Handled()
```

<a id="sym-1026375"></a>

## FCollisionProfileDetails::IsAnyChannelSelected

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2077 · function

```
bool FCollisionProfileDetails::IsAnyChannelSelected(bool bTraceType) const
```

AST · строки 2077–2080

```
2079 Возвращает (bTraceType)? TraceChannelListView->GetNumItemsSelected() > 0: ObjectChannelListView->GetNumItemsSelected() > 0
```

<a id="sym-1026376"></a>

## FCollisionProfileDetails::OnDeleteChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2082 · function

```
FReply FCollisionProfileDetails::OnDeleteChannel(bool bInTraceType)
```

AST · строки 2082–2097

```
2084 Объявляет — TArray< TSharedPtr< FChannelListItem > > SelectedItems = (bInTraceType) ? TraceChannelListView->GetSelectedItems() : ObjectChannelListView->GetSelectedItems();
2086 Если (SelectedItems.Num() == 1)
2088   Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("FCollisionProfileDetails_DeleteChannel", "If you delete this channel, all the objects that use this channel will be set to default. \nWould you like to continue?")) == EAppReturnType::Yes)
2090     Объявляет — TSharedPtr< FChannelListItem > SelectedItem = SelectedItems[0];
2091     Объявляет — bool bTraceType = SelectedItem->ChannelSetup->bTraceType;
2092     Вызывает RemoveChannel(SelectedItem->ChannelSetup->Channel)
2093     Вызывает UpdateChannel(bTraceType)
2096 Возвращает FReply::Handled()
```

<a id="sym-1026377"></a>

## FCollisionProfileDetails::OnNewProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2099 · function

```
FReply FCollisionProfileDetails::OnNewProfile()
```

AST · строки 2099–2137

```
2102 Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("CollisionProfileDetail_NewProfileTitle", "New Profile")) .ClientSize(FVector2f(PROFILE_WINDOW_WIDTH, PROFILE_WINDOW_HEIGHT)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized);
2109 Объявляет — TSharedPtr<SProfileEditDialog> ProfileEditor;
2110 Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ProfileEditor, SProfileEditDialog) .ProfileTemplate(NULL) .CollisionProfile(CollisionProfile) .ProfileIndex(INDEX_NONE) .WidgetWindow(WidgetWindow) .ObjectTypeMapping(CollisionProfile->ObjectTypeMapping) .OnValidateProfile(this, &FCollisionProfileDetails::IsValidProfileSetup) ] )
2125 Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
2128 Если (ProfileEditor->bApplyChange && ensure(IsValidProfileSetup(&(ProfileEditor->ProfileTemplate), ProfileEditor->ProfileIndex)))
2131   Вызывает CollisionProfile->SaveCustomResponses(ProfileEditor->ProfileTemplate)
2132   Вызывает CollisionProfile->Profiles.Add(ProfileEditor->ProfileTemplate)
2133   Вызывает UpdateProfile()
2136 Возвращает FReply::Handled()
```

<a id="sym-1026378"></a>

## FCollisionProfileDetails::OnEditProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2139 · function

```
FReply FCollisionProfileDetails::OnEditProfile()
```

AST · строки 2139–2193

```
2141 Объявляет — TArray< TSharedPtr< FProfileListItem > > SelectedItems = ProfileListView->GetSelectedItems();
2143 Если (SelectedItems.Num() == 1)
2146   Объявляет — TSharedPtr< FProfileListItem > SelectedItem = SelectedItems[0];
2147   Объявляет — int32 ProfileIndex = FindProfileIndexFromName(SelectedItem->ProfileTemplate->Name);
2149   Если (ProfileIndex != INDEX_NONE)
2152     Объявляет — TSharedRef<SWindow> WidgetWindow = SNew(SWindow) .Title(LOCTEXT("CollisionProfileDetail_EditProfileTitle", "Edit Profile")) .ClientSize(FVector2f(PROFILE_WINDOW_WIDTH, PROFILE_WINDOW_HEIGHT)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::UserSized);
2160     Объявляет — TSharedPtr<SProfileEditDialog> ProfileEditor;
2161     Вызывает WidgetWindow->SetContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ProfileEditor, SProfileEditDialog) .ProfileTemplate(&CollisionProfile->Profiles[ProfileIndex]) .CollisionProfile(CollisionProfile) .ProfileIndex(ProfileIndex) .WidgetWindow(WidgetWindow) .ObjectTypeMapping(CollisionProfile->ObjectTypeMapping) .OnValidateProfile(this, &FCollisionProfileDetails::IsValidProfileSetup) ] )
2176     Вызывает GEditor->EditorAddModalWindow(WidgetWindow)
2179     Если (ProfileEditor->bApplyChange && ensure(IsValidProfileSetup(&(ProfileEditor->ProfileTemplate), ProfileIndex)))
2182       Вызывает CommitProfileChange(ProfileIndex, ProfileEditor->ProfileTemplate)
2183       Вызывает UpdateProfile()
2186   Иначе
2192 Возвращает FReply::Handled()
```

<a id="sym-1026379"></a>

## FCollisionProfileDetails::OnDeleteProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2195 · function

```
FReply FCollisionProfileDetails::OnDeleteProfile()
```

AST · строки 2195–2213

```
2197 Объявляет — TArray< TSharedPtr< FProfileListItem > > SelectedItems = ProfileListView->GetSelectedItems();
2199 Если (SelectedItems.Num() == 1)
2201   Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("FCollisionProfileDetails_DeletePreset", "If you delete this preset, all the objects that use this preset will be set to default. \nWould you like to continue?")) == EAppReturnType::Yes)
2203     Объявляет — TSharedPtr< FProfileListItem > SelectedItem = SelectedItems[0];
2204     Объявляет — int32 ProfileIndex = FindProfileIndexFromName(SelectedItem->ProfileTemplate->Name);
2205     Если (ProfileIndex != INDEX_NONE)
2207       Вызывает CollisionProfile->Profiles.RemoveAt(ProfileIndex)
2208       Вызывает UpdateProfile()
2212 Возвращает FReply::Handled()
```

<a id="sym-1026380"></a>

## FCollisionProfileDetails::IsAnyProfileSelected

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2215 · function

```
bool FCollisionProfileDetails::IsAnyProfileSelected() const
```

AST · строки 2215–2218

```
2217 Возвращает ProfileListView->GetNumItemsSelected() > 0
```

<a id="sym-1026381"></a>

## FCollisionProfileDetails::OnObjectChannelListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2221 · function

```
void FCollisionProfileDetails::OnObjectChannelListItemDoubleClicked(TSharedPtr<FChannelListItem>)
```

Передаёт управление OnEditChannel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2221–2224

```
2223 Вызывает OnEditChannel(false)
```

<a id="sym-1026382"></a>

## FCollisionProfileDetails::OnTraceChannelListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2226 · function

```
void FCollisionProfileDetails::OnTraceChannelListItemDoubleClicked(TSharedPtr<FChannelListItem>)
```

Передаёт управление OnEditChannel с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 2226–2229

```
2228 Вызывает OnEditChannel(true)
```

<a id="sym-1026383"></a>

## FCollisionProfileDetails::OnProfileListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2231 · function

```
void FCollisionProfileDetails::OnProfileListItemDoubleClicked(TSharedPtr<FProfileListItem>)
```

Передаёт управление OnEditProfile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2231–2234

```
2233 Вызывает OnEditProfile()
```

<a id="sym-1026384"></a>

## FCollisionProfileDetails::FCollisionProfileData::Save

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.cpp, строка 2240 · function

```
void FCollisionProfileDetails::FCollisionProfileData::Save(UCollisionProfile * Profile)
```

Границы Ctags · строки 2240–2245

```
2242 Записывает в Profiles значение Profile->Profiles
2243 Записывает в DefaultChannelResponses значение Profile->DefaultChannelResponses
2244 Записывает в EditProfiles значение Profile->EditProfiles
```

<a id="sym-1026385"></a>

## FChannelListItem::FChannelListItem

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 39 · function

```
FChannelListItem::FChannelListItem(TSharedPtr<FCustomChannelSetup> InChannelSetup)
```

AST · строки 39–41

```
40 Инициализирует — : ChannelSetup(InChannelSetup)
41 Пустое тело функции.
```

<a id="sym-1026386"></a>

## SChannelListItem::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 54 · function

```
SChannelListItem::SLATE_BEGIN_ARGS(SChannelListItem)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1026387"></a>

## SChannelListItem::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 67 · prototype

```
void SChannelListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026347)

Комментарий исходника

```
Constructs the application.

@param InArgs - The Slate argument list.
```

<a id="sym-1026388"></a>

## SChannelListItem::GenerateWidgetForColumn

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 68 · prototype

```
TSharedRef<SWidget> SChannelListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026349)

<a id="sym-1026389"></a>

## SChannelListItem::GetDefaultResponse

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 72 · prototype

```
FText SChannelListItem::GetDefaultResponse() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026348)

<a id="sym-1026390"></a>

## FProfileListItem::FProfileListItem

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 86 · function

```
FProfileListItem::FProfileListItem(TSharedPtr<FCollisionResponseTemplate> InProfileTemplate)
```

AST · строки 86–88

```
87 Инициализирует — : ProfileTemplate(InProfileTemplate)
88 Пустое тело функции.
```

<a id="sym-1026391"></a>

## SProfileListItem::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 101 · function

```
SProfileListItem::SLATE_BEGIN_ARGS(SProfileListItem)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1026392"></a>

## SProfileListItem::Construct

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 114 · prototype

```
void SProfileListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026350)

Комментарий исходника

```
Constructs the application.

@param InArgs - The Slate argument list.
```

<a id="sym-1026393"></a>

## SProfileListItem::GenerateWidgetForColumn

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 115 · prototype

```
TSharedRef<SWidget> SProfileListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026353)

<a id="sym-1026394"></a>

## SProfileListItem::GetObjectType

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 119 · prototype

```
FText SProfileListItem::GetObjectType() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026351)

<a id="sym-1026395"></a>

## SProfileListItem::GetCollsionEnabled

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 120 · prototype

```
FText SProfileListItem::GetCollsionEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026352)

<a id="sym-1026396"></a>

## FCollisionProfileDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 131 · prototype

```
TSharedRef<IDetailCustomization> FCollisionProfileDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026354)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1026397"></a>

## FCollisionProfileDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 134 · prototype

```
void FCollisionProfileDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026355)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026398"></a>

## FCollisionProfileDetails::HandleGenerateChannelWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 144 · prototype

```
TSharedRef<ITableRow> FCollisionProfileDetails::HandleGenerateChannelWidget(TSharedPtr<FChannelListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026364)

Комментарий исходника

```
Generates a widget for a channel item.
@param InItem - the ChannelListItem
@param OwnerTable - the owning table
@return The table row widget
```

<a id="sym-1026399"></a>

## FCollisionProfileDetails::HandleGenerateProfileWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 146 · prototype

```
TSharedRef<ITableRow> FCollisionProfileDetails::HandleGenerateProfileWidget(TSharedPtr<FProfileListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026365)

<a id="sym-1026400"></a>

## FCollisionProfileDetails::OnNewChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 149 · prototype

```
FReply FCollisionProfileDetails::OnNewChannel(bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026373)

Комментарий исходника

```
button handlers
```

<a id="sym-1026401"></a>

## FCollisionProfileDetails::IsNewChannelAvailable

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 150 · prototype

```
bool FCollisionProfileDetails::IsNewChannelAvailable() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026372)

<a id="sym-1026402"></a>

## FCollisionProfileDetails::OnEditChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 151 · prototype

```
FReply FCollisionProfileDetails::OnEditChannel(bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026374)

<a id="sym-1026403"></a>

## FCollisionProfileDetails::IsAnyChannelSelected

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 152 · prototype

```
bool FCollisionProfileDetails::IsAnyChannelSelected(bool bTraceType) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026375)

<a id="sym-1026404"></a>

## FCollisionProfileDetails::OnDeleteChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 153 · prototype

```
FReply FCollisionProfileDetails::OnDeleteChannel(bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026376)

<a id="sym-1026405"></a>

## FCollisionProfileDetails::IsValidChannelSetup

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 154 · prototype

```
bool FCollisionProfileDetails::IsValidChannelSetup(const FCustomChannelSetup * Channel) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026370)

<a id="sym-1026406"></a>

## FCollisionProfileDetails::OnNewProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 156 · prototype

```
FReply FCollisionProfileDetails::OnNewProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026377)

<a id="sym-1026407"></a>

## FCollisionProfileDetails::OnEditProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 157 · prototype

```
FReply FCollisionProfileDetails::OnEditProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026378)

<a id="sym-1026408"></a>

## FCollisionProfileDetails::OnDeleteProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 158 · prototype

```
FReply FCollisionProfileDetails::OnDeleteProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026379)

<a id="sym-1026409"></a>

## FCollisionProfileDetails::IsAnyProfileSelected

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 159 · prototype

```
bool FCollisionProfileDetails::IsAnyProfileSelected() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026380)

<a id="sym-1026410"></a>

## FCollisionProfileDetails::IsValidProfileSetup

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 160 · prototype

```
bool FCollisionProfileDetails::IsValidProfileSetup(const FCollisionResponseTemplate * Template,int32 ProfileIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026371)

<a id="sym-1026411"></a>

## FCollisionProfileDetails::FindAvailableChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 175 · prototype

```
ECollisionChannel FCollisionProfileDetails::FindAvailableChannel() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026369)

Комментарий исходника

```
functions
```

<a id="sym-1026412"></a>

## FCollisionProfileDetails::UpdateChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 176 · prototype

```
void FCollisionProfileDetails::UpdateChannel(bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026360)

<a id="sym-1026413"></a>

## FCollisionProfileDetails::UpdateProfile

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 177 · prototype

```
void FCollisionProfileDetails::UpdateProfile()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026361)

<a id="sym-1026414"></a>

## FCollisionProfileDetails::CommitProfileChange

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 178 · prototype

```
void FCollisionProfileDetails::CommitProfileChange(int32 ProfileIndex,FCollisionResponseTemplate & NewProfile)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026356)

<a id="sym-1026415"></a>

## FCollisionProfileDetails::RefreshChannelList

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 179 · prototype

```
void FCollisionProfileDetails::RefreshChannelList(bool bTraceType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026362)

<a id="sym-1026416"></a>

## FCollisionProfileDetails::RefreshProfileList

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 180 · prototype

```
void FCollisionProfileDetails::RefreshProfileList()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026363)

<a id="sym-1026417"></a>

## FCollisionProfileDetails::FindFromChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 181 · prototype

```
FCustomChannelSetup * FCollisionProfileDetails::FindFromChannel(ECollisionChannel CollisionChannel) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026368)

<a id="sym-1026418"></a>

## FCollisionProfileDetails::RemoveChannel

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 182 · prototype

```
void FCollisionProfileDetails::RemoveChannel(ECollisionChannel CollisionChannel) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026366)

<a id="sym-1026419"></a>

## FCollisionProfileDetails::FindProfileIndexFromName

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 184 · prototype

```
int32 FCollisionProfileDetails::FindProfileIndexFromName(FName Name) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026367)

<a id="sym-1026420"></a>

## FCollisionProfileDetails::OnObjectChannelListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 186 · prototype

```
void FCollisionProfileDetails::OnObjectChannelListItemDoubleClicked(TSharedPtr<FChannelListItem>)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026381)

<a id="sym-1026421"></a>

## FCollisionProfileDetails::OnTraceChannelListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 187 · prototype

```
void FCollisionProfileDetails::OnTraceChannelListItemDoubleClicked(TSharedPtr<FChannelListItem>)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026382)

<a id="sym-1026422"></a>

## FCollisionProfileDetails::OnProfileListItemDoubleClicked

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 188 · prototype

```
void FCollisionProfileDetails::OnProfileListItemDoubleClicked(TSharedPtr<FProfileListItem>)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026383)

<a id="sym-1026423"></a>

## FCollisionProfileDetails::FCollisionProfileData::Save

Source/Editor/DetailCustomizations/Private/CollisionProfileDetails.h, строка 198 · prototype

```
void FCollisionProfileDetails::FCollisionProfileData::Save(UCollisionProfile * Profile)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026384)

<a id="sym-1026424"></a>

## FCollisionProfileNameCustomization::FCollisionProfileNameCustomization

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 29 · function

```
FCollisionProfileNameCustomization::FCollisionProfileNameCustomization()
```

Передаёт управление UCollisionProfile::GetProfileNames с аргументами NameList. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает UCollisionProfile::GetProfileNames(NameList)
```

<a id="sym-1026425"></a>

## FCollisionProfileNameCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 35 · function

```
TSharedRef<IPropertyTypeCustomization> FCollisionProfileNameCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCollisionProfileNameCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable(new FCollisionProfileNameCustomization)
```

<a id="sym-1026426"></a>

## FCollisionProfileNameCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 41 · function

```
void FCollisionProfileNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1026427"></a>

## FCollisionProfileNameCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 46 · function

```
void FCollisionProfileNameCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 46–95

```
48 Записывает в NameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCollisionProfileName, Name))
49 Вызывает check(NameHandle.IsValid())
51 Объявляет — TSharedPtr<FName> InitialSelectedName = GetSelectedName();
52 Если (InitialSelectedName.IsValid())
54   Вызывает SetPropertyWithName(*InitialSelectedName.Get())
57 Объявляет — IDetailGroup& CollisionGroup = StructBuilder.AddGroup(TEXT("Collision"), LOCTEXT("CollisionPresetName", "Collision Preset"));
58 Операция — CollisionGroup.HeaderRow() .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(NameComboBox, SComboBox<TSharedPtr<FName>>) .OptionsSource(&NameList) .OnGenerateWidget(this, &FCollisionProfileNameCustomization::OnGenerateWidget) .OnSelectionChanged(this, &FCollisionProfileNameCustomization::OnSelectionChanged, &CollisionGroup) .OnComboBoxOpening(this, &FCollisionProfileNameCustomization::OnComboBoxOpening) .InitiallySelectedItem(InitialSelectedName) .IsEnabled(StructPropertyHandle->IsEditable()) .ContentPadding(FMargin(2.0f, 2.0f)) .Content() [ SNew(STextBlock) .Text(this, &FCollisionProfileNameCustomization::GetProfileComboBoxContent) .Margin(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FCollisionProfileNameCustomization::GetProfileComboBoxToolTip) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-1026428"></a>

## FCollisionProfileNameCustomization::OnGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 98 · function

```
TSharedRef<SWidget> FCollisionProfileNameCustomization::OnGenerateWidget(TSharedPtr<FName> InItem)
```

AST · строки 98–104

```
100 Возвращает SNew(STextBlock) .Text(FText::FromName(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1026429"></a>

## FCollisionProfileNameCustomization::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 107 · function

```
void FCollisionProfileNameCustomization::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo,IDetailGroup * CollisionGroup)
```

AST · строки 107–113

```
109 Если (NameItem.IsValid())
111   Вызывает SetPropertyWithName(*NameItem)
```

<a id="sym-1026430"></a>

## FCollisionProfileNameCustomization::OnComboBoxOpening

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 116 · function

```
void FCollisionProfileNameCustomization::OnComboBoxOpening()
```

AST · строки 116–124

```
118 Объявляет — TSharedPtr<FName> SelectedName = GetSelectedName();
119 Если (SelectedName.IsValid())
121   Вызывает check(NameComboBox.IsValid())
122   Вызывает NameComboBox->SetSelectedItem(SelectedName)
```

<a id="sym-1026431"></a>

## FCollisionProfileNameCustomization::GetSelectedName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 127 · function

```
TSharedPtr<FName> FCollisionProfileNameCustomization::GetSelectedName() const
```

AST · строки 127–147

```
129 Объявляет — int32 NameCount = NameList.Num();
130 Если (NameCount <= 0)
132   Возвращает NULL
135 Объявляет — FName Name;
136 Вызывает GetPropertyAsName(Name)
138 Цикл — for (int32 NameIndex = 0; NameIndex < NameCount; ++NameIndex)
140   Если (Name == *NameList[NameIndex].Get())
142     Возвращает NameList[NameIndex]
146 Возвращает NameList[0]
```

<a id="sym-1026432"></a>

## FCollisionProfileNameCustomization::SetPropertyWithName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 150 · function

```
void FCollisionProfileNameCustomization::SetPropertyWithName(const FName & Name)
```

AST · строки 150–161

```
152 Вызывает check(NameHandle.IsValid())
154 Объявляет — FName OldName;
155 Вызывает NameHandle->GetValue(OldName)
157 Если (OldName != Name)
159   Вызывает NameHandle->SetValue(Name)
```

<a id="sym-1026433"></a>

## FCollisionProfileNameCustomization::GetPropertyAsName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 164 · function

```
void FCollisionProfileNameCustomization::GetPropertyAsName(FName & OutName) const
```

AST · строки 164–177

```
166 Вызывает check(NameHandle.IsValid())
167 Вызывает NameHandle->GetValue(OutName)
169 Объявляет — UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
170 Вызывает check(CollisionProfile)
172 Объявляет — const FName* RedirectName = CollisionProfile->LookForProfileRedirect(OutName);
173 Если (RedirectName)
175   Записывает в OutName значение *RedirectName
```

<a id="sym-1026434"></a>

## FCollisionProfileNameCustomization::GetProfileComboBoxContent

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 180 · function

```
FText FCollisionProfileNameCustomization::GetProfileComboBoxContent() const
```

AST · строки 180–189

```
182 Объявляет — TSharedPtr<FName> SelectedName = GetSelectedName();
183 Если (SelectedName.IsValid())
185   Возвращает FText::FromName(*SelectedName)
188 Возвращает LOCTEXT("Invalid", "Invalid")
```

<a id="sym-1026435"></a>

## FCollisionProfileNameCustomization::GetProfileComboBoxToolTip

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.cpp, строка 192 · function

```
FText FCollisionProfileNameCustomization::GetProfileComboBoxToolTip() const
```

AST · строки 192–207

```
194 Объявляет — UCollisionProfile* CollisionProfile = UCollisionProfile::Get();
195 Вызывает check(CollisionProfile)
197 Объявляет — FName ProfileName;
198 Вызывает GetPropertyAsName(ProfileName)
200 Объявляет — FCollisionResponseTemplate ProfileTemplate;
201 Если (CollisionProfile->GetProfileTemplate(ProfileName, ProfileTemplate))
203   Возвращает FText::FromString(ProfileTemplate.HelpMessage)
206 Возвращает LOCTEXT("Invalid", "Invalid")
```

<a id="sym-1026436"></a>

## FCollisionProfileNameCustomization::FCollisionProfileNameCustomization

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 33 · prototype

```
FCollisionProfileNameCustomization::FCollisionProfileNameCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026424)

<a id="sym-1026437"></a>

## FCollisionProfileNameCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 35 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCollisionProfileNameCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026425)

<a id="sym-1026438"></a>

## FCollisionProfileNameCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 38 · prototype

```
void FCollisionProfileNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026426)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026439"></a>

## FCollisionProfileNameCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 39 · prototype

```
void FCollisionProfileNameCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026427)

<a id="sym-1026440"></a>

## FCollisionProfileNameCustomization::OnGenerateWidget

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 43 · prototype

```
TSharedRef<SWidget> FCollisionProfileNameCustomization::OnGenerateWidget(TSharedPtr<FName> InItem)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026428)

<a id="sym-1026441"></a>

## FCollisionProfileNameCustomization::OnSelectionChanged

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 45 · prototype

```
void FCollisionProfileNameCustomization::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo,IDetailGroup * CollisionGroup)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026429)

<a id="sym-1026442"></a>

## FCollisionProfileNameCustomization::OnComboBoxOpening

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 46 · prototype

```
void FCollisionProfileNameCustomization::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026430)

<a id="sym-1026443"></a>

## FCollisionProfileNameCustomization::GetSelectedName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 48 · prototype

```
TSharedPtr<FName> FCollisionProfileNameCustomization::GetSelectedName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026431)

<a id="sym-1026444"></a>

## FCollisionProfileNameCustomization::SetPropertyWithName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 50 · prototype

```
void FCollisionProfileNameCustomization::SetPropertyWithName(const FName & Name)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026432)

<a id="sym-1026445"></a>

## FCollisionProfileNameCustomization::GetPropertyAsName

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 51 · prototype

```
void FCollisionProfileNameCustomization::GetPropertyAsName(FName & OutName) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026433)

<a id="sym-1026446"></a>

## FCollisionProfileNameCustomization::GetProfileComboBoxContent

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 53 · prototype

```
FText FCollisionProfileNameCustomization::GetProfileComboBoxContent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026434)

<a id="sym-1026447"></a>

## FCollisionProfileNameCustomization::GetProfileComboBoxToolTip

Source/Editor/DetailCustomizations/Private/CollisionProfileNameCustomization.h, строка 54 · prototype

```
FText FCollisionProfileNameCustomization::GetProfileComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026435)

<a id="sym-1026448"></a>

## FColorGradingSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.cpp, строка 11 · function

```
void FColorGradingSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 11–26

```
14 Объявляет — const bool bShowInners = PropertyHandle->HasMetaData("ShowOnlyInnerProperties");
15 Если (!bShowInners)
17   Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1026449"></a>

## FColorGradingSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.cpp, строка 28 · function

```
void FColorGradingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–64

```
30 Объявляет — TMap<FName, FString> PropertyGroupMap;
31 Объявляет — TSet<FString> GroupSet;
33 Вызывает GetPropertyGroups(PropertyHandle, PropertyGroupMap, GroupSet)
35 Объявляет — uint32 NumChildProperties;
36 Вызывает PropertyHandle->GetNumChildren(NumChildProperties)
37 Цикл — for (uint32 Index = 0; Index < NumChildProperties; ++Index)
39   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
40   Если (!ChildHandle.IsValid() || !ChildHandle->IsValidHandle() || ChildHandle->IsCustomized())
42     Переходит к следующей итерации — continue;
45   Объявляет — FProperty* ChildProperty = ChildHandle->GetProperty();
47   Если (PropertyGroupMap.Contains(ChildProperty->GetFName()))
50     Объявляет — FString GroupName = PropertyGroupMap[ChildProperty->GetFName()];
51     Объявляет — IDetailGroup& Group = GetOrAddGroup(ChildBuilder, *GroupName, FText::FromString(GroupName));
52     Вызывает Group.AddPropertyRow(ChildHandle.ToSharedRef())
54   Иначе
54     Если (GroupSet.Contains(ChildHandle->GetPropertyDisplayName().ToString()))
57       Вызывает AddPropertyChildrenExplicitly(ChildHandle.ToSharedRef(), ChildBuilder)
59     Иначе
61       Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-1026450"></a>

## FColorGradingSettingsCustomization::GetPropertyGroups

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.cpp, строка 66 · function

```
void FColorGradingSettingsCustomization::GetPropertyGroups(TSharedRef<IPropertyHandle> PropertyHandle,TMap<FName,FString> & OutPropertyGroupMap,TSet<FString> & OutGroupSet)
```

AST · строки 66–100

```
68 Объявляет — uint32 NumChildProperties;
69 Вызывает PropertyHandle->GetNumChildren(NumChildProperties)
70 Цикл — for (uint32 Index = 0; Index < NumChildProperties; ++Index)
72   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
73   Если (!ChildHandle.IsValid() || !ChildHandle->IsValidHandle())
75     Переходит к следующей итерации — continue;
78   Объявляет — FProperty* ChildProperty = ChildHandle->GetProperty();
79   Объявляет — FName ChildCategoryFName = FObjectEditorUtils::GetCategoryFName(ChildProperty);
80   Объявляет — FString ChildCategoryStr = ChildCategoryFName.ToString();
82   Если (!ChildCategoryStr.Contains(TEXT("|")))
84     Переходит к следующей итерации — continue;
87   Объявляет — TArray<FString> ParsedCategories;
88   Вызывает ChildCategoryStr.ParseIntoArray(ParsedCategories, TEXT("|"))
90   Если (ParsedCategories.Num() < 2)
92     Переходит к следующей итерации — continue;
96   Объявляет — FString Group = ParsedCategories.Last();
97   Вызывает OutPropertyGroupMap.Add(ChildProperty->GetFName(), Group)
98   Вызывает OutGroupSet.Add(Group)
```

<a id="sym-1026451"></a>

## FColorGradingSettingsCustomization::AddPropertyChildrenExplicitly

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.cpp, строка 102 · function

```
void FColorGradingSettingsCustomization::AddPropertyChildrenExplicitly(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 102–116

```
104 Объявляет — IDetailGroup& PropertyGroup = GetOrAddGroup(ChildBuilder, PropertyHandle->GetProperty()->GetFName(), PropertyHandle->GetPropertyDisplayName());
106 Объявляет — uint32 NumChildren = 0;
107 Вызывает PropertyHandle->GetNumChildren(NumChildren)
108 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
110   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex);
111   Если (ChildHandle && ChildHandle->IsValidHandle())
113     Вызывает PropertyGroup.AddPropertyRow(ChildHandle.ToSharedRef())
```

<a id="sym-1026452"></a>

## FColorGradingSettingsCustomization::GetOrAddGroup

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.cpp, строка 118 · function

```
IDetailGroup & FColorGradingSettingsCustomization::GetOrAddGroup(IDetailChildrenBuilder & ChildBuilder,const FName & GroupName,const FText & GroupDisplayName)
```

Границы Ctags · строки 118–127

```
120 Объявляет — IDetailGroup* ExistingGroup = ChildBuilder.GetGroup(GroupName);
121 Если (!ExistingGroup)
123   Записывает в ExistingGroup значение &ChildBuilder.AddGroup(GroupName, GroupDisplayName)
126 Возвращает *ExistingGroup
```

<a id="sym-1026453"></a>

## FColorGradingSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FColorGradingSettingsCustomization::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FColorGradingSettingsCustomization())
```

<a id="sym-1026454"></a>

## FColorGradingSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 22 · prototype

```
void FColorGradingSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026448)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026455"></a>

## FColorGradingSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 23 · prototype

```
void FColorGradingSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026449)

<a id="sym-1026456"></a>

## FColorGradingSettingsCustomization::GetPropertyGroups

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 32 · prototype

```
void FColorGradingSettingsCustomization::GetPropertyGroups(TSharedRef<IPropertyHandle> PropertyHandle,TMap<FName,FString> & OutPropertyGroupMap,TSet<FString> & OutGroupSet)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026450)

Комментарий исходника

```
Iterates the property's children and finds all child properties that have a subcategory and need a group made for them
@param PropertyHandle The property handle being customized
@param OutPropertyGroupMap A map of properties and the group they want to be in
@param OutGroupSet The set of all groups that need to be explicitly added
```

<a id="sym-1026457"></a>

## FColorGradingSettingsCustomization::AddPropertyChildrenExplicitly

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 41 · prototype

```
void FColorGradingSettingsCustomization::AddPropertyChildrenExplicitly(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026451)

Комментарий исходника

```
Adds the specified property's children explicitly to the details panel under a custom group that matches the property's name.
Used in case a group is needed to embed additional properties that don't live in the specified property

@param PropertyHandle The property handle whose children are added explicitly
@param ChildBuilder The detail children builder
```

<a id="sym-1026458"></a>

## FColorGradingSettingsCustomization::GetOrAddGroup

Source/Editor/DetailCustomizations/Private/ColorGradingSettingsCustomization.h, строка 44 · prototype

```
IDetailGroup & FColorGradingSettingsCustomization::GetOrAddGroup(IDetailChildrenBuilder & ChildBuilder,const FName & GroupName,const FText & GroupDisplayName)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026452)

Комментарий исходника

```
Gets an existing group, or adds one if not found
```

<a id="sym-1026459"></a>

## __anona173b0eb0111::ClampValueFromMetaData

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 57 · function

```
FVector4 __anona173b0eb0111::ClampValueFromMetaData(FVector4 InValue,FProperty * InProperty)
```

AST · строки 57–90

```
59 Объявляет — FVector4 RetVal = InValue;
60 Если (InProperty)
63   Объявляет — const FString& MinString = InProperty->GetMetaData(TEXT("ClampMin"));
64   Если (MinString.Len())
66     Вызывает checkSlow(MinString.IsNumeric())
67     Объявляет — double MinValue;
68     Вызывает TTypeFromString<double>::FromString(MinValue, *MinString)
69     Цикл — for (int Index = 0; Index < 4; Index++)
71       Записывает в RetVal[Index] значение FMath::Max<double>(MinValue, RetVal[Index])
75   Объявляет — const FString& MaxString = InProperty->GetMetaData(TEXT("ClampMax"));
76   Если (MaxString.Len())
78     Вызывает checkSlow(MaxString.IsNumeric())
79     Объявляет — double MaxValue;
80     Вызывает TTypeFromString<double>::FromString(MaxValue, *MaxString)
82     Цикл — for (int Index = 0; Index < 4; Index++)
84       Записывает в RetVal[Index] значение FMath::Min<double>(MaxValue, RetVal[Index])
89 Возвращает RetVal
```

<a id="sym-1026460"></a>

## FColorGradingVectorCustomizationBase::FColorGradingVectorCustomizationBase

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 93 · function

```
FColorGradingVectorCustomizationBase::FColorGradingVectorCustomizationBase(const FTrackedVector4PropertyHandle & InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray)
```

AST · строки 93–105

```
94 Инициализирует — : ColorGradingPropertyHandle(InColorGradingPropertyHandle) , SortedChildArray(InSortedChildArray) , IsRGBMode(true) , bIsUsingSlider(false)
99 Если (ColorGradingPropertyHandle.IsValidHandle())
101   Объявляет — FVector4 VectorValue;
102   Вызывает ColorGradingPropertyHandle.GetValue(VectorValue)
103   Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(VectorValue.X), static_cast<float>(VectorValue.Y), static_cast<float>(VectorValue.Z)).LinearRGBToHSV()
```

<a id="sym-1026461"></a>

## FColorGradingVectorCustomizationBase::GetColorGradingMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 107 · function

```
UE::ColorGrading::EColorGradingModes FColorGradingVectorCustomizationBase::GetColorGradingMode() const
```

AST · строки 107–143

```
109 Объявляет — UE::ColorGrading::EColorGradingModes ColorGradingMode = UE::ColorGrading::EColorGradingModes::Invalid;
111 Если (ColorGradingPropertyHandle.IsValidHandle())
114   Объявляет — FProperty* Property = ColorGradingPropertyHandle.GetHandle()->GetProperty();
115   Объявляет — const FString& ColorGradingModeString = Property->GetMetaData(TEXT("ColorGradingMode"));
117   Если (ColorGradingModeString.Len() > 0)
119     Если (ColorGradingModeString.Compare(TEXT("saturation")) == 0)
121       Записывает в ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Saturation
123     Иначе
123       Если (ColorGradingModeString.Compare(TEXT("contrast")) == 0)
125         Записывает в ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Contrast
127       Иначе
127         Если (ColorGradingModeString.Compare(TEXT("gamma")) == 0)
129           Записывает в ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Gamma
131         Иначе
131           Если (ColorGradingModeString.Compare(TEXT("gain")) == 0)
133             Записывает в ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Gain
135           Иначе
135             Если (ColorGradingModeString.Compare(TEXT("offset")) == 0)
137               Записывает в ColorGradingMode значение UE::ColorGrading::EColorGradingModes::Offset
142 Возвращает ColorGradingMode
```

<a id="sym-1026462"></a>

## FColorGradingVectorCustomizationBase::IsInRGBMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 145 · function

```
bool FColorGradingVectorCustomizationBase::IsInRGBMode() const
```

AST · строки 145–148

```
147 Возвращает IsRGBMode
```

<a id="sym-1026463"></a>

## FColorGradingVectorCustomizationBase::OnGetMaxSliderValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 150 · function

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMaxSliderValue(TOptional<float> DefaultMaxSliderValue,int32 ColorIndex) const
```

AST · строки 150–162

```
152 Если (ColorIndex == 0 && !IsRGBMode)
154   Возвращает 359.0f
156 Иначе
156   Если (ColorIndex == 1 && !IsRGBMode)
158     Возвращает 1.0f
161 Возвращает SpinBoxMinMaxSliderValues.CurrentMaxSliderValue.IsSet() ? SpinBoxMinMaxSliderValues.CurrentMaxSliderValue : DefaultMaxSliderValue
```

<a id="sym-1026464"></a>

## FColorGradingVectorCustomizationBase::OnGetMinSliderValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 164 · function

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMinSliderValue(TOptional<float> DefaultMinSliderValue,int32 ColorIndex) const
```

AST · строки 164–172

```
166 Если (!IsRGBMode)
168   Возвращает 0.0f
171 Возвращает SpinBoxMinMaxSliderValues.CurrentMinSliderValue.IsSet() ? SpinBoxMinMaxSliderValues.CurrentMinSliderValue : DefaultMinSliderValue
```

<a id="sym-1026465"></a>

## FColorGradingVectorCustomizationBase::OnGetSliderDeltaValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 174 · function

```
float FColorGradingVectorCustomizationBase::OnGetSliderDeltaValue(float DefaultValue,int32 ColorIndex) const
```

AST · строки 174–182

```
176 Если (ColorIndex == 0 && !IsRGBMode)
178   Возвращает 1.0f
181 Возвращает DefaultValue
```

<a id="sym-1026466"></a>

## FColorGradingVectorCustomizationBase::OnGetMaxValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 184 · function

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMaxValue(TOptional<float> DefaultValue,int32 ColorIndex) const
```

AST · строки 184–196

```
186 Если (ColorIndex == 0 && !IsRGBMode)
188   Возвращает 359.0f
190 Иначе
190   Если (ColorIndex == 1 && !IsRGBMode)
192     Возвращает 1.0f
195 Возвращает DefaultValue
```

<a id="sym-1026467"></a>

## FColorGradingVectorCustomizationBase::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 198 · function

```
void FColorGradingVectorCustomizationBase::OnBeginSliderMovement()
```

AST · строки 198–202

```
200 Записывает в bIsUsingSlider значение true
201 Вызывает GEditor->BeginTransaction(FText::Format(NSLOCTEXT("ColorGradingVectorCustomization", "SetPropertyValue", "Edit {0}"), ColorGradingPropertyHandle.GetHandle()->GetPropertyDisplayName()))
```

<a id="sym-1026468"></a>

## FColorGradingVectorCustomizationBase::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 204 · function

```
void FColorGradingVectorCustomizationBase::OnEndSliderMovement(float NewValue,int32 ColorIndex)
```

AST · строки 204–211

```
206 Записывает в bIsUsingSlider значение false
208 Вызывает OnValueChanged(NewValue, ColorIndex)
210 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026469"></a>

## FColorGradingVectorCustomizationBase::OnGetColorComponent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 213 · function

```
UE::ColorGrading::EColorGradingComponent FColorGradingVectorCustomizationBase::OnGetColorComponent(int32 ColorIndex) const
```

Возвращает результат UE::ColorGrading::GetColorGradingComponent с аргументами  IsRGBMode ? UE::ColorGrading::EColorGradingColorDisplayMode::RGB : UE::ColorGrading::EColorGradingColorDisplayMode::HSV, ColorIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–219

```
215 Возвращает UE::ColorGrading::GetColorGradingComponent( IsRGBMode ? UE::ColorGrading::EColorGradingColorDisplayMode::RGB : UE::ColorGrading::EColorGradingColorDisplayMode::HSV, ColorIndex )
```

<a id="sym-1026470"></a>

## FColorGradingVectorCustomizationBase::GetCurrentColorGradingValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 221 · function

```
bool FColorGradingVectorCustomizationBase::GetCurrentColorGradingValue(FVector4 & OutCurrentValue)
```

AST · строки 221–224

```
223 Возвращает ColorGradingPropertyHandle.GetValue(OutCurrentValue) == FPropertyAccess::Success
```

<a id="sym-1026471"></a>

## FColorGradingVectorCustomizationBase::OnValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 226 · function

```
void FColorGradingVectorCustomizationBase::OnValueChanged(float NewValue,int32 ColorIndex)
```

AST · строки 226–262

```
228 Объявляет — FVector4 CurrentValueVector;
229 Вызывает verifySlow(ColorGradingPropertyHandle.GetValue(CurrentValueVector) == FPropertyAccess::Success)
230 Вызывает ClampValueFromMetaData(CurrentValueVector, ColorGradingPropertyHandle.GetHandle()->GetProperty())
231 Объявляет — FVector4 NewValueVector = CurrentValueVector;
233 Если (IsRGBMode)
235   Записывает в NewValueVector[ColorIndex] значение NewValue
237   Если (ColorIndex < 3)
239     Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(NewValueVector.X), static_cast<float>(NewValueVector.Y), static_cast<float>(NewValueVector.Z)).LinearRGBToHSV()
242 Иначе
244   Если (ColorIndex < 3)
246     Записывает в CurrentHSVColor.Component(ColorIndex) значение NewValue
247     Записывает в NewValueVector значение (FVector4)CurrentHSVColor.HSVToLinearRGB()
248     Записывает в NewValueVector.W значение CurrentValueVector.W
250   Иначе
252     Записывает в NewValueVector[ColorIndex] значение NewValue
255   Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, true)
258 Если (ColorGradingPropertyHandle.IsValidHandle())
260   Вызывает ColorGradingPropertyHandle.SetValue(NewValueVector, bIsUsingSlider ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1026472"></a>

## FColorGradingVectorCustomizationBase::OnSliderGetValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 264 · function

```
TOptional<float> FColorGradingVectorCustomizationBase::OnSliderGetValue(int32 ColorIndex) const
```

AST · строки 264–285

```
266 Объявляет — FVector4 ValueVector;
268 Если (ColorGradingPropertyHandle.GetValue(ValueVector) == FPropertyAccess::Success)
270   Объявляет — float Value = 0.0f;
272   Если (IsRGBMode)
274     Записывает в Value значение static_cast<float>(ValueVector[ColorIndex])
276   Иначе
278     Записывает в Value значение (ColorIndex < 3) ? CurrentHSVColor.Component(ColorIndex) : static_cast<float>(ValueVector.W)
281   Возвращает Value
284 Возвращает TOptional<float>()
```

<a id="sym-1026473"></a>

## FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 287 · function

```
void FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate(FLinearColor NewHSVColor,bool Originator)
```

AST · строки 287–295

```
289 Записывает в CurrentHSVColor значение NewHSVColor
291 Если (Originator)
293   Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, false)
```

<a id="sym-1026474"></a>

## FColorGradingVectorCustomizationBase::PostUndo

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 297 · function

```
void FColorGradingVectorCustomizationBase::PostUndo(bool bSuccess)
```

AST · строки 297–308

```
299 Если (ColorGradingPropertyHandle.IsValidHandle())
301   Объявляет — FVector4 CurrentValueVector;
302   Если (ColorGradingPropertyHandle.GetValue(CurrentValueVector) == FPropertyAccess::Success)
304     Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(CurrentValueVector.X), static_cast<float>(CurrentValueVector.Y), static_cast<float>(CurrentValueVector.Z)).LinearRGBToHSV()
305     Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, true)
```

<a id="sym-1026475"></a>

## FColorGradingVectorCustomizationBase::PostRedo

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 310 · function

```
void FColorGradingVectorCustomizationBase::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает PostUndo(bSuccess)
```

<a id="sym-1026476"></a>

## FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 315 · function

```
void FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

AST · строки 315–329

```
317 Если (ComponentViewers.Num() > 0)
319   Если (!SpinBoxMinMaxSliderValues.CurrentMaxSliderValue.IsSet() || (NewMaxSliderValue > SpinBoxMinMaxSliderValues.CurrentMaxSliderValue.GetValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
321     Записывает в SpinBoxMinMaxSliderValues.CurrentMaxSliderValue значение NewMaxSliderValue
324   Если (IsOriginator)
326     Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.Broadcast(NewMaxSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfHigher)
```

<a id="sym-1026477"></a>

## FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 331 · function

```
void FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

AST · строки 331–345

```
333 Если (ComponentViewers.Num() > 0)
335   Если (!SpinBoxMinMaxSliderValues.CurrentMinSliderValue.IsSet() || (NewMinSliderValue < SpinBoxMinMaxSliderValues.CurrentMinSliderValue.GetValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
337     Записывает в SpinBoxMinMaxSliderValues.CurrentMinSliderValue значение NewMinSliderValue
340   Если (IsOriginator)
342     Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.Broadcast(NewMinSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfLower)
```

<a id="sym-1026478"></a>

## FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMaxValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 347 · function

```
bool FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMaxValue(bool DefaultValue,int32 ColorIndex) const
```

AST · строки 347–358

```
349 Если (DefaultValue)
351   Если (!IsRGBMode)
353     Возвращает ColorIndex >= 2
357 Возвращает DefaultValue
```

<a id="sym-1026479"></a>

## FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMinValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 360 · function

```
bool FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMinValue(bool DefaultValue,int32 ColorIndex) const
```

AST · строки 360–371

```
362 Если (DefaultValue)
364   Если (!IsRGBMode)
366     Возвращает ColorIndex >= 2
370 Возвращает DefaultValue
```

<a id="sym-1026480"></a>

## FColorGradingVectorCustomizationBase::IsEntryBoxEnabled

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 373 · function

```
bool FColorGradingVectorCustomizationBase::IsEntryBoxEnabled(int32 ColorIndex) const
```

AST · строки 373–376

```
375 Возвращает OnSliderGetValue(ColorIndex) != TOptional<float>()
```

<a id="sym-1026481"></a>

## FColorGradingVectorCustomizationBase::MakeComponentViewer

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 378 · function

```
TSharedRef<UE::ColorGrading::SColorGradingComponentViewer> FColorGradingVectorCustomizationBase::MakeComponentViewer(int32 ColorIndex,TOptional<float> & MinValue,TOptional<float> & MaxValue,TOptional<float> & SliderMinValue,TOptional<float> & SliderMaxValue,float & SliderExponent,float & Delta,float & ShiftMultiplier,float & CtrlMultiplier,bool & SupportDynamicSliderMaxValue,bool & SupportDynamicSliderMinValue,bool UseCompactDisplay)
```

AST · строки 378–409

```
380 Объявляет — TAttribute<UE::ColorGrading::EColorGradingComponent> ComponentGetter = TAttribute<UE::ColorGrading::EColorGradingComponent>::Create( TAttribute<UE::ColorGrading::EColorGradingComponent>::FGetter::CreateSP(this, &FColorGradingVectorCustomizationBase::OnGetColorComponent, ColorIndex) );
384 Возвращает SNew(UE::ColorGrading::SColorGradingComponentViewer) .Component(ComponentGetter) .ColorGradingMode(GetColorGradingMode()) .UseCompactDisplay(UseCompactDisplay) .Value(this, &FColorGradingVectorCustomizationBase::OnSliderGetValue, ColorIndex) .OnValueChanged(this, &FColorGradingVectorCustomizationBase::OnValueChanged, ColorIndex) .OnBeginSliderMovement(this, &FColorGradingVectorCustomizationBase::OnBeginSliderMovement) .OnEndSliderMovement(this, &FColorGradingVectorCustomizationBase::OnEndSliderMovement, ColorIndex) .OnQueryCurrentColor(this, &FColorGradingVectorCustomizationBase::GetCurrentColorGradingValue) // Only allow spin on handles with one object. Otherwise it is not clear what value to spin .AllowSpin(ColorGradingPropertyHandle.GetHandle()->GetNumOuterObjects() == 1) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(this, &FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMaxValue, SupportDynamicSliderMaxValue, ColorIndex) .SupportDynamicSliderMinValue(this, &FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMinValue, SupportDynamicSliderMinValue, ColorIndex) .OnDynamicSliderMaxValueChanged(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged) .OnDynamicSliderMinValueChanged(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged) .MinValue(MinValue) .MaxValue(this, &FColorGradingVectorCustomizationBase::OnGetMaxValue, MaxValue, ColorIndex) .MinSliderValue(this, &FColorGradingVectorCustomizationBase::OnGetMinSliderValue, SliderMinValue, ColorIndex) .MaxSliderValue(this, &FColorGradingVectorCustomizationBase::OnGetMaxSliderValue, SliderMaxValue, ColorIndex) .SliderExponent(SliderExponent) .SliderExponentNeutralValue(SliderMinValue.GetValue() + (SliderMaxValue.GetValue() - SliderMinValue.GetValue()) / 2.0f) .Delta(this, &FColorGradingVectorCustomizationBase::OnGetSliderDeltaValue, Delta, ColorIndex) .IsEnabled(this, &FColorGradingVectorCustomizationBase::IsEntryBoxEnabled, ColorIndex)
```

<a id="sym-1026482"></a>

## FColorGradingVectorCustomization::FColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 414 · function

```
FColorGradingVectorCustomization::FColorGradingVectorCustomization(TWeakPtr<IPropertyHandle> InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray)
```

AST · строки 414–418

```
415 Инициализирует — : FColorGradingVectorCustomizationBase(InColorGradingPropertyHandle, InSortedChildArray)
417 Записывает в CustomColorGradingBuilder значение nullptr
```

<a id="sym-1026483"></a>

## FColorGradingVectorCustomization::~FColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 420 · function

```
FColorGradingVectorCustomization::~FColorGradingVectorCustomization()
```

AST · строки 420–422

```
421 Пустое тело функции.
```

<a id="sym-1026484"></a>

## FColorGradingVectorCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 424 · function

```
void FColorGradingVectorCustomization::MakeHeaderRow(FDetailWidgetRow & Row,TSharedRef<FVector4StructCustomization> InVector4Customization)
```

AST · строки 424–531

```
426 Объявляет — TSharedPtr<SHorizontalBox> ContentHorizontalBox = SNew(SHorizontalBox) .IsEnabled(InVector4Customization, &FMathStructCustomization::IsValueEnabled, ColorGradingPropertyHandle.GetHandle().ToWeakPtr());
429 Операция — Row.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ ColorGradingPropertyHandle.GetHandle()->CreatePropertyNameWidget() ] ]
440 Объявляет — UE::ColorGrading::EColorGradingModes ColorGradingMode = GetColorGradingMode();
442 Если (ColorGradingMode == UE::ColorGrading::EColorGradingModes::Offset)
444   Операция — Row.ValueContent() // Make enough space for each child handle .MinDesiredWidth(125.0f * static_cast<float>(SortedChildArray.Num())) .MaxDesiredWidth(125.0f * static_cast<float>(SortedChildArray.Num())) [ ContentHorizontalBox.ToSharedRef() ]
454   Объявляет — TSharedRef<IPropertyHandle> ColorGradingPropertyHandleRef = ColorGradingPropertyHandle.GetHandle().ToSharedRef();
455   Объявляет — FMathStructCustomization::FNumericMetadata<float> Metadata;
456   Вызывает FMathStructCustomization::ExtractNumericMetadata(ColorGradingPropertyHandleRef, Metadata)
458   Цикл — for (int32 ColorIndex = 0; ColorIndex < SortedChildArray.Num(); ++ColorIndex)
460     Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = SortedChildArray[ColorIndex];
461     Объявляет — TSharedRef<UE::ColorGrading::SColorGradingComponentViewer> ComponentViewer = MakeComponentViewer(ColorIndex, Metadata.MinValue, Metadata.MaxValue, Metadata.SliderMinValue, Metadata.SliderMaxValue, Metadata.SliderExponent, Metadata.Delta, Metadata.ShiftMultiplier, Metadata.CtrlMultiplier, Metadata.bSupportDynamicSliderMaxValue, Metadata.bSupportDynamicSliderMinValue, /*UseCompactDisplay = */true);
466     Вызывает ComponentViewers.Add(ComponentViewer)
468     Объявляет — float MinSliderValue = ComponentViewer->GetMinSliderValue();
469     Объявляет — float MaxSliderValue = ComponentViewer->GetMaxSliderValue();
471     Записывает в SpinBoxMinMaxSliderValues.CurrentMinSliderValue значение MinSliderValue == TNumericLimits<float>::Lowest() ? TOptional<float>() : MinSliderValue
472     Записывает в SpinBoxMinMaxSliderValues.CurrentMaxSliderValue значение MaxSliderValue == TNumericLimits<float>::Max() ? TOptional<float>() : MaxSliderValue
473     Записывает в SpinBoxMinMaxSliderValues.DefaultMinSliderValue значение SpinBoxMinMaxSliderValues.CurrentMinSliderValue
474     Записывает в SpinBoxMinMaxSliderValues.DefaultMaxSliderValue значение SpinBoxMinMaxSliderValues.CurrentMaxSliderValue
476     Операция — ContentHorizontalBox->AddSlot() .Padding(FMargin((ColorIndex == 0) ? 0.0f : 4.0f, 2.0f, 4.0f, 0.0f)) .VAlign(VAlign_Top) [ ComponentViewer ]
484 Иначе
486   Операция — Row.ValueContent() .VAlign(VAlign_Center) .MinDesiredWidth(125) [ ContentHorizontalBox.ToSharedRef() ]
493   Операция — ContentHorizontalBox->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SBorder) .Padding(1) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedSolidBackground")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.InputOutline")) .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FColorGradingVectorCustomization::OnGetColorForHeaderColorBlock) .ShowBackgroundForAlpha(false) .Size(FVector2D(70.0f, 20.0f)) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f)) ] + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility(this, &FColorGradingVectorCustomization::GetMultipleValuesTextVisibility) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.MultipleValuesBackground")) .VAlign(VAlign_Center) .ForegroundColor(FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").ForegroundColor) .Padding(FMargin(12.0f, 2.0f)) [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-1026485"></a>

## FColorGradingVectorCustomization::GetMultipleValuesTextVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 533 · function

```
EVisibility FColorGradingVectorCustomization::GetMultipleValuesTextVisibility() const
```

AST · строки 533–537

```
535 Объявляет — FVector4 VectorValue;
536 Возвращает (ColorGradingPropertyHandle.GetValue(VectorValue) == FPropertyAccess::MultipleValues) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026486"></a>

## FColorGradingVectorCustomization::OnGetColorForHeaderColorBlock

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 539 · function

```
FLinearColor FColorGradingVectorCustomization::OnGetColorForHeaderColorBlock() const
```

AST · строки 539–555

```
541 Объявляет — FLinearColor ColorValue(0.0f, 0.0f, 0.0f);
542 Объявляет — FVector4 VectorValue;
543 Если (ColorGradingPropertyHandle.GetValue(VectorValue) == FPropertyAccess::Success)
545   Записывает в ColorValue.R значение static_cast<float>(VectorValue.X * VectorValue.W)
546   Записывает в ColorValue.G значение static_cast<float>(VectorValue.Y * VectorValue.W)
547   Записывает в ColorValue.B значение static_cast<float>(VectorValue.Z * VectorValue.W)
549 Иначе
551   Записывает в ColorValue значение FLinearColor::White
554 Возвращает ColorValue
```

<a id="sym-1026487"></a>

## FColorGradingVectorCustomization::OnColorModeChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 557 · function

```
void FColorGradingVectorCustomization::OnColorModeChanged(bool InIsRGBMode)
```

Выполняет присваивание IsRGBMode из InIsRGBMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 557–560

```
559 Записывает в IsRGBMode значение InIsRGBMode
```

<a id="sym-1026488"></a>

## FColorGradingVectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 562 · function

```
void FColorGradingVectorCustomization::CustomizeChildren(IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 562–578

```
564 Записывает в ParentGroup значение StructBuilder.GetParentGroup()
565 Записывает в CustomColorGradingBuilder значение MakeShareable(new FColorGradingCustomBuilder(ColorGradingPropertyHandle, SortedChildArray, StaticCastSharedRef<FColorGradingVectorCustomization>(AsShared()), ParentGroup))
568 Вызывает StructBuilder.AddCustomBuilder(CustomColorGradingBuilder.ToSharedRef())
570 Если (ParentGroup != nullptr)
572   Объявляет — TSharedPtr<IDetailPropertyRow> PropertyRow = ParentGroup->FindPropertyRow(ColorGradingPropertyHandle.GetHandle().ToSharedRef());
573   Вызывает verifySlow(PropertyRow.IsValid())
575   Вызывает PropertyRow->OverrideResetToDefault(FResetToDefaultOverride::Create(FIsResetToDefaultVisible::CreateSP(CustomColorGradingBuilder.Get(), &FColorGradingCustomBuilder::CanResetToDefault), FResetToDefaultHandler::CreateSP(CustomColorGradingBuilder.Get(), &FColorGradingCustomBuilder::ResetToDefault)))
```

<a id="sym-1026489"></a>

## FColorGradingCustomBuilder::FColorGradingCustomBuilder

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 584 · function

```
FColorGradingCustomBuilder::FColorGradingCustomBuilder(const FTrackedVector4PropertyHandle & InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray,TSharedRef<FColorGradingVectorCustomization> InColorGradingCustomization,IDetailGroup * InParentGroup)
```

AST · строки 584–590

```
586 Инициализирует — : FColorGradingVectorCustomizationBase(InColorGradingPropertyHandle, InSortedChildArray) , ColorGradingCustomization(InColorGradingCustomization)
589 Записывает в ParentGroup значение InParentGroup
```

<a id="sym-1026490"></a>

## FColorGradingCustomBuilder::~FColorGradingCustomBuilder

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 592 · function

```
FColorGradingCustomBuilder::~FColorGradingCustomBuilder()
```

AST · строки 592–636

```
594 Если (ColorGradingCustomization.IsValid())
596   Вызывает OnColorModeChanged.RemoveAll(this)
598   Вызывает ColorGradingCustomization->GetOnCurrentHSVColorChangedDelegate().RemoveAll(this)
599   Вызывает OnCurrentHSVColorChanged.RemoveAll(ColorGradingCustomization.Get())
601   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().RemoveAll(this)
602   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().RemoveAll(this)
603   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().RemoveAll(ColorGradingPickerWidget.Pin().Get())
604   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().RemoveAll(ColorGradingPickerWidget.Pin().Get())
606   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.RemoveAll(ColorGradingCustomization.Get())
607   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.RemoveAll(ColorGradingCustomization.Get())
610 Если (ColorGradingPickerWidget.IsValid())
612   Если (ColorGradingCustomization.IsValid())
614     Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().RemoveAll(ColorGradingCustomization.Get())
615     Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().RemoveAll(ColorGradingCustomization.Get())
618   Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().RemoveAll(this)
619   Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().RemoveAll(this)
621   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.RemoveAll(ColorGradingPickerWidget.Pin().Get())
622   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.RemoveAll(ColorGradingPickerWidget.Pin().Get())
625 Если (ParentGroup != nullptr)
627   Вызывает ParentGroup->GetOnDetailGroupReset().RemoveAll(this)
630 Вызывает OnCurrentHSVColorChanged.RemoveAll(this)
633 Вызывает GEditor->UnregisterForUndo(this)
635 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1026491"></a>

## FColorGradingCustomBuilder::OnDetailGroupReset

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 638 · function

```
void FColorGradingCustomBuilder::OnDetailGroupReset()
```

AST · строки 638–655

```
640 Объявляет — FVector4 CurrentValueVector;
641 Вызывает verifySlow(ColorGradingPropertyHandle.GetValue(CurrentValueVector) == FPropertyAccess::Success)
642 Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(CurrentValueVector.X), static_cast<float>(CurrentValueVector.Y), static_cast<float>(CurrentValueVector.Z)).LinearRGBToHSV()
644 Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, true)
646 Если (SpinBoxMinMaxSliderValues.DefaultMaxSliderValue.IsSet())
648   Вызывает OnDynamicSliderMaxValueChanged(SpinBoxMinMaxSliderValues.DefaultMaxSliderValue.GetValue(), nullptr, true, false)
651 Если (SpinBoxMinMaxSliderValues.DefaultMinSliderValue.IsSet())
653   Вызывает OnDynamicSliderMinValueChanged(SpinBoxMinMaxSliderValues.DefaultMinSliderValue.GetValue(), nullptr, true, false)
```

<a id="sym-1026492"></a>

## FColorGradingCustomBuilder::ResetToDefault

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 657 · function

```
void FColorGradingCustomBuilder::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 657–676

```
659 Вызывает PropertyHandle->ResetToDefault()
661 Объявляет — FVector4 CurrentValueVector;
662 Вызывает verifySlow(ColorGradingPropertyHandle.GetValue(CurrentValueVector) == FPropertyAccess::Success)
663 Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(CurrentValueVector.X), static_cast<float>(CurrentValueVector.Y), static_cast<float>(CurrentValueVector.Z)).LinearRGBToHSV()
665 Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, true)
667 Если (SpinBoxMinMaxSliderValues.DefaultMaxSliderValue.IsSet())
669   Вызывает OnDynamicSliderMaxValueChanged(SpinBoxMinMaxSliderValues.DefaultMaxSliderValue.GetValue(), nullptr, true, false)
672 Если (SpinBoxMinMaxSliderValues.DefaultMinSliderValue.IsSet())
674   Вызывает OnDynamicSliderMinValueChanged(SpinBoxMinMaxSliderValues.DefaultMinSliderValue.GetValue(), nullptr, true, false)
```

<a id="sym-1026493"></a>

## FColorGradingCustomBuilder::CanResetToDefault

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 678 · function

```
bool FColorGradingCustomBuilder::CanResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Возвращает результат PropertyHandle->DiffersFromDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает PropertyHandle->DiffersFromDefault()
```

<a id="sym-1026494"></a>

## FColorGradingCustomBuilder::Tick

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 683 · function

```
void FColorGradingCustomBuilder::Tick(float DeltaTime)
```

AST · строки 683–685

```
684 Пустое тело функции.
```

<a id="sym-1026495"></a>

## FColorGradingCustomBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 687 · function

```
void FColorGradingCustomBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 687–870

```
691 Объявляет — TSharedRef<IPropertyHandle> ColorGradingPropertyHandleRef = ColorGradingPropertyHandle.GetHandle().ToSharedRef();
692 Объявляет — FMathStructCustomization::FNumericMetadata<float> Metadata;
693 Вызывает FMathStructCustomization::ExtractNumericMetadata(ColorGradingPropertyHandleRef, Metadata)
695 Объявляет — UE::ColorGrading::EColorGradingModes ColorGradingMode = GetColorGradingMode();
698 Объявляет — float RightPadding = 0.f;
699 Если (const FSlateBrush* ArrowBrush = FAppStyle::Get().GetBrush("TreeArrow_Expanded"))
701   Записывает в RightPadding значение ArrowBrush->GetImageSize().X
704 Операция — NodeRow.NameContent() .HAlign(HAlign_Fill) [ SNew(SBox) .Padding(FMargin(0.0f, 8.0f, RightPadding, 8.0f)) .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(175.0f) .HeightOverride(150.0f) [ SAssignNew(ColorGradingPickerWidget, UE::ColorGrading::SColorGradingPicker) .ValueMin(Metadata.MinValue) .ValueMax(Metadata.MaxValue) .SliderValueMin(Metadata.SliderMinValue) .SliderValueMax(Metadata.SliderMaxValue) .MainDelta(Metadata.Delta) .SupportDynamicSliderMaxValue(Metadata.bSupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(Metadata.bSupportDynamicSliderMinValue) .MainShiftMultiplier(Metadata.ShiftMultiplier) .MainCtrlMultiplier(Metadata.CtrlMultiplier) .ColorGradingModes(ColorGradingMode) .OnColorCommitted(this, &FColorGradingCustomBuilder::OnColorGradingPickerChanged) .OnQueryCurrentColor(this, &FColorGradingCustomBuilder::GetCurrentColorGradingValue) .AllowSpin(ColorGradingPropertyHandle.GetHandle()->GetNumOuterObjects() == 1) .OnBeginSliderMovement(this, &FColorGradingCustomBuilder::OnBeginMainValueSliderMovement) .OnEndSliderMovement(this, &FColorGradingCustomBuilder::OnEndMainValueSliderMovement) .OnBeginMouseCapture(this, &FColorGradingCustomBuilder::OnBeginMouseCapture) .OnEndMouseCapture(this, &FColorGradingCustomBuilder::OnEndMouseCapture) ] ] ]
737 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = SNew(SVerticalBox);
739 Операция — using SDisplayModeControl = SSegmentedControl<UE::ColorGrading::EColorGradingColorDisplayMode>;
741 Операция — VerticalBox->AddSlot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoHeight() [ SNew(SDisplayModeControl) .OnValueChanged(this, &FColorGradingCustomBuilder::OnChangeColorModeClicked) .Value(this, &FColorGradingCustomBuilder::OnGetChangeColorMode) .UniformPadding(FMargin(16.0f, 2.0f)) + SDisplayModeControl::Slot(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) .Text(this, &FColorGradingCustomBuilder::OnChangeColorModeText, UE::ColorGrading::EColorGradingColorDisplayMode::RGB) .ToolTip(this, &FColorGradingCustomBuilder::OnChangeColorModeToolTipText, UE::ColorGrading::EColorGradingColorDisplayMode::RGB) + SDisplayModeControl::Slot(UE::ColorGrading::EColorGradingColorDisplayMode::HSV) .Text(this, &FColorGradingCustomBuilder::OnChangeColorModeText, UE::ColorGrading::EColorGradingColorDisplayMode::HSV) .ToolTip(this, &FColorGradingCustomBuilder::OnChangeColorModeToolTipText, UE::ColorGrading::EColorGradingColorDisplayMode::HSV) ]
761 Цикл — for (int32 ColorIndex = 0; ColorIndex < SortedChildArray.Num(); ++ColorIndex)
763   Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = SortedChildArray[ColorIndex];
765   Объявляет — TSharedRef<UE::ColorGrading::SColorGradingComponentViewer> ComponentViewer = MakeComponentViewer(ColorIndex, Metadata.MinValue, Metadata.MaxValue, Metadata.SliderMinValue, Metadata.SliderMaxValue, Metadata.SliderExponent, Metadata.Delta, Metadata.ShiftMultiplier, Metadata.CtrlMultiplier, Metadata.bSupportDynamicSliderMaxValue, Metadata.bSupportDynamicSliderMinValue, /*UseCompactDisplay = */false);
770   Вызывает ComponentViewers.Add(ComponentViewer)
772   Объявляет — float MinSliderValue = ComponentViewer->GetMinSliderValue();
773   Объявляет — float MaxSliderValue = ComponentViewer->GetMaxSliderValue();
775   Записывает в SpinBoxMinMaxSliderValues.CurrentMinSliderValue значение MinSliderValue == TNumericLimits<float>::Lowest() ? TOptional<float>() : MinSliderValue
776   Записывает в SpinBoxMinMaxSliderValues.CurrentMaxSliderValue значение MaxSliderValue == TNumericLimits<float>::Max() ? TOptional<float>() : MaxSliderValue
777   Записывает в SpinBoxMinMaxSliderValues.DefaultMinSliderValue значение SpinBoxMinMaxSliderValues.CurrentMinSliderValue
778   Записывает в SpinBoxMinMaxSliderValues.DefaultMaxSliderValue значение SpinBoxMinMaxSliderValues.CurrentMaxSliderValue
780   Операция — VerticalBox->AddSlot() .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ ComponentViewer ]
790 Операция — NodeRow.ValueContent() .HAlign(HAlign_Fill) [ VerticalBox.ToSharedRef() ]
796 Если (ParentGroup)
798   Вызывает ParentGroup->GetOnDetailGroupReset().AddSP(this, &FColorGradingCustomBuilder::OnDetailGroupReset)
801 Если (ColorGradingCustomization.IsValid())
803   Вызывает OnColorModeChanged.AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomization::OnColorModeChanged)
805   Вызывает OnCurrentHSVColorChanged.AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate)
806   Вызывает ColorGradingCustomization->GetOnCurrentHSVColorChangedDelegate().AddSP(this, &FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate)
808   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().AddSP(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged)
809   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().AddSP(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged)
810   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().AddSP(ColorGradingPickerWidget.Pin().Get(), &UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged)
811   Вызывает ColorGradingCustomization->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().AddSP(ColorGradingPickerWidget.Pin().Get(), &UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged)
813   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged)
814   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged)
817 Если (ColorGradingPickerWidget.IsValid())
819   Если (ColorGradingCustomization.IsValid())
821     Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged)
822     Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().AddSP(ColorGradingCustomization.Get(), &FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged)
825   Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate().AddSP(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged)
826   Вызывает ColorGradingPickerWidget.Pin()->GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate().AddSP(this, &FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged)
828   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.AddSP(ColorGradingPickerWidget.Pin().Get(), &UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged)
829   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.AddSP(ColorGradingPickerWidget.Pin().Get(), &UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged)
832 Вызывает OnCurrentHSVColorChanged.AddSP(this, &FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate)
834 Объявляет — bool RGBMode = true;
837 Объявляет — float BestMaxSliderValue = 0.0f;
838 Объявляет — float BestMinSliderValue = 0.0f;
840 Перебор — for (TWeakPtr<UE::ColorGrading::SColorGradingComponentViewer>& ComponentViewer : ComponentViewers)
842   Если (TSharedPtr<UE::ColorGrading::SColorGradingComponentViewer> PinnedComponentViewer = ComponentViewer.Pin())
844     Если (PinnedComponentViewer->GetMaxSliderValue() > BestMaxSliderValue)
846       Записывает в BestMaxSliderValue значение PinnedComponentViewer->GetMaxSliderValue()
849     Если (PinnedComponentViewer->GetMinSliderValue() < BestMinSliderValue)
851       Записывает в BestMinSliderValue значение PinnedComponentViewer->GetMinSliderValue()
856 Вызывает OnDynamicSliderMaxValueChanged(BestMaxSliderValue, nullptr, true, true)
857 Вызывает OnDynamicSliderMinValueChanged(BestMinSliderValue, nullptr, true, true)
859 Объявляет — FString ParentGroupName = ParentGroup != nullptr ? ParentGroup->GetGroupName().ToString() : TEXT("NoParentGroup");
860 Вызывает ParentGroupName.ReplaceInline(TEXT(" "), TEXT("_"))
861 Вызывает ParentGroupName.ReplaceInline(TEXT("|"), TEXT("_"))
863 Вызывает GConfig->GetBool(TEXT("ColorGrading"), *FString::Printf(TEXT("%s_%s_IsRGB"), *ParentGroupName, *ColorGradingPropertyHandle.GetHandle()->GetPropertyDisplayName().ToString()), RGBMode, GEditorPerProjectIni)
864 Вызывает OnChangeColorModeClicked(RGBMode ? UE::ColorGrading::EColorGradingColorDisplayMode::RGB : UE::ColorGrading::EColorGradingColorDisplayMode::HSV)
867 Вызывает GEditor->RegisterForUndo(this)
869 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FColorGradingCustomBuilder::OnPropertyValueChanged)
```

<a id="sym-1026496"></a>

## FColorGradingCustomBuilder::OnChangeColorModeText

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 872 · function

```
FText FColorGradingCustomBuilder::OnChangeColorModeText(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

AST · строки 872–883

```
874 Объявляет — FText Text;
876 Выбор ветви — switch (ModeType)
878   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::RGB
878     Записывает в Text значение LOCTEXT("ChangeColorModeRGB", "RGB")
878     Выходит из ближайшего цикла или switch — break;
879   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::HSV
879     Записывает в Text значение LOCTEXT("ChangeColorModeHSV", "HSV")
879     Выходит из ближайшего цикла или switch — break;
882 Возвращает Text
```

<a id="sym-1026497"></a>

## FColorGradingCustomBuilder::OnChangeColorModeToolTipText

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 885 · function

```
FText FColorGradingCustomBuilder::OnChangeColorModeToolTipText(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

AST · строки 885–896

```
887 Объявляет — FText Text;
889 Выбор ветви — switch (ModeType)
891   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::RGB
891     Записывает в Text значение LOCTEXT("ChangeColorModeRGBToolTips", "Change to RGB color mode")
891     Выходит из ближайшего цикла или switch — break;
892   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::HSV
892     Записывает в Text значение LOCTEXT("ChangeColorModeHSVToolTips", "Change to HSV color mode")
892     Выходит из ближайшего цикла или switch — break;
895 Возвращает Text
```

<a id="sym-1026498"></a>

## FColorGradingCustomBuilder::OnGetRGBHSVButtonVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 898 · function

```
EVisibility FColorGradingCustomBuilder::OnGetRGBHSVButtonVisibility(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

AST · строки 898–901

```
900 Возвращает GetColorGradingMode() == UE::ColorGrading::EColorGradingModes::Offset ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1026499"></a>

## FColorGradingCustomBuilder::OnGetGradientVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 903 · function

```
EVisibility FColorGradingCustomBuilder::OnGetGradientVisibility() const
```

AST · строки 903–906

```
905 Возвращает GetColorGradingMode() == UE::ColorGrading::EColorGradingModes::Offset ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1026500"></a>

## FColorGradingCustomBuilder::OnChangeColorModeClicked

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 908 · function

```
void FColorGradingCustomBuilder::OnChangeColorModeClicked(UE::ColorGrading::EColorGradingColorDisplayMode ModeType)
```

AST · строки 908–936

```
910 Объявляет — FVector4 CurrentValueVector;
911 Если (ColorGradingPropertyHandle.GetValue(CurrentValueVector) != FPropertyAccess::Success)
913   Завершает вызов без значения
916 Объявляет — bool NewIsRGBMode = true;
918 Записывает в NewIsRGBMode значение ModeType == UE::ColorGrading::EColorGradingColorDisplayMode::RGB
920 Если (NewIsRGBMode != IsRGBMode)
922   Записывает в IsRGBMode значение NewIsRGBMode
924   Объявляет — FString ParentGroupName = ParentGroup != nullptr ? ParentGroup->GetGroupName().ToString() : TEXT("NoParentGroup");
925   Вызывает ParentGroupName.ReplaceInline(TEXT(" "), TEXT("_"))
926   Вызывает ParentGroupName.ReplaceInline(TEXT("|"), TEXT("_"))
928   Вызывает GConfig->SetBool(TEXT("ColorGrading"), *FString::Printf(TEXT("%s_%s_IsRGB"), *ParentGroupName, *ColorGradingPropertyHandle.GetHandle()->GetPropertyDisplayName().ToString()), IsRGBMode, GEditorPerProjectIni)
930   Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(CurrentValueVector.X), static_cast<float>(CurrentValueVector.Y), static_cast<float>(CurrentValueVector.Z)).LinearRGBToHSV()
932   Вызывает OnCurrentHSVColorChanged.Broadcast(CurrentHSVColor, true)
934   Вызывает OnColorModeChanged.Broadcast(IsRGBMode)
```

<a id="sym-1026501"></a>

## FColorGradingCustomBuilder::OnGetChangeColorMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 938 · function

```
UE::ColorGrading::EColorGradingColorDisplayMode FColorGradingCustomBuilder::OnGetChangeColorMode() const
```

Выбирает возвращаемое выражение по условию IsRGBMode. При истинном условии вычисляется UE::ColorGrading::EColorGradingColorDisplayMode::RGB, при ложном — UE::ColorGrading::EColorGradingColorDisplayMode::HSV.

AST · строки 938–941

```
940 Возвращает IsRGBMode ? UE::ColorGrading::EColorGradingColorDisplayMode::RGB : UE::ColorGrading::EColorGradingColorDisplayMode::HSV
```

<a id="sym-1026502"></a>

## FColorGradingCustomBuilder::OnColorGradingPickerChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 943 · function

```
void FColorGradingCustomBuilder::OnColorGradingPickerChanged(FVector4 & NewValue,bool ShouldCommitValueChanges)
```

AST · строки 943–965

```
945 Объявляет — FScopedTransaction Transaction(LOCTEXT("ColorGradingMainValue", "Color Grading Main Value"), ShouldCommitValueChanges);
947 Если (ColorGradingPropertyHandle.IsValidHandle())
952   Вызывает ColorGradingPropertyHandle.SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable)
955   Если (ShouldCommitValueChanges || !bIsUsingSlider)
957     Вызывает ColorGradingPropertyHandle.SetValue(NewValue, EPropertyValueSetFlags::DefaultFlags)
961 Объявляет — FLinearColor NewHSVColor(static_cast<float>(NewValue.X), static_cast<float>(NewValue.Y), static_cast<float>(NewValue.Z));
962 Записывает в NewHSVColor значение NewHSVColor.LinearRGBToHSV()
964 Вызывает OnCurrentHSVColorChangedDelegate(NewHSVColor, true)
```

<a id="sym-1026503"></a>

## FColorGradingCustomBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 968 · function

```
void FColorGradingCustomBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 968–970

```
969 Пустое тело функции.
```

<a id="sym-1026504"></a>

## FColorGradingCustomBuilder::OnBeginMainValueSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 972 · function

```
void FColorGradingCustomBuilder::OnBeginMainValueSliderMovement()
```

AST · строки 972–976

```
974 Записывает в bIsUsingSlider значение true
975 Вызывает GEditor->BeginTransaction(LOCTEXT("ColorGradingMainValue", "Color Grading Main Value"))
```

<a id="sym-1026505"></a>

## FColorGradingCustomBuilder::OnEndMainValueSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 978 · function

```
void FColorGradingCustomBuilder::OnEndMainValueSliderMovement()
```

AST · строки 978–982

```
980 Записывает в bIsUsingSlider значение false
981 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026506"></a>

## FColorGradingCustomBuilder::OnBeginMouseCapture

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 984 · function

```
void FColorGradingCustomBuilder::OnBeginMouseCapture()
```

AST · строки 984–988

```
986 Записывает в bIsUsingSlider значение true
987 Вызывает GEditor->BeginTransaction(LOCTEXT("ColorGradingMainValue", "Color Grading Main Value"))
```

<a id="sym-1026507"></a>

## FColorGradingCustomBuilder::OnEndMouseCapture

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 990 · function

```
void FColorGradingCustomBuilder::OnEndMouseCapture()
```

AST · строки 990–994

```
992 Записывает в bIsUsingSlider значение false
993 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026508"></a>

## FColorGradingCustomBuilder::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.cpp, строка 996 · function

```
void FColorGradingCustomBuilder::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 996–1023

```
998 Если (ColorGradingPropertyHandle.IsSettingValue())
1001   Завершает вызов без значения
1004 Если (TSharedPtr<IPropertyHandle> PinnedPropertyHandle = ColorGradingPropertyHandle.GetHandle())
1006   Объявляет — uint32 NumChildren;
1007   Если (PinnedPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Result::Success)
1009     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
1011       Если (PinnedPropertyHandle->GetChildHandle(ChildIndex)->GetProperty() == PropertyChangedEvent.Property)
1013         Объявляет — FVector4 CurrentValueVector;
1014         Если (PinnedPropertyHandle->GetValue(CurrentValueVector) == FPropertyAccess::Success)
1016           Записывает в CurrentHSVColor значение FLinearColor(static_cast<float>(CurrentValueVector.X), static_cast<float>(CurrentValueVector.Y), static_cast<float>(CurrentValueVector.Z)).LinearRGBToHSV()
1018         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026509"></a>

## FColorGradingVectorCustomizationBase::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 49 · prototype

```
FColorGradingVectorCustomizationBase::DECLARE_MULTICAST_DELEGATE_FourParams(FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1026510"></a>

## FColorGradingVectorCustomizationBase::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 52 · prototype

```
FColorGradingVectorCustomizationBase::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCurrentHSVColorChanged,FLinearColor,bool)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCurrentHSVColorChanged,FLinearColor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1026511"></a>

## FColorGradingVectorCustomizationBase::FColorGradingVectorCustomizationBase

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 54 · prototype

```
FColorGradingVectorCustomizationBase::FColorGradingVectorCustomizationBase(const FTrackedVector4PropertyHandle & InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026460)

<a id="sym-1026512"></a>

## FColorGradingVectorCustomizationBase::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 57 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & FColorGradingVectorCustomizationBase::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate()
```

Границы Ctags · строки 57–57

```
57 Возвращает OnNumericEntryBoxDynamicSliderMaxValueChanged
```

<a id="sym-1026513"></a>

## FColorGradingVectorCustomizationBase::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 58 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & FColorGradingVectorCustomizationBase::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate()
```

Границы Ctags · строки 58–58

```
58 Возвращает OnNumericEntryBoxDynamicSliderMinValueChanged
```

<a id="sym-1026514"></a>

## FColorGradingVectorCustomizationBase::GetOnCurrentHSVColorChangedDelegate

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 61 · function

```
FOnCurrentHSVColorChanged & FColorGradingVectorCustomizationBase::GetOnCurrentHSVColorChangedDelegate()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnCurrentHSVColorChanged
```

<a id="sym-1026515"></a>

## FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 64 · prototype

```
void FColorGradingVectorCustomizationBase::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026476)

Комментарий исходника

```
Callback when the max/min slider value are changed (only apply if SupportDynamicSliderMaxValue or SupportDynamicSliderMinValue are true)
```

<a id="sym-1026516"></a>

## FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 65 · prototype

```
void FColorGradingVectorCustomizationBase::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026477)

<a id="sym-1026517"></a>

## FColorGradingVectorCustomizationBase::OnSliderGetValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 68 · prototype

```
TOptional<float> FColorGradingVectorCustomizationBase::OnSliderGetValue(int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026472)

Комментарий исходника

```
Callback returning the current slider value for a specified color index
```

<a id="sym-1026518"></a>

## FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 71 · prototype

```
void FColorGradingVectorCustomizationBase::OnCurrentHSVColorChangedDelegate(FLinearColor NewHSVColor,bool Originator)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026473)

Комментарий исходника

```
Callback handling HSV color changed
```

<a id="sym-1026519"></a>

## FColorGradingVectorCustomizationBase::PostUndo

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 74 · prototype

```
void FColorGradingVectorCustomizationBase::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026474)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1026520"></a>

## FColorGradingVectorCustomizationBase::PostRedo

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 75 · prototype

```
void FColorGradingVectorCustomizationBase::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026475)

<a id="sym-1026521"></a>

## FColorGradingVectorCustomizationBase::IsInRGBMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 79 · prototype

```
bool FColorGradingVectorCustomizationBase::IsInRGBMode() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026462)

<a id="sym-1026522"></a>

## FColorGradingVectorCustomizationBase::GetColorGradingMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 80 · prototype

```
UE::ColorGrading::EColorGradingModes FColorGradingVectorCustomizationBase::GetColorGradingMode() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026461)

<a id="sym-1026523"></a>

## FColorGradingVectorCustomizationBase::MakeComponentViewer

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 82 · prototype

```
TSharedRef<UE::ColorGrading::SColorGradingComponentViewer> FColorGradingVectorCustomizationBase::MakeComponentViewer(int32 ColorIndex,TOptional<float> & MinValue,TOptional<float> & MaxValue,TOptional<float> & SliderMinValue,TOptional<float> & SliderMaxValue,float & SliderExponent,float & Delta,float & ShiftMultiplier,float & CtrlMultiplier,bool & SupportDynamicSliderMaxValue,bool & SupportDynamicSliderMinValue,bool UseCompactDisplay)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026481)

<a id="sym-1026524"></a>

## FColorGradingVectorCustomizationBase::OnGetColorComponent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 85 · prototype

```
UE::ColorGrading::EColorGradingComponent FColorGradingVectorCustomizationBase::OnGetColorComponent(int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026469)

Комментарий исходника

```
Callback returning the component associated with a specified color index
```

<a id="sym-1026525"></a>

## FColorGradingVectorCustomizationBase::GetCurrentColorGradingValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 88 · prototype

```
bool FColorGradingVectorCustomizationBase::GetCurrentColorGradingValue(FVector4 & OutCurrentValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026470)

Комментарий исходника

```
Get the current color value being edited/displayed by this widget
```

<a id="sym-1026526"></a>

## FColorGradingVectorCustomizationBase::OnGetMaxSliderValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 91 · prototype

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMaxSliderValue(TOptional<float> DefaultMaxSliderValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026463)

Комментарий исходника

```
Callback returning the min/max slider value for a specified color index
```

<a id="sym-1026527"></a>

## FColorGradingVectorCustomizationBase::OnGetMinSliderValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 92 · prototype

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMinSliderValue(TOptional<float> DefaultMinSliderValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026464)

<a id="sym-1026528"></a>

## FColorGradingVectorCustomizationBase::OnGetSliderDeltaValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 95 · prototype

```
float FColorGradingVectorCustomizationBase::OnGetSliderDeltaValue(float DefaultValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026465)

Комментарий исходника

```
Callback returning the delta slider value for a specified color index
```

<a id="sym-1026529"></a>

## FColorGradingVectorCustomizationBase::OnGetMaxValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 98 · prototype

```
TOptional<float> FColorGradingVectorCustomizationBase::OnGetMaxValue(TOptional<float> DefaultValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026466)

Комментарий исходника

```
Callback returning the max value for a specified color index
```

<a id="sym-1026530"></a>

## FColorGradingVectorCustomizationBase::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 100 · prototype

```
void FColorGradingVectorCustomizationBase::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026467)

<a id="sym-1026531"></a>

## FColorGradingVectorCustomizationBase::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 101 · prototype

```
void FColorGradingVectorCustomizationBase::OnEndSliderMovement(float NewValue,int32 ColorIndex)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026468)

<a id="sym-1026532"></a>

## FColorGradingVectorCustomizationBase::OnValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 104 · prototype

```
void FColorGradingVectorCustomizationBase::OnValueChanged(float NewValue,int32 ColorIndex)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026471)

Комментарий исходника

```
Callback called when a slider value changed or the user typed into the text box
```

<a id="sym-1026533"></a>

## FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMaxValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 107 · prototype

```
bool FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMaxValue(bool DefaultValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026478)

Комментарий исходника

```
Callback returning if we support dynamic max/min slider value
```

<a id="sym-1026534"></a>

## FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMinValue

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 108 · prototype

```
bool FColorGradingVectorCustomizationBase::GetSupportDynamicSliderMinValue(bool DefaultValue,int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026479)

<a id="sym-1026535"></a>

## FColorGradingVectorCustomizationBase::IsEntryBoxEnabled

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 111 · prototype

```
bool FColorGradingVectorCustomizationBase::IsEntryBoxEnabled(int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026480)

Комментарий исходника

```
Callback returning if an entry box should be enabled
```

<a id="sym-1026536"></a>

## FColorGradingVectorCustomization::FColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 151 · prototype

```
FColorGradingVectorCustomization::FColorGradingVectorCustomization(TWeakPtr<IPropertyHandle> InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026482)

<a id="sym-1026537"></a>

## FColorGradingVectorCustomization::~FColorGradingVectorCustomization

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 152 · prototype

```
FColorGradingVectorCustomization::~FColorGradingVectorCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026483)

<a id="sym-1026538"></a>

## FColorGradingVectorCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 154 · prototype

```
void FColorGradingVectorCustomization::MakeHeaderRow(FDetailWidgetRow & Row,TSharedRef<FVector4StructCustomization> InVector4Customization)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026484)

<a id="sym-1026539"></a>

## FColorGradingVectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 155 · prototype

```
void FColorGradingVectorCustomization::CustomizeChildren(IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026488)

<a id="sym-1026540"></a>

## FColorGradingVectorCustomization::OnColorModeChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 158 · prototype

```
void FColorGradingVectorCustomization::OnColorModeChanged(bool InIsRGBMode)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026487)

Комментарий исходника

```
Callback when the ColorMode changed
```

<a id="sym-1026541"></a>

## FColorGradingVectorCustomization::OnGetColorForHeaderColorBlock

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 162 · prototype

```
FLinearColor FColorGradingVectorCustomization::OnGetColorForHeaderColorBlock() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026486)

Комментарий исходника

```
Will return the color of the color block displayed in the header
```

<a id="sym-1026542"></a>

## FColorGradingVectorCustomization::GetMultipleValuesTextVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 164 · prototype

```
EVisibility FColorGradingVectorCustomization::GetMultipleValuesTextVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026485)

<a id="sym-1026543"></a>

## FColorGradingCustomBuilder::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 174 · prototype

```
FColorGradingCustomBuilder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorModeChanged,bool)
```

Явное объявление · строки 174–174

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorModeChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1026544"></a>

## FColorGradingCustomBuilder::FColorGradingCustomBuilder

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 176 · prototype

```
FColorGradingCustomBuilder::FColorGradingCustomBuilder(const FTrackedVector4PropertyHandle & InColorGradingPropertyHandle,const TArray<TWeakPtr<IPropertyHandle>> & InSortedChildArray,TSharedRef<FColorGradingVectorCustomization> InColorGradingCustomization,IDetailGroup * InParentGroup)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026489)

<a id="sym-1026545"></a>

## FColorGradingCustomBuilder::~FColorGradingCustomBuilder

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 178 · prototype

```
FColorGradingCustomBuilder::~FColorGradingCustomBuilder()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026490)

<a id="sym-1026546"></a>

## FColorGradingCustomBuilder::GetOnColorModeChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 181 · function

```
FOnColorModeChanged & FColorGradingCustomBuilder::GetOnColorModeChanged()
```

Границы Ctags · строки 181–181

```
181 Возвращает OnColorModeChanged
```

<a id="sym-1026547"></a>

## FColorGradingCustomBuilder::ResetToDefault

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 184 · prototype

```
void FColorGradingCustomBuilder::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026492)

Комментарий исходника

```
Callback when user click the reset button of the color grading property
```

<a id="sym-1026548"></a>

## FColorGradingCustomBuilder::CanResetToDefault

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 185 · prototype

```
bool FColorGradingCustomBuilder::CanResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026493)

<a id="sym-1026549"></a>

## FColorGradingCustomBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 190 · function

```
void FColorGradingCustomBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1026550"></a>

## FColorGradingCustomBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 191 · function

```
bool FColorGradingCustomBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–191

```
191 Возвращает false
```

<a id="sym-1026551"></a>

## FColorGradingCustomBuilder::Tick

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 192 · prototype

```
void FColorGradingCustomBuilder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026494)

<a id="sym-1026552"></a>

## FColorGradingCustomBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 193 · prototype

```
void FColorGradingCustomBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026495)

<a id="sym-1026553"></a>

## FColorGradingCustomBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 194 · prototype

```
void FColorGradingCustomBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026503)

<a id="sym-1026554"></a>

## FColorGradingCustomBuilder::GetName

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 195 · function

```
FName FColorGradingCustomBuilder::GetName() const
```

AST · строки 195–195

```
195 Возвращает NAME_None
```

<a id="sym-1026555"></a>

## FColorGradingCustomBuilder::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 196 · function

```
bool FColorGradingCustomBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-1026556"></a>

## FColorGradingCustomBuilder::OnColorGradingPickerChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 199 · prototype

```
void FColorGradingCustomBuilder::OnColorGradingPickerChanged(FVector4 & NewValue,bool ShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026502)

Комментарий исходника

```
Local UI Handlers
```

<a id="sym-1026557"></a>

## FColorGradingCustomBuilder::OnBeginMainValueSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 201 · prototype

```
void FColorGradingCustomBuilder::OnBeginMainValueSliderMovement()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026504)

<a id="sym-1026558"></a>

## FColorGradingCustomBuilder::OnEndMainValueSliderMovement

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 202 · prototype

```
void FColorGradingCustomBuilder::OnEndMainValueSliderMovement()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026505)

<a id="sym-1026559"></a>

## FColorGradingCustomBuilder::OnBeginMouseCapture

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 204 · prototype

```
void FColorGradingCustomBuilder::OnBeginMouseCapture()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026506)

<a id="sym-1026560"></a>

## FColorGradingCustomBuilder::OnEndMouseCapture

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 205 · prototype

```
void FColorGradingCustomBuilder::OnEndMouseCapture()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026507)

<a id="sym-1026561"></a>

## FColorGradingCustomBuilder::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 208 · prototype

```
void FColorGradingCustomBuilder::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026508)

Комментарий исходника

```
Called when any property changes
```

<a id="sym-1026562"></a>

## FColorGradingCustomBuilder::OnDetailGroupReset

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 211 · prototype

```
void FColorGradingCustomBuilder::OnDetailGroupReset()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026491)

Комментарий исходника

```
Callback when user click the Group reset button
```

<a id="sym-1026563"></a>

## FColorGradingCustomBuilder::OnChangeColorModeText

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 214 · prototype

```
FText FColorGradingCustomBuilder::OnChangeColorModeText(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026496)

Комментарий исходника

```
Callback returning which color mode text we should display
```

<a id="sym-1026564"></a>

## FColorGradingCustomBuilder::OnChangeColorModeToolTipText

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 217 · prototype

```
FText FColorGradingCustomBuilder::OnChangeColorModeToolTipText(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026497)

Комментарий исходника

```
Callback returning which color mode text tooltip we should display
```

<a id="sym-1026565"></a>

## FColorGradingCustomBuilder::OnGetChangeColorMode

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 220 · prototype

```
UE::ColorGrading::EColorGradingColorDisplayMode FColorGradingCustomBuilder::OnGetChangeColorMode() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026501)

Комментарий исходника

```
Callback returning which color mode is checked
```

<a id="sym-1026566"></a>

## FColorGradingCustomBuilder::OnGetRGBHSVButtonVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 223 · prototype

```
EVisibility FColorGradingCustomBuilder::OnGetRGBHSVButtonVisibility(UE::ColorGrading::EColorGradingColorDisplayMode ModeType) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026498)

Комментарий исходника

```
Callback returning if the RGB/HSV button should be visible
```

<a id="sym-1026567"></a>

## FColorGradingCustomBuilder::OnGetGradientVisibility

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 226 · prototype

```
EVisibility FColorGradingCustomBuilder::OnGetGradientVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026499)

Комментарий исходника

```
Callback returning if the Gradient should be visible
```

<a id="sym-1026568"></a>

## FColorGradingCustomBuilder::OnChangeColorModeClicked

Source/Editor/DetailCustomizations/Private/ColorGradingVectorCustomization.h, строка 229 · prototype

```
void FColorGradingCustomBuilder::OnChangeColorModeClicked(UE::ColorGrading::EColorGradingColorDisplayMode ModeType)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026500)

Комментарий исходника

```
Callback Called when user click a color mode change checkbox
```

<a id="sym-1026569"></a>

## UE::Editor::DetailCustomizations::IsPropertyInBlueprint

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 56 · function

```
bool UE::Editor::DetailCustomizations::IsPropertyInBlueprint(const TSharedPtr<IPropertyHandle> & StructHandle)
```

AST · строки 56–87

```
58 Если (!StructHandle)
60   Возвращает false
63 Объявляет — TArray<UObject*> OuterObjects;
64 Вызывает StructHandle->GetOuterObjects(OuterObjects)
66 Цикл с условием — while (!OuterObjects.IsEmpty())
68   Объявляет — const UObject* Object = OuterObjects.Pop();
69   Если (!Object)
71     Переходит к следующей итерации — continue;
74   Объявляет — const UClass* Class = Object->GetClass();
75   Если (Class && Class->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
77     Возвращает true
80   Если (UObject* Outer = Object->GetOuter())
82     Вызывает OuterObjects.Add(Outer)
86 Возвращает false
```

<a id="sym-1026570"></a>

## FColorStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 91 · function

```
TSharedRef<IPropertyTypeCustomization> FColorStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FColorStructCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает MakeShareable(new FColorStructCustomization)
```

<a id="sym-1026571"></a>

## FColorStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 97 · function

```
void FColorStructCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 97–114

```
99 Записывает в StructPropertyHandle значение InStructPropertyHandle
101 Записывает в bIsInBlueprint значение UE::Editor::DetailCustomizations::IsPropertyInBlueprint(InStructPropertyHandle)
102 Записывает в bIsLinearColor значение CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct->GetFName() == NAME_LinearColor
103 Записывает в bIgnoreAlpha значение TypeSupportsAlpha() == false || StructPropertyHandle->GetProperty()->HasMetaData(TEXT("HideAlphaChannel"))
105 Если (StructPropertyHandle->GetProperty()->HasMetaData(TEXT("sRGB")))
107   Записывает в sRGBOverride значение StructPropertyHandle->GetProperty()->GetBoolMetaData(TEXT("sRGB"))
110 Объявляет — auto PropertyUtils = StructCustomizationUtils.GetPropertyUtilities();
111 Записывает в bDontUpdateWhileEditing значение PropertyUtils.IsValid() ? PropertyUtils->DontUpdateValueWhileEditing() : false
113 Вызывает FMathStructCustomization::CustomizeHeader(InStructPropertyHandle, InHeaderRow, StructCustomizationUtils)
```

<a id="sym-1026572"></a>

## FColorStructCustomization::MakeHeaderRow

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 117 · function

```
void FColorStructCustomization::MakeHeaderRow(TSharedRef<class IPropertyHandle> & InStructPropertyHandle,FDetailWidgetRow & Row)
```

AST · строки 117–143

```
119 Объявляет — TSharedPtr<SWidget> ColorWidget;
120 Объявляет — float ContentWidth = 125.0f;
122 Объявляет — TWeakPtr<IPropertyHandle> StructWeakHandlePtr = StructPropertyHandle;
124 Если (InStructPropertyHandle->HasMetaData("InlineColorPicker"))
126   Записывает в ColorWidget значение CreateInlineColorPicker(StructWeakHandlePtr)
127   Записывает в ContentWidth значение 492.0f
129 Иначе
131   Записывает в ColorWidget значение CreateColorWidget(StructWeakHandlePtr)
134 Операция — Row.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(ContentWidth) [ ColorWidget.ToSharedRef() ]
```

<a id="sym-1026573"></a>

## FColorStructCustomization::~FColorStructCustomization

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 146 · function

```
FColorStructCustomization::~FColorStructCustomization()
```

AST · строки 146–165

```
148 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
152 Объявляет — const TSharedPtr<SColorPicker> ColorPicker = GetColorPicker();
153 Если (ColorPicker.IsValid() && ColorPickerParentWidget.IsValid())
155   Если (ColorPicker->GetOptionalOwningDetailsView() == ColorPickerParentWidget)
157     Вызывает DestroyColorPicker()
161 Если (TransactionIndex.IsSet() && GEditor)
163   Вызывает GEditor->EndTransaction()
```

<a id="sym-1026574"></a>

## FColorStructCustomization::CreateColorWidget

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 167 · function

```
TSharedRef<SWidget> FColorStructCustomization::CreateColorWidget(TWeakPtr<IPropertyHandle> StructWeakHandlePtr)
```

AST · строки 167–211

```
169 Возвращает SNew(SBox) .Padding(FMargin(0,0,4.0f,0.0f)) .VAlign(VAlign_Center) [ SAssignNew(ColorWidgetBackgroundBorder, SBorder) .Padding(1) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedSolidBackground")) .BorderBackgroundColor(this, &FColorStructCustomization::GetColorWidgetBorderColor) .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SAssignNew(ColorPickerParentWidget, SColorBlock) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .Color(this, &FColorStructCustomization::OnGetColorForColorBlock) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(bIgnoreAlpha ? EColorBlockAlphaDisplayMode::Ignore : EColorBlockAlphaDisplayMode::Separate) .OnMouseButtonDown(this, &FColorStructCustomization::OnMouseButtonDownColorBlock) .Size(FVector2D(70.0f, 20.0f)) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f)) .IsEnabled(this, &FColorStructCustomization::IsValueEnabled, StructWeakHandlePtr) ] + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(SBorder) .Visibility(this, &FColorStructCustomization::GetMultipleValuesTextVisibility) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.MultipleValuesBackground")) .VAlign(VAlign_Center) .ForegroundColor(FAppStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").ForegroundColor) .Padding(FMargin(12.0f, 2.0f)) [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] ]
```

<a id="sym-1026575"></a>

## FColorStructCustomization::GetSortedChildren

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 214 · function

```
void FColorStructCustomization::GetSortedChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,TArray<TSharedRef<IPropertyHandle>> & OutChildren)
```

AST · строки 214–259

```
216 Объявляет — static const FName Red("R");
217 Объявляет — static const FName Green("G");
218 Объявляет — static const FName Blue("B");
219 Объявляет — static const FName Alpha("A");
222 Объявляет — TSharedPtr< IPropertyHandle > ColorProperties[4];
224 Объявляет — uint32 NumChildren;
225 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
227 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
229   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
230   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
232   Если (PropertyName == Red)
234     Записывает в ColorProperties[0] значение ChildHandle
236   Иначе
236     Если (PropertyName == Green)
238       Записывает в ColorProperties[1] значение ChildHandle
240     Иначе
240       Если (PropertyName == Blue)
242         Записывает в ColorProperties[2] значение ChildHandle
244       Иначе
246         Записывает в ColorProperties[3] значение ChildHandle
250 Вызывает OutChildren.Add(ColorProperties[0].ToSharedRef())
251 Вызывает OutChildren.Add(ColorProperties[1].ToSharedRef())
252 Вызывает OutChildren.Add(ColorProperties[2].ToSharedRef())
255 Если (!bIgnoreAlpha && ColorProperties[3].IsValid())
257   Вызывает OutChildren.Add(ColorProperties[3].ToSharedRef())
```

<a id="sym-1026576"></a>

## FColorStructCustomization::GatherSavedPreColorPickerColors

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 261 · function

```
void FColorStructCustomization::GatherSavedPreColorPickerColors()
```

AST · строки 261–282

```
263 Вызывает SavedPreColorPickerColors.Empty()
264 Объявляет — TArray<FString> PerObjectValues;
265 Вызывает StructPropertyHandle->GetPerObjectValues(PerObjectValues)
267 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < PerObjectValues.Num(); ++ObjectIndex)
269   Если (bIsLinearColor)
271     Объявляет — FLinearColor Color;
272     Вызывает Color.InitFromString(PerObjectValues[ObjectIndex])
273     Вызывает SavedPreColorPickerColors.Add(FLinearOrSrgbColor(Color))
275   Иначе
277     Объявляет — FColor Color;
278     Вызывает Color.InitFromString(PerObjectValues[ObjectIndex])
279     Вызывает SavedPreColorPickerColors.Add(FLinearOrSrgbColor(Color))
```

<a id="sym-1026577"></a>

## FColorStructCustomization::CreateColorPicker

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 284 · function

```
void FColorStructCustomization::CreateColorPicker(bool bUseAlpha)
```

AST · строки 284–376

```
286 Записывает в TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("SetColorProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName()))
288 Вызывает GatherSavedPreColorPickerColors()
290 Объявляет — FLinearColor InitialColor;
291 Вызывает GetColorAsLinear(InitialColor)
293 Объявляет — const bool bRefreshOnlyOnOk = bDontUpdateWhileEditing || StructPropertyHandle->HasMetaData("DontUpdateWhileEditing");
294 Объявляет — const bool bOnlyRefreshOnMouseUp = StructPropertyHandle->HasMetaData("OnlyUpdateOnInteractionEnd");
296 Объявляет — FColorPickerArgs PickerArgs;
298 Записывает в PickerArgs.bUseAlpha значение !bIgnoreAlpha
299 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение bOnlyRefreshOnMouseUp
300 Записывает в PickerArgs.bOnlyRefreshOnOk значение bRefreshOnlyOnOk
301 Записывает в PickerArgs.sRGBOverride значение sRGBOverride
302 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
303 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FColorStructCustomization::OnSetColorFromColorPicker)
304 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FColorStructCustomization::OnColorPickerCancelled)
305 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &FColorStructCustomization::OnColorPickerWindowClosed)
306 Записывает в PickerArgs.OnInteractivePickBegin значение FSimpleDelegate::CreateSP(this, &FColorStructCustomization::OnColorPickerInteractiveBegin)
307 Записывает в PickerArgs.OnInteractivePickEnd значение FSimpleDelegate::CreateSP(this, &FColorStructCustomization::OnColorPickerInteractiveEnd)
308 Записывает в PickerArgs.InitialColor значение InitialColor
309 Записывает в PickerArgs.ParentWidget значение ColorPickerParentWidget
310 Записывает в PickerArgs.OptionalOwningDetailsView значение ColorPickerParentWidget
311 Объявляет — FWidgetPath ParentWidgetPath;
312 Если (FSlateApplication::Get().FindPathToWidget(ColorPickerParentWidget.ToSharedRef(), ParentWidgetPath))
314   Записывает в PickerArgs.bOpenAsMenu значение FSlateApplication::Get().FindMenuInWidgetPath(ParentWidgetPath).IsValid()
318 Вызывает OpenColorPicker(PickerArgs)
323 Если (!FCoreUObjectDelegates::OnObjectsReplaced.IsBoundToObject(this))
325   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSPLambda(this, [this](const TMap<UObject*, UObject*>& InOldToNewObjectMap) { const TSharedPtr<SColorPicker> ColorPicker = GetColorPicker(); if (!ColorPicker.IsValid() || !StructPropertyHandle.IsValid() || !ColorPickerParentWidget.IsValid()) { return; } // The picker is a singleton, another color property may have taken it over since we opened ours if (ColorPicker->GetOptionalOwningDetailsView() != ColorPickerParentWidget) { return; } TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); // The details view listens to this same delegate and could run first, detaching our node from the objects it was editing. // Invalid handle or empty/null outer list means that this picker can no longer commit anything... bool bTargetIsGone = !StructPropertyHandle->IsValidHandle() || OuterObjects.IsEmpty(); if (!bTargetIsGone) { for (const UObject* Object : OuterObjects) { if (!Object || InOldToNewObjectMap.Contains(Object)) { bTargetIsGone = true; break; } } } if (bTargetIsGone) { // Clear cached values so they do not get commited on close since object is being replaced. LastPickerColorString.Reset(); SavedPreColorPickerColors.Empty(); // Cancel ongoing transaction since object is being replaced and will soon be invalid. if (TransactionIndex.IsSet()) { GEditor->CancelTransaction(TransactionIndex.Get(0)); TransactionIndex.Reset(); } DestroyColorPicker(); } } )
```

<a id="sym-1026578"></a>

## FColorStructCustomization::CreateColorPicker::__anona0e22fc10102

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 327 · function

```
FColorStructCustomization::CreateColorPicker::__anona0e22fc10102(const TMap<UObject*, UObject*>& InOldToNewObjectMap)
```

Лямбда AST · строки 327–373

```
326 Захват лямбды — [this]
328 Объявляет — const TSharedPtr<SColorPicker> ColorPicker = GetColorPicker();
329 Если (!ColorPicker.IsValid() || !StructPropertyHandle.IsValid() || !ColorPickerParentWidget.IsValid())
331   Завершает вызов без значения
335 Если (ColorPicker->GetOptionalOwningDetailsView() != ColorPickerParentWidget)
337   Завершает вызов без значения
340 Объявляет — TArray<UObject*> OuterObjects;
341 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
345 Объявляет — bool bTargetIsGone = !StructPropertyHandle->IsValidHandle() || OuterObjects.IsEmpty();
346 Если (!bTargetIsGone)
348   Перебор — for (const UObject* Object : OuterObjects)
350     Если (!Object || InOldToNewObjectMap.Contains(Object))
352       Записывает в bTargetIsGone значение true
353       Выходит из ближайшего цикла или switch — break;
358 Если (bTargetIsGone)
361   Вызывает LastPickerColorString.Reset()
362   Вызывает SavedPreColorPickerColors.Empty()
365   Если (TransactionIndex.IsSet())
367     Вызывает GEditor->CancelTransaction(TransactionIndex.Get(0))
368     Вызывает TransactionIndex.Reset()
371   Вызывает DestroyColorPicker()
```

<a id="sym-1026579"></a>

## FColorStructCustomization::CreateInlineColorPicker

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 379 · function

```
TSharedRef<SColorPicker> FColorStructCustomization::CreateInlineColorPicker(TWeakPtr<IPropertyHandle> StructWeakHandlePtr)
```

AST · строки 379–404

```
381 Записывает в TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("SetColorProperty", "Edit {0}"), StructPropertyHandle->GetPropertyDisplayName()))
383 Вызывает GatherSavedPreColorPickerColors()
385 Объявляет — FLinearColor InitialColor;
386 Вызывает GetColorAsLinear(InitialColor)
388 Объявляет — const bool bRefreshOnlyOnOk = /*bDontUpdateWhileEditing ||*/ StructPropertyHandle->HasMetaData("DontUpdateWhileEditing");
389 Объявляет — const bool bOnlyRefreshOnMouseUp = StructPropertyHandle->HasMetaData("OnlyUpdateOnInteractionEnd");
391 Возвращает SNew(SColorPicker) .DisplayInlineVersion(true) .OnlyRefreshOnMouseUp(bOnlyRefreshOnMouseUp) .OnlyRefreshOnOk(bRefreshOnlyOnOk) .DisplayGamma(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))) .OnColorCommitted(FOnLinearColorValueChanged::CreateSP(this, &FColorStructCustomization::OnSetColorFromColorPicker)) .OnColorPickerCancelled(FOnColorPickerCancelled::CreateSP(this, &FColorStructCustomization::OnColorPickerCancelled)) .OnColorPickerWindowClosed(FOnWindowClosed::CreateSP(this, &FColorStructCustomization::OnColorPickerWindowClosed)) .OnInteractivePickBegin(FSimpleDelegate::CreateSP(this, &FColorStructCustomization::OnColorPickerInteractiveBegin)) .OnInteractivePickEnd(FSimpleDelegate::CreateSP(this, &FColorStructCustomization::OnColorPickerInteractiveEnd)) .sRGBOverride(sRGBOverride) .TargetColorAttribute(InitialColor) .IsEnabled(this, &FColorStructCustomization::IsValueEnabled, StructWeakHandlePtr)
```

<a id="sym-1026580"></a>

## FColorStructCustomization::SetLastPickerColorString

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 406 · function

```
void FColorStructCustomization::SetLastPickerColorString(const FLinearColor NewColor)
```

AST · строки 406–418

```
408 Если (bIsLinearColor)
410   Записывает в LastPickerColorString значение NewColor.ToString()
412 Иначе
414   Объявляет — const bool bSRGB = true;
415   Объявляет — FColor NewFColor = NewColor.ToFColor(bSRGB);
416   Записывает в LastPickerColorString значение NewFColor.ToString()
```

<a id="sym-1026581"></a>

## FColorStructCustomization::OnSetColorFromColorPicker

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 420 · function

```
void FColorStructCustomization::OnSetColorFromColorPicker(FLinearColor NewColor)
```

AST · строки 420–432

```
422 Вызывает SetLastPickerColorString(NewColor)
424 Если (!StructPropertyHandle.IsValid() || !StructPropertyHandle->IsValidHandle())
426   Завершает вызов без значения
429 Объявляет — EPropertyValueSetFlags::Type PropertyFlags = EPropertyValueSetFlags::NotTransactable;
430 Обновляет PropertyFlags операцией |= с (bIsInteractive || bIsInBlueprint) ? EPropertyValueSetFlags::InteractiveChange : 0
431 Вызывает StructPropertyHandle->SetValueFromFormattedString(LastPickerColorString, PropertyFlags)
```

<a id="sym-1026582"></a>

## FColorStructCustomization::ConvertToPerObjectColors

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 434 · function

```
TArray<FString> FColorStructCustomization::ConvertToPerObjectColors(const TArray<FLinearOrSrgbColor> & Colors) const
```

AST · строки 434–452

```
436 Объявляет — TArray<FString> PerObjectColors;
438 Цикл — for (int32 ColorIndex = 0; ColorIndex < SavedPreColorPickerColors.Num(); ++ColorIndex)
440   Если (bIsLinearColor)
442     Вызывает PerObjectColors.Add(SavedPreColorPickerColors[ColorIndex].GetLinear().ToString())
444   Иначе
446     Объявляет — FColor Color = SavedPreColorPickerColors[ColorIndex].GetSrgb();
447     Вызывает PerObjectColors.Add(Color.ToString())
451 Возвращает PerObjectColors
```

<a id="sym-1026583"></a>

## FColorStructCustomization::ResetColors

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 454 · function

```
void FColorStructCustomization::ResetColors()
```

AST · строки 454–464

```
456 Объявляет — TArray<FString> PerObjectColors = ConvertToPerObjectColors(SavedPreColorPickerColors);
458 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle() && !PerObjectColors.IsEmpty())
462   Вызывает StructPropertyHandle->SetPerObjectValues(PerObjectColors, EPropertyValueSetFlags::NotTransactable)
```

<a id="sym-1026584"></a>

## FColorStructCustomization::OnColorPickerCancelled

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 466 · function

```
void FColorStructCustomization::OnColorPickerCancelled(FLinearColor OriginalColor)
```

AST · строки 466–478

```
468 Вызывает ResetColors()
469 Вызывает LastPickerColorString.Reset()
471 Если (TransactionIndex.IsSet())
473   Вызывает GEditor->CancelTransaction(TransactionIndex.Get(0))
474   Вызывает TransactionIndex.Reset()
477 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1026585"></a>

## FColorStructCustomization::OnColorPickerWindowClosed

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 480 · function

```
void FColorStructCustomization::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 480–501

```
483 Если (!LastPickerColorString.IsEmpty() && StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
490   Вызывает StructPropertyHandle->SetValueFromFormattedString(LastPickerColorString)
494 Если (TransactionIndex.IsSet())
496   Вызывает GEditor->EndTransaction()
497   Вызывает TransactionIndex.Reset()
500 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1026586"></a>

## FColorStructCustomization::OnColorPickerInteractiveBegin

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 504 · function

```
void FColorStructCustomization::OnColorPickerInteractiveBegin()
```

Выполняет присваивание bIsInteractive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–507

```
506 Записывает в bIsInteractive значение true
```

<a id="sym-1026587"></a>

## FColorStructCustomization::OnColorPickerInteractiveEnd

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 510 · function

```
void FColorStructCustomization::OnColorPickerInteractiveEnd()
```

AST · строки 510–523

```
512 Если (bIsInteractive)
514   Записывает в bIsInteractive значение false
516   Если (!LastPickerColorString.IsEmpty() && StructPropertyHandle.IsValid() && StructPropertyHandle->IsValidHandle())
518     Объявляет — EPropertyValueSetFlags::Type PropertyFlags = EPropertyValueSetFlags::NotTransactable;
519     Обновляет PropertyFlags операцией |= с bIsInBlueprint ? EPropertyValueSetFlags::InteractiveChange : 0
520     Вызывает StructPropertyHandle->SetValueFromFormattedString(LastPickerColorString, PropertyFlags)
```

<a id="sym-1026588"></a>

## FColorStructCustomization::OnGetColorForColorBlock

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 526 · function

```
FLinearColor FColorStructCustomization::OnGetColorForColorBlock() const
```

AST · строки 526–531

```
528 Объявляет — FLinearColor Color;
529 Вызывает GetColorAsLinear(Color)
530 Возвращает Color
```

<a id="sym-1026589"></a>

## FColorStructCustomization::OnGetSlateColorForBlock

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 534 · function

```
FSlateColor FColorStructCustomization::OnGetSlateColorForBlock() const
```

AST · строки 534–539

```
536 Объявляет — FLinearColor Color = OnGetColorForColorBlock();
537 Записывает в Color.A значение 1
538 Возвращает FSlateColor(Color)
```

<a id="sym-1026590"></a>

## FColorStructCustomization::GetColorWidgetBorderColor

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 541 · function

```
FSlateColor FColorStructCustomization::GetColorWidgetBorderColor() const
```

AST · строки 541–546

```
543 Объявляет — static const FSlateColor HoveredColor = FAppStyle::Get().GetSlateColor("Colors.Hover");
544 Объявляет — static const FSlateColor DefaultColor = FAppStyle::Get().GetSlateColor("Colors.InputOutline");
545 Возвращает ColorWidgetBackgroundBorder->IsHovered() ? HoveredColor : DefaultColor
```

<a id="sym-1026591"></a>

## FColorStructCustomization::GetColorAsLinear

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 548 · function

```
FPropertyAccess::Result FColorStructCustomization::GetColorAsLinear(FLinearColor & OutColor) const
```

AST · строки 548–575

```
551 Записывает в OutColor.A значение 1.0f
553 Объявляет — FString StringValue;
554 Объявляет — FPropertyAccess::Result Result = StructPropertyHandle->GetValueAsFormattedString(StringValue);
556 Если (Result == FPropertyAccess::Success)
558   Если (bIsLinearColor)
560     Вызывает OutColor.InitFromString(StringValue)
562   Иначе
564     Объявляет — FColor SrgbColor;
565     Вызывает SrgbColor.InitFromString(StringValue)
566     Записывает в OutColor значение FLinearColor(SrgbColor)
569 Иначе
569   Если (Result == FPropertyAccess::MultipleValues)
571     Записывает в OutColor значение FLinearColor::White
574 Возвращает Result
```

<a id="sym-1026592"></a>

## FColorStructCustomization::GetMultipleValuesTextVisibility

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 578 · function

```
EVisibility FColorStructCustomization::GetMultipleValuesTextVisibility() const
```

AST · строки 578–583

```
580 Объявляет — FLinearColor Color;
581 Объявляет — const FPropertyAccess::Result ValueResult = GetColorAsLinear(Color);
582 Возвращает (ValueResult == FPropertyAccess::MultipleValues) ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1026593"></a>

## FColorStructCustomization::OnMouseButtonDownColorBlock

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 586 · function

```
FReply FColorStructCustomization::OnMouseButtonDownColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 586–604

```
588 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
590   Возвращает FReply::Unhandled()
593 Объявляет — bool CanShowColorPicker = true;
594 Если (StructPropertyHandle.IsValid() && StructPropertyHandle->GetProperty() != nullptr)
596   Записывает в CanShowColorPicker значение !StructPropertyHandle->IsEditConst()
598 Если (CanShowColorPicker)
600   Вызывает CreateColorPicker(true /*bUseAlpha*/)
603 Возвращает FReply::Handled()
```

<a id="sym-1026594"></a>

## FColorStructCustomization::OnOpenFullColorPickerClicked

Source/Editor/DetailCustomizations/Private/ColorStructCustomization.cpp, строка 607 · function

```
FReply FColorStructCustomization::OnOpenFullColorPickerClicked()
```

AST · строки 607–613

```
609 Вызывает CreateColorPicker(true /*bUseAlpha*/)
610 Записывает в bIsInlineColorPickerVisible значение false
612 Возвращает FReply::Handled()
```

<a id="sym-1026595"></a>

## FMaterialIterator::FMaterialIterator

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 52 · function

```
FMaterialIterator::FMaterialIterator(const TArray<TWeakObjectPtr<USceneComponent>> & InSelectedComponents)
```

AST · строки 52–62

```
53 Инициализирует — : SelectedComponents( InSelectedComponents ) , CurMaterial( NULL ) , CurComponent( NULL ) , CurComponentIndex( 0 ) , CurMaterialIndex( -1 ) , bReachedEnd( false )
61 Операция — ++(*this)
```

<a id="sym-1026596"></a>

## FMaterialIterator::operator ++

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 67 · function

```
void FMaterialIterator::operator ++()
```

AST · строки 67–152

```
70 Операция — ++CurMaterialIndex
73 Цикл с условием — while( SelectedComponents.IsValidIndex(CurComponentIndex) )
75   Объявляет — USceneComponent* TestComponent = SelectedComponents[CurComponentIndex].Get();
77   Если ( TestComponent != NULL )
79     Записывает в CurComponent значение TestComponent
80     Объявляет — int32 NumMaterials = 0;
83     Объявляет — UPrimitiveComponent* PrimitiveComp = Cast<UPrimitiveComponent>( CurComponent );
84     Объявляет — UDecalComponent* DecalComponent = (PrimitiveComp ? NULL : Cast<UDecalComponent>( CurComponent ));
85     Объявляет — TArray<FName> MaterialSlotNames;
87     Если ( PrimitiveComp )
89       Если (PrimitiveComp->IsCompiling())
91         Операция — ++CurComponentIndex
92         Переходит к следующей итерации — continue;
95       Записывает в NumMaterials значение PrimitiveComp->GetNumMaterials()
96       Записывает в MaterialSlotNames значение PrimitiveComp->GetMaterialSlotNames()
98     Иначе
98       Если ( DecalComponent )
101         Записывает в NumMaterials значение DecalComponent->GetNumMaterials()
105     Цикл с условием — while( CurMaterialIndex < NumMaterials )
107       Объявляет — UMaterialInterface* Material = NULL;
109       Если ( PrimitiveComp )
111         Записывает в Material значение PrimitiveComp->GetEditorMaterial(CurMaterialIndex)
112         Если (MaterialSlotNames.IsValidIndex(CurMaterialIndex))
114           Записывает в CurMaterialSlotName значение MaterialSlotNames[CurMaterialIndex]
116         Иначе
118           Записывает в CurMaterialSlotName значение FName()
121       Иначе
121         Если ( DecalComponent )
123           Записывает в Material значение DecalComponent->GetMaterial(CurMaterialIndex)
124           Записывает в CurMaterialSlotName значение FName()
127       Записывает в CurMaterial значение Material
134       Завершает вызов без значения
137     Записывает в CurMaterialIndex значение 0
138     Записывает в CurMaterialSlotName значение FName()
141   Операция — ++CurComponentIndex
146 Записывает в CurComponentIndex значение INDEX_NONE
147 Записывает в bReachedEnd значение true
148 Записывает в CurComponent значение NULL
149 Записывает в CurMaterial значение NULL
150 Записывает в CurMaterialIndex значение INDEX_NONE
151 Записывает в CurMaterialSlotName значение FName()
```

<a id="sym-1026597"></a>

## FMaterialIterator::operator bool

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 157 · function

```
FMaterialIterator::operator bool() const
```

Возвращает результат применения оператора ! к bReachedEnd.

Границы Ctags · строки 157–160

```
159 Возвращает !bReachedEnd
```

<a id="sym-1026598"></a>

## FMaterialIterator::GetMaterial

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 165 · function

```
UMaterialInterface * FMaterialIterator::GetMaterial() const
```

AST · строки 165–165

```
165 Возвращает CurMaterial
```

<a id="sym-1026599"></a>

## FMaterialIterator::GetMaterialIndex

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 170 · function

```
int32 FMaterialIterator::GetMaterialIndex() const
```

AST · строки 170–170

```
170 Возвращает CurMaterialIndex
```

<a id="sym-1026600"></a>

## FMaterialIterator::GetMaterialSlotName

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 175 · function

```
FName FMaterialIterator::GetMaterialSlotName() const
```

AST · строки 175–175

```
175 Возвращает CurMaterialSlotName
```

<a id="sym-1026601"></a>

## FMaterialIterator::GetComponent

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 180 · function

```
UActorComponent * FMaterialIterator::GetComponent() const
```

AST · строки 180–180

```
180 Возвращает CurComponent
```

<a id="sym-1026602"></a>

## FComponentMaterialCategory::FComponentMaterialCategory

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 199 · function

```
FComponentMaterialCategory::FComponentMaterialCategory(TArray<TWeakObjectPtr<USceneComponent>> & InSelectedComponents)
```

AST · строки 199–204

```
200 Инициализирует — : SelectedComponents( InSelectedComponents ) , NotifyHook( nullptr ) , MaterialCategory( nullptr )
203 Пустое тело функции.
```

<a id="sym-1026603"></a>

## FComponentMaterialCategory::Create

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 206 · function

```
void FComponentMaterialCategory::Create(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 206–256

```
208 Записывает в NotifyHook значение DetailBuilder.GetPropertyUtilities()->GetNotifyHook()
210 Объявляет — FMaterialListDelegates MaterialListDelegates;
211 Вызывает MaterialListDelegates.OnGetMaterials.BindSP( this, &FComponentMaterialCategory::OnGetMaterialsForView )
212 Вызывает MaterialListDelegates.OnMaterialChanged.BindSP( this, &FComponentMaterialCategory::OnMaterialChanged )
213 Вызывает MaterialListDelegates.OnCanCopyMaterialItem.BindSP( this, &FComponentMaterialCategory::OnCanCopyMaterialItem )
214 Вызывает MaterialListDelegates.OnCopyMaterialItem.BindSP( this, &FComponentMaterialCategory::OnCopyMaterialItem )
215 Вызывает MaterialListDelegates.OnPasteMaterialItem.BindSP(this, &FComponentMaterialCategory::OnPasteMaterialItem)
216 Вызывает MaterialListDelegates.OnGenerateCustomMaterialWidgets.BindSP(this, &FComponentMaterialCategory::OnGenerateWidgetsForMaterial)
219 Объявляет — TArray<FAssetData> MaterialListOwner;
221 Объявляет — TSharedRef<FMaterialList> MaterialList = MakeShareable( new FMaterialList( DetailBuilder, MaterialListDelegates, MaterialListOwner) );
223 Объявляет — bool bAnyMaterialsToDisplay = false;
225 Цикл — for( FMaterialIterator It( SelectedComponents ); It; ++It )
227   Объявляет — UActorComponent* CurrentComponent = It.GetComponent();
229   Если ( !bAnyMaterialsToDisplay )
231     Записывает в bAnyMaterialsToDisplay значение true
232     Выходит из ближайшего цикла или switch — break;
237 Записывает в MaterialCategory значение &DetailBuilder.EditCategory("Materials", FText::GetEmpty(), ECategoryPriority::TypeSpecific )
239 Если (bAnyMaterialsToDisplay)
241   Вызывает MaterialCategory->AddCustomBuilder( MaterialList )
242   Вызывает MaterialCategory->SetCategoryVisibility( bAnyMaterialsToDisplay )
243   Завершает вызов без значения
247 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultMaterialProperties;
248 Вызывает MaterialCategory->GetDefaultProperties(DefaultMaterialProperties)
250 Если (!DefaultMaterialProperties.IsEmpty())
252   Записывает в bAnyMaterialsToDisplay значение true
255 Вызывает MaterialCategory->SetCategoryVisibility( bAnyMaterialsToDisplay )
```

<a id="sym-1026604"></a>

## FComponentMaterialCategory::OnGetMaterialsForView

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 258 · function

```
void FComponentMaterialCategory::OnGetMaterialsForView(IMaterialListBuilder & MaterialList)
```

AST · строки 258–307

```
260 Объявляет — const bool bAllowNullEntries = true;
261 Объявляет — bool bAnyMaterialsToDisplay = false;
264 Цикл — for( FMaterialIterator It( SelectedComponents ); It; ++It )
266   Объявляет — int32 MaterialIndex = It.GetMaterialIndex();
268   Объявляет — UActorComponent* CurrentComponent = It.GetComponent();
270   Если ( CurrentComponent )
272     Объявляет — UMaterialInterface* Material = It.GetMaterial();
274     Объявляет — AActor* Actor = CurrentComponent->GetOwner();
277     Объявляет — const bool bCanBeReplaced = ( CurrentComponent->IsA( UMeshComponent::StaticClass() ) || CurrentComponent->IsA( UTextRenderComponent::StaticClass() ) || CurrentComponent->IsA( ULandscapeComponent::StaticClass() ) );
283     Если ( bAllowNullEntries || Material )
285       Вызывает MaterialList.AddMaterial( MaterialIndex, Material, bCanBeReplaced, CurrentComponent )
286       Записывает в bAnyMaterialsToDisplay значение true
291 Если (bAnyMaterialsToDisplay)
293   Вызывает MaterialCategory->SetCategoryVisibility(true)
294   Завершает вызов без значения
298 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultMaterialProperties;
299 Вызывает MaterialCategory->GetDefaultProperties(DefaultMaterialProperties)
301 Если (!DefaultMaterialProperties.IsEmpty())
303   Записывает в bAnyMaterialsToDisplay значение true
306 Вызывает MaterialCategory->SetCategoryVisibility(bAnyMaterialsToDisplay)
```

<a id="sym-1026605"></a>

## FComponentMaterialCategory::OnMaterialChanged

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 309 · function

```
void FComponentMaterialCategory::OnMaterialChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll)
```

AST · строки 309–488

```
313 Объявляет — bool bShouldMakeTransaction = true;
316 Объявляет — bool bMadeTransaction = false;
319 Объявляет — auto SwapMaterialLambda = []( UActorComponent* InComponent, int32 InElementIndex, UMaterialInterface* InNewMaterial ) { UPrimitiveComponent* PrimitiveComp = Cast<UPrimitiveComponent>( InComponent ); UDecalComponent* DecalComponent = Cast<UDecalComponent>( InComponent ); if( PrimitiveComp ) { PrimitiveComp->SetMaterial( InElementIndex, InNewMaterial ); } else if( DecalComponent ) { DecalComponent->SetMaterial( InElementIndex, InNewMaterial ); } };
334 Операция — struct FObjectAndProperty { UObject* Object; FProperty* PropertyThatChanged; }
339 Объявляет — TArray<FObjectAndProperty> ObjectsThatChanged;
341 Цикл — for( FMaterialIterator It( SelectedComponents ); It; ++It )
343   Объявляет — int32 MaterialIndex = It.GetMaterialIndex();
345   Объявляет — UActorComponent* CurrentComponent = It.GetComponent();
347   Если ( CurrentComponent )
350     Объявляет — bool bCanBeReplaced = ( CurrentComponent->IsA( UMeshComponent::StaticClass() ) || CurrentComponent->IsA( UDecalComponent::StaticClass() ) || CurrentComponent->IsA( UTextRenderComponent::StaticClass() ) || CurrentComponent->IsA( ULandscapeComponent::StaticClass() ) );
356     Объявляет — UMaterialInterface* Material = It.GetMaterial();
358     Если ( bCanBeReplaced && ( Material == PrevMaterial || bReplaceAll ) && It.GetMaterialIndex() == SlotIndex )
362       Если ( bShouldMakeTransaction && !bMadeTransaction )
364         Вызывает GEditor->BeginTransaction( NSLOCTEXT("UnrealEd", "ReplaceComponentUsedMaterial", "Replace component used material") )
366         Записывает в bMadeTransaction значение true
369       Объявляет — FProperty* MaterialProperty = NULL;
370       Объявляет — UObject* EditChangeObject = CurrentComponent;
371       Если ( CurrentComponent->IsA( UMeshComponent::StaticClass() ) )
373         Записывает в MaterialProperty значение FindFProperty<FProperty>( UMeshComponent::StaticClass(), "OverrideMaterials" )
375       Иначе
375         Если ( CurrentComponent->IsA( UDecalComponent::StaticClass() ) )
377           Записывает в MaterialProperty значение FindFProperty<FProperty>( UDecalComponent::StaticClass(), "DecalMaterial" )
379         Иначе
379           Если ( CurrentComponent->IsA( UTextRenderComponent::StaticClass() ) )
381             Записывает в MaterialProperty значение FindFProperty<FProperty>( UTextRenderComponent::StaticClass(), "TextMaterial" )
383           Иначе
383             Если (CurrentComponent->IsA<ULandscapeComponent>() )
385               Записывает в MaterialProperty значение FindFProperty<FProperty>( ALandscapeProxy::StaticClass(), "LandscapeMaterial" )
386               Записывает в EditChangeObject значение CastChecked<ULandscapeComponent>(CurrentComponent)->GetLandscapeProxy()
390       Объявляет — TSharedPtr<FNavigationLockContext> NavUpdateLock;
391       Объявляет — UWorld* World = CurrentComponent->GetWorld();
392       Если ( World )
394         Записывает в NavUpdateLock значение MakeShareable( new FNavigationLockContext(World, ENavigationLockReason::MaterialUpdate) )
398       Объявляет — FEditPropertyChain EditPropertyChain;
399       Вызывает EditPropertyChain.AddHead(MaterialProperty)
400       Вызывает EditPropertyChain.SetActivePropertyNode(MaterialProperty)
402       Вызывает EditChangeObject->PreEditChange(EditPropertyChain)
405       Если ( NotifyHook && MaterialProperty )
407         Вызывает NotifyHook->NotifyPreChange( MaterialProperty )
409       Объявляет — FObjectAndProperty ObjectAndProperty;
410       Записывает в ObjectAndProperty.Object значение EditChangeObject
411       Записывает в ObjectAndProperty.PropertyThatChanged значение MaterialProperty
413       Вызывает ObjectsThatChanged.Add(ObjectAndProperty)
415       Объявляет — FPropertyChangedEvent PropertyChangedEvent(MaterialProperty);
417       Вызывает SwapMaterialLambda( CurrentComponent, It.GetMaterialIndex(), NewMaterial )
420       Если ( !FApp::IsGame() )
422         Объявляет — TArray<UObject*> ComponentArchetypeInstances;
423         Если ( CurrentComponent->HasAnyFlags(RF_ArchetypeObject) )
425           Вызывает CurrentComponent->GetArchetypeInstances(ComponentArchetypeInstances)
427         Иначе
427           Если ( UObject* Outer = CurrentComponent->GetOuter() )
429             Объявляет — TArray<UObject*> OuterArchetypeInstances;
430             Вызывает Outer->GetArchetypeInstances(OuterArchetypeInstances)
431             Перебор — for( auto OuterArchetypeInstance : OuterArchetypeInstances )
433               Если ( UObject* ArchetypeInstance = static_cast<UObject*>(FindObjectWithOuter(OuterArchetypeInstance, CurrentComponent->GetClass(), CurrentComponent->GetFName())) )
435                 Вызывает ComponentArchetypeInstances.Add(ArchetypeInstance)
440         Перебор — for( auto ComponentArchetypeInstance : ComponentArchetypeInstances )
442           Записывает в CurrentComponent значение CastChecked<UActorComponent>( ComponentArchetypeInstance )
443           Если ( CurrentComponent->IsA<ULandscapeComponent>() )
445             Записывает в ComponentArchetypeInstance значение CastChecked<ULandscapeComponent>(CurrentComponent)->GetLandscapeProxy()
449           Объявляет — UWorld* PreviousWorld = World;
450           Записывает в World значение CurrentComponent->GetWorld()
451           Если ( PreviousWorld != World )
453             Записывает в NavUpdateLock значение MakeShareable( new FNavigationLockContext(World, ENavigationLockReason::MaterialUpdate) )
456           Вызывает ComponentArchetypeInstance->PreEditChange( MaterialProperty )
458           Вызывает SwapMaterialLambda( CurrentComponent, It.GetMaterialIndex(), NewMaterial )
460           Вызывает ComponentArchetypeInstance->PostEditChangeProperty( PropertyChangedEvent )
469 Перебор — for( FObjectAndProperty& ObjectData : ObjectsThatChanged)
471   Объявляет — FPropertyChangedEvent PropertyChangeEvent(ObjectData.PropertyThatChanged, EPropertyChangeType::ValueSet);
472   Вызывает ObjectData.Object->PostEditChangeProperty(PropertyChangeEvent)
474   Если (NotifyHook && ObjectData.PropertyThatChanged)
476     Вызывает NotifyHook->NotifyPostChange(PropertyChangeEvent, ObjectData.PropertyThatChanged)
481 Если ( bMadeTransaction )
484   Вызывает GEditor->EndTransaction()
486   Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1026606"></a>

## FComponentMaterialCategory::OnMaterialChanged::__anon786b4e840102

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 320 · function

```
FComponentMaterialCategory::OnMaterialChanged::__anon786b4e840102( UActorComponent* InComponent, int32 InElementIndex, UMaterialInterface* InNewMaterial )
```

Лямбда AST · строки 320–332

```
319 Захват лямбды — []
321 Объявляет — UPrimitiveComponent* PrimitiveComp = Cast<UPrimitiveComponent>( InComponent );
322 Объявляет — UDecalComponent* DecalComponent = Cast<UDecalComponent>( InComponent );
324 Если ( PrimitiveComp )
326   Вызывает PrimitiveComp->SetMaterial( InElementIndex, InNewMaterial )
328 Иначе
328   Если ( DecalComponent )
330     Вызывает DecalComponent->SetMaterial( InElementIndex, InNewMaterial )
```

<a id="sym-1026607"></a>

## FComponentMaterialCategory::OnCopyMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 490 · function

```
void FComponentMaterialCategory::OnCopyMaterialItem(int32 CurrentSlot)
```

AST · строки 490–524

```
495 Если (SelectedComponents.Num() != 1)
497   Завершает вызов без значения
500 Цикл — for (FMaterialIterator It(SelectedComponents); It; ++It)
502   Если (It.GetMaterialIndex() == CurrentSlot)
504     Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
506     Объявляет — const FStaticMaterial StaticMaterial(It.GetMaterial());
507     Вызывает FJsonObjectConverter::UStructToJsonObject(FStaticMaterial::StaticStruct(), &StaticMaterial, RootJsonObject, 0, 0)
509     Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
510     Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
512     Объявляет — FString CopyStr;
513     Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&CopyStr);
514     Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
516     Если (!CopyStr.IsEmpty())
518       Вызывает FPlatformApplicationMisc::ClipboardCopy(*CopyStr)
521     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026608"></a>

## FComponentMaterialCategory::OnCanCopyMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 526 · function

```
bool FComponentMaterialCategory::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

AST · строки 526–554

```
529 Если (SelectedComponents.Num() != 1)
531   Возвращает false
534 Цикл — for (FMaterialIterator It(SelectedComponents); It; ++It)
536   Объявляет — const UActorComponent* CurrentComponent = It.GetComponent();
540   Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(CurrentComponent))
542     Если (CurrentSlot >= PrimitiveComponent->GetNumMaterials())
544       Возвращает false
547   Иначе
547     Если (CurrentComponent->IsA<UDecalComponent>())
549       Возвращает CurrentSlot == 0
553 Возвращает true
```

<a id="sym-1026609"></a>

## FComponentMaterialCategory::OnPasteMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 556 · function

```
void FComponentMaterialCategory::OnPasteMaterialItem(int32 CurrentSlot)
```

AST · строки 556–588

```
559 Если (SelectedComponents.Num() != 1)
561   Завершает вызов без значения
564 Объявляет — FString PastedText;
565 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
567 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
568 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
569 Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
571 Если (RootJsonObject.IsValid())
573   Объявляет — FStaticMaterial TmpStaticMaterial;
574   Вызывает FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FStaticMaterial::StaticStruct(), &TmpStaticMaterial, 0, 0)
575   Объявляет — UMaterialInterface* NewMaterial = TmpStaticMaterial.MaterialInterface;
578   Цикл — for (FMaterialIterator It(SelectedComponents); It; ++It)
580     Если (It.GetMaterialIndex() == CurrentSlot)
582       Объявляет — UMaterialInterface* PreviousMaterial = It.GetMaterial();
583       Вызывает OnMaterialChanged(NewMaterial, PreviousMaterial, CurrentSlot, /* bReplaceAll */ false)
584       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026610"></a>

## FComponentMaterialCategory::OnGenerateWidgetsForMaterial

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 590 · function

```
TSharedRef<SWidget> FComponentMaterialCategory::OnGenerateWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

AST · строки 590–597

```
592 Возвращает SNew(SMaterialSlotWidget, SlotIndex, true) .MaterialName(this, &FComponentMaterialCategory::GetMaterialNameText, SlotIndex) .IsMaterialSlotNameReadOnly(true) .DeleteMaterialSlotVisibility(EVisibility::Collapsed)
```

<a id="sym-1026611"></a>

## FComponentMaterialCategory::GetMaterialNameText

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.cpp, строка 599 · function

```
FText FComponentMaterialCategory::GetMaterialNameText(int32 MaterialIndex) const
```

AST · строки 599–615

```
602 Если (SelectedComponents.Num() != 1)
604   Возвращает FText::FromName(NAME_None)
606 Цикл — for (FMaterialIterator It(SelectedComponents); It; ++It)
608   Если (It.GetMaterialIndex() == MaterialIndex)
610     Возвращает FText::FromName(It.GetMaterialSlotName())
614 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1026612"></a>

## FComponentMaterialCategory::FComponentMaterialCategory

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 27 · prototype

```
FComponentMaterialCategory::FComponentMaterialCategory(TArray<TWeakObjectPtr<USceneComponent>> & InSelectedComponents)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026602)

Комментарий исходника

```
Constructs a category in the details panel for displaying used materials
```

<a id="sym-1026613"></a>

## FComponentMaterialCategory::Create

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 32 · prototype

```
void FComponentMaterialCategory::Create(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026603)

Комментарий исходника

```
Creates the category
```

<a id="sym-1026614"></a>

## FComponentMaterialCategory::OnGetMaterialsForView

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 39 · prototype

```
void FComponentMaterialCategory::OnGetMaterialsForView(class IMaterialListBuilder & OutMaterials)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026604)

Комментарий исходника

```
Called by the material list widget when we need to get new materials for the list

@param OutMaterials	Handle to a material list builder that materials should be added to
```

<a id="sym-1026615"></a>

## FComponentMaterialCategory::OnMaterialChanged

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 49 · prototype

```
void FComponentMaterialCategory::OnMaterialChanged(UMaterialInterface * NewMaterial,UMaterialInterface * PrevMaterial,int32 SlotIndex,bool bReplaceAll)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026605)

Комментарий исходника

```
Called when a user drags a new material over a list item to replace it

@param NewMaterial	The material that should replace the existing material
@param PrevMaterial	The material that should be replaced
@param SlotIndex		The index of the slot on the component where materials should be replaces
@param bReplaceAll	If true all materials in the slot should be replaced not just ones using PrevMaterial
```

<a id="sym-1026616"></a>

## FComponentMaterialCategory::OnCopyMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 56 · prototype

```
void FComponentMaterialCategory::OnCopyMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026607)

Комментарий исходника

```
Called when a user executes the copy command on a material list item

@param CurrentSlot	The slot index that was copied
```

<a id="sym-1026617"></a>

## FComponentMaterialCategory::OnCanCopyMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 64 · prototype

```
bool FComponentMaterialCategory::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026608)

Комментарий исходника

```
Called to determine if the copy command should be enabled for a particular a material list item

@param CurrentSlot	The slot index that was copied
@return	whether this slot index can be copied
```

<a id="sym-1026618"></a>

## FComponentMaterialCategory::OnPasteMaterialItem

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 71 · prototype

```
void FComponentMaterialCategory::OnPasteMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026609)

Комментарий исходника

```
Called when a user executes the paste command on a material list item

@param CurrentSlot	The slot index that was pasted on
```

<a id="sym-1026619"></a>

## FComponentMaterialCategory::OnGenerateWidgetsForMaterial

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 79 · prototype

```
TSharedRef<SWidget> FComponentMaterialCategory::OnGenerateWidgetsForMaterial(UMaterialInterface * Material,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026610)

Комментарий исходника

```
Called by the material list widget to customize the material slot widget

@param Material	The material for the slot widget to be customized
@param SlotIndex The slot index for the slot widget to be customized
```

<a id="sym-1026620"></a>

## FComponentMaterialCategory::IsComponentEditable

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 84 · prototype

```
bool FComponentMaterialCategory::IsComponentEditable(UActorComponent * InComponent) const
```

Комментарий исходника

```
@return true if a component is editable (and visible in the view)
```

<a id="sym-1026621"></a>

## FComponentMaterialCategory::GetMaterialNameText

Source/Editor/DetailCustomizations/Private/ComponentMaterialCategory.h, строка 95 · prototype

```
FText FComponentMaterialCategory::GetMaterialNameText(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026611)

<a id="sym-1026622"></a>

## FComponentReferenceCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 64 · function

```
TSharedRef<IPropertyTypeCustomization> FComponentReferenceCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FComponentReferenceCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MakeShareable( new FComponentReferenceCustomization)
```

<a id="sym-1026623"></a>

## FComponentReferenceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 69 · function

```
void FComponentReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 69–122

```
71 Записывает в PropertyHandle значение InPropertyHandle
73 Вызывает CachedComponent.Reset()
74 Вызывает CachedFirstOuterActor.Reset()
75 Записывает в CachedPropertyAccess значение FPropertyAccess::Fail
77 Записывает в bAllowClear значение false
78 Записывает в bAllowAnyActor значение false
79 Записывает в bUseComponentPicker значение PropertyHandle->HasMetaData(NAME_UseComponentPicker)
80 Записывает в bIsSoftReference значение false
82 Если (bUseComponentPicker)
84   Объявляет — FProperty* Property = InPropertyHandle->GetProperty();
85   Вызывает check(CastField<FStructProperty>(Property) && (FComponentReference::StaticStruct() == CastFieldChecked<const FStructProperty>(Property)->Struct || FSoftComponentReference::StaticStruct() == CastFieldChecked<const FStructProperty>(Property)->Struct))
89   Записывает в bAllowClear значение !(InPropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear)
90   Записывает в bAllowAnyActor значение InPropertyHandle->HasMetaData(NAME_AllowAnyActor)
91   Записывает в bIsSoftReference значение FSoftComponentReference::StaticStruct() == CastFieldChecked<const FStructProperty>(Property)->Struct
93   Вызывает BuildClassFilters()
94   Вызывает BuildComboBox()
96   Вызывает InPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FComponentReferenceCustomization::OnPropertyValueChanged))
98   Вызывает UpdateCachedValues(/*bResetValueIfInvalid*/ false)
100   Вызывает HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ ComponentComboButton.ToSharedRef() ] .IsEnabled(MakeAttributeSP(this, &FComponentReferenceCustomization::CanEdit))
110 Иначе
112   Вызывает HeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ] .IsEnabled(MakeAttributeSP(this, &FComponentReferenceCustomization::CanEdit))
```

<a id="sym-1026624"></a>

## FComponentReferenceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 124 · function

```
void FComponentReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 124–147

```
126 Объявляет — uint32 NumberOfChild;
127 Если (InStructPropertyHandle->GetNumChildren(NumberOfChild) == FPropertyAccess::Success)
129   Цикл — for (uint32 Index = 0; Index < NumberOfChild; ++Index)
131     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = InStructPropertyHandle->GetChildHandle(Index).ToSharedRef();
132     Если (bUseComponentPicker)
134       Вызывает ChildPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FComponentReferenceCustomization::OnPropertyValueChanged))
135       Вызывает StructBuilder.AddProperty(ChildPropertyHandle) .ShowPropertyButtons(true) .IsEnabled(MakeAttributeSP(this, &FComponentReferenceCustomization::CanEditChildren))
139     Иначе
141       Вызывает StructBuilder.AddProperty(ChildPropertyHandle) .ShowPropertyButtons(true) .IsEnabled(MakeAttributeSP(this, &FComponentReferenceCustomization::CanEditChildren))
```

<a id="sym-1026625"></a>

## FComponentReferenceCustomization::BuildClassFilters

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 149 · function

```
void FComponentReferenceCustomization::BuildClassFilters()
```

AST · строки 149–207

```
151 Объявляет — auto AddToClassFilters = [this](const UClass* Class, TArray<const UClass*>& ActorList, TArray<const UClass*>& ComponentList) { if (bAllowAnyActor && Class->IsChildOf(AActor::StaticClass())) { ActorList.Add(Class); } else if (Class->IsChildOf(UActorComponent::StaticClass())) { ComponentList.Add(Class); } };
163 Объявляет — auto ParseClassFilters = [this, AddToClassFilters](const FString& MetaDataString, TArray<const UClass*>& ActorList, TArray<const UClass*>& ComponentList) { if (!MetaDataString.IsEmpty()) { TArray<FString> ClassFilterNames; MetaDataString.ParseIntoArrayWS(ClassFilterNames, TEXT(","), true); for (const FString& ClassName : ClassFilterNames) { UClass* Class = UClass::TryFindTypeSlow<UClass>(ClassName); if (!Class) { Class = LoadObject<UClass>(nullptr, *ClassName); } if (Class) { // If the class is an interface, expand it to be all classes in memory that implement the class. if (Class->HasAnyClassFlags(CLASS_Interface)) { for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt) { UClass* const ClassWithInterface = (*ClassIt); if (ClassWithInterface->ImplementsInterface(Class)) { AddToClassFilters(ClassWithInterface, ActorList, ComponentList); } } } else { AddToClassFilters(Class, ActorList, ComponentList); } } } } };
202 Объявляет — const FString& AllowedClassesFilterString = PropertyHandle->GetMetaData(NAME_AllowedClasses);
203 Вызывает ParseClassFilters(AllowedClassesFilterString, AllowedActorClassFilters, AllowedComponentClassFilters)
205 Объявляет — const FString& DisallowedClassesFilterString = PropertyHandle->GetMetaData(NAME_DisallowedClasses);
206 Вызывает ParseClassFilters(DisallowedClassesFilterString, DisallowedActorClassFilters, DisallowedComponentClassFilters)
```

<a id="sym-1026626"></a>

## FComponentReferenceCustomization::BuildClassFilters::__anonffff2f1f0102

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 152 · function

```
FComponentReferenceCustomization::BuildClassFilters::__anonffff2f1f0102(const UClass* Class, TArray<const UClass*>& ActorList, TArray<const UClass*>& ComponentList)
```

Лямбда AST · строки 152–161

```
151 Захват лямбды — [this]
153 Если (bAllowAnyActor && Class->IsChildOf(AActor::StaticClass()))
155   Вызывает ActorList.Add(Class)
157 Иначе
157   Если (Class->IsChildOf(UActorComponent::StaticClass()))
159     Вызывает ComponentList.Add(Class)
```

<a id="sym-1026627"></a>

## FComponentReferenceCustomization::BuildClassFilters::__anonffff2f1f0202

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 164 · function

```
FComponentReferenceCustomization::BuildClassFilters::__anonffff2f1f0202(const FString& MetaDataString, TArray<const UClass*>& ActorList, TArray<const UClass*>& ComponentList)
```

Лямбда AST · строки 164–199

```
163 Захват лямбды — [this, AddToClassFilters]
165 Если (!MetaDataString.IsEmpty())
167   Объявляет — TArray<FString> ClassFilterNames;
168   Вызывает MetaDataString.ParseIntoArrayWS(ClassFilterNames, TEXT(","), true)
170   Перебор — for (const FString& ClassName : ClassFilterNames)
172     Объявляет — UClass* Class = UClass::TryFindTypeSlow<UClass>(ClassName);
173     Если (!Class)
175       Записывает в Class значение LoadObject<UClass>(nullptr, *ClassName)
178     Если (Class)
181       Если (Class->HasAnyClassFlags(CLASS_Interface))
183         Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
185           Объявляет — UClass* const ClassWithInterface = (*ClassIt);
186           Если (ClassWithInterface->ImplementsInterface(Class))
188             Вызывает AddToClassFilters(ClassWithInterface, ActorList, ComponentList)
192       Иначе
194         Вызывает AddToClassFilters(Class, ActorList, ComponentList)
```

<a id="sym-1026628"></a>

## FComponentReferenceCustomization::BuildComboBox

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 209 · function

```
void FComponentReferenceCustomization::BuildComboBox()
```

AST · строки 209–342

```
211 Объявляет — TAttribute<bool> IsEnabledAttribute(this, &FComponentReferenceCustomization::CanEdit);
212 Объявляет — TAttribute<FText> TooltipAttribute;
214 Объявляет — TArray<UObject*> ObjectList;
215 Вызывает PropertyHandle->GetOuterObjects(ObjectList)
217 Если (PropertyHandle->GetMetaDataProperty()->HasAnyPropertyFlags(CPF_EditConst | CPF_DisableEditOnTemplate))
221   Если (ObjectList.Num() == 0)
223     Вызывает IsEnabledAttribute.Set(false)
224     Вызывает TooltipAttribute.Set(LOCTEXT("VariableHasDisableEditOnTemplate", "Editing this value in structure's defaults is not allowed"))
226   Иначе
229     Перебор — for (const UObject* Obj : ObjectList)
231       Если (Obj->IsTemplate() && !Obj->IsA<ALevelScriptActor>())
233         Вызывает IsEnabledAttribute.Set(false)
234         Вызывает TooltipAttribute.Set(LOCTEXT("VariableHasDisableEditOnTemplateTooltip", "Editing this value in a Class Default Object is not allowed"))
235         Выходит из ближайшего цикла или switch — break;
242 Если (IsEnabledAttribute.Get())
244   Перебор — for (const UObject* Obj : ObjectList)
246     Если (const UClass* Class = Obj->GetClass())
248       Если (Class->GetBoolMetaDataHierarchical(NAME_DisallowLevelActorReference))
250         Вызывает IsEnabledAttribute.Set(false)
251         Вызывает TooltipAttribute.Set(LOCTEXT("ObjectDisallowLevelActorReference", "Object doesn't allow level actor reference"))
252         Выходит из ближайшего цикла или switch — break;
258 Объявляет — TSharedRef<SVerticalBox> ObjectContent = SNew(SVerticalBox);
259 Если (bAllowAnyActor)
261   Операция — ObjectContent->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &FComponentReferenceCustomization::GetActorIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FComponentReferenceCustomization::OnGetActorName) ] ]
284 Операция — ObjectContent->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &FComponentReferenceCustomization::GetComponentIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ // Show the name of the asset or actor SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FComponentReferenceCustomization::OnGetComponentName) ] ]
306 Объявляет — TSharedRef<SHorizontalBox> ComboButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FComponentReferenceCustomization::GetStatusIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ ObjectContent ];
321 Записывает в ComponentComboButton значение SNew(SComboButton) .ToolTipText(TooltipAttribute) .OnGetMenuContent(this, &FComponentReferenceCustomization::OnGetMenuContent) .OnMenuOpenChanged(this, &FComponentReferenceCustomization::OnMenuOpenChanged) .IsEnabled(IsEnabledAttribute) .ContentPadding(0.0f) .ButtonContent() [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FComponentReferenceCustomization::OnGetComboContentWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(LOCTEXT("MultipleValuesText", "<multiple values>")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SWidgetSwitcher::Slot() [ ComboButtonContent ] ]
```

<a id="sym-1026629"></a>

## FComponentReferenceCustomization::GetFirstOuterActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 345 · function

```
AActor * FComponentReferenceCustomization::GetFirstOuterActor() const
```

AST · строки 345–376

```
347 Объявляет — TArray<UObject*> ObjectList;
348 Вызывает PropertyHandle->GetOuterObjects(ObjectList)
349 Перебор — for (UObject* Obj : ObjectList)
351   Цикл с условием — while (Obj)
353     Если (AActor* Actor = Cast<AActor>(Obj))
355       Возвращает Actor
357     Если (UActorComponent* Component = Cast<UActorComponent>(Obj))
359       Если (Component->HasAnyFlags(RF_ArchetypeObject))
361         Если (UClass* OuterClass = Cast<UClass>(Component->GetOuter()))
363           Возвращает Cast<AActor>(OuterClass->GetDefaultObject())
367       Если (Component->GetOwner())
369         Возвращает Component->GetOwner()
372     Записывает в Obj значение Obj->GetOuter()
375 Возвращает nullptr
```

<a id="sym-1026630"></a>

## FComponentReferenceCustomization::SetValue

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 378 · function

```
void FComponentReferenceCustomization::SetValue(const FComponentReference & Value)
```

AST · строки 378–405

```
380 Вызывает ComponentComboButton->SetIsOpen(false)
382 Объявляет — const bool bIsEmpty = Value == FComponentReference();
383 Объявляет — const bool bAllowedToSetBasedOnFilter = IsComponentReferenceValid(Value);
384 Если (bIsEmpty || bAllowedToSetBasedOnFilter)
386   Объявляет — FString TextValue;
387   Если (bIsSoftReference)
389     Объявляет — FSoftComponentReference SoftValue;
390     Если (Value.OtherActor.IsValid())
392       Записывает в SoftValue.OtherActor значение Value.OtherActor.Get()
393       Записывает в SoftValue.ComponentProperty значение Value.ComponentProperty
394       Записывает в SoftValue.PathToComponent значение Value.PathToComponent
396     Вызывает CastFieldChecked<const FStructProperty>(PropertyHandle->GetProperty())->Struct->ExportText(TextValue, &SoftValue, &SoftValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
397     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(TextValue) == FPropertyAccess::Result::Success)
399   Иначе
401     Вызывает CastFieldChecked<const FStructProperty>(PropertyHandle->GetProperty())->Struct->ExportText(TextValue, &Value, &Value, nullptr, EPropertyPortFlags::PPF_None, nullptr)
402     Вызывает ensure(PropertyHandle->SetValueFromFormattedString(TextValue) == FPropertyAccess::Result::Success)
```

<a id="sym-1026631"></a>

## FComponentReferenceCustomization::GetValue

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 407 · function

```
FPropertyAccess::Result FComponentReferenceCustomization::GetValue(FComponentReference & OutValue) const
```

AST · строки 407–465

```
411 Если (UE::IsSavingPackage() || IsGarbageCollecting())
413   Возвращает FPropertyAccess::Fail
416 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
417 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
419   Объявляет — TArray<void*> RawData;
420   Вызывает PropertyHandle->AccessRawData(RawData)
421   Объявляет — UActorComponent* CurrentComponent = nullptr;
422   Объявляет — AActor* CurrentActor = CachedFirstOuterActor.Get();
423   Перебор — for (const void* RawPtr : RawData)
425     Если (RawPtr)
427       Объявляет — FComponentReference ThisReference;
428       Если (bIsSoftReference)
430         Объявляет — FSoftComponentReference SoftReference = *reinterpret_cast<const FSoftComponentReference*>(RawPtr);
431         Если (SoftReference.OtherActor.IsValid())
433           Записывает в ThisReference.OtherActor значение SoftReference.OtherActor.Get()
434           Записывает в ThisReference.ComponentProperty значение SoftReference.ComponentProperty
435           Записывает в ThisReference.PathToComponent значение SoftReference.PathToComponent
438       Иначе
440         Записывает в ThisReference значение *reinterpret_cast<const FComponentReference*>(RawPtr)
442       Если (Result == FPropertyAccess::Success)
444         Если (ThisReference.GetComponent(CurrentActor) != CurrentComponent)
446           Записывает в Result значение FPropertyAccess::MultipleValues
447           Выходит из ближайшего цикла или switch — break;
450       Иначе
452         Записывает в OutValue значение ThisReference
453         Записывает в CurrentComponent значение OutValue.GetComponent(CurrentActor)
454         Записывает в Result значение FPropertyAccess::Success
457     Иначе
457       Если (Result == FPropertyAccess::Success)
459         Записывает в Result значение FPropertyAccess::MultipleValues
460         Выходит из ближайшего цикла или switch — break;
464 Возвращает Result
```

<a id="sym-1026632"></a>

## FComponentReferenceCustomization::IsComponentReferenceValid

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 467 · function

```
bool FComponentReferenceCustomization::IsComponentReferenceValid(const FComponentReference & Value) const
```

AST · строки 467–518

```
469 Если (!bAllowAnyActor && Value.OtherActor.IsValid())
471   Возвращает false
474 Объявляет — AActor* CachedActor = CachedFilterActor.Get();
475 Если (UActorComponent* NewComponent = Value.GetComponent(CachedActor))
477   Если (!IsFilteredComponent(NewComponent))
479     Возвращает false
483   Если (bAllowAnyActor)
485     Если (NewComponent->GetOwner() == nullptr)
487       Возвращает false
491     Объявляет — TArray<UObject*> ObjectList;
492     Вызывает PropertyHandle->GetOuterObjects(ObjectList)
495     Перебор — for (UObject* Obj : ObjectList)
497       Объявляет — AActor* Actor = Cast<AActor>(Obj);
498       Если (Actor == nullptr)
500         Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Obj))
502           Записывает в Actor значение ActorComponent->GetOwner()
506       Если (Actor)
508         Если (NewComponent->GetOwner()->GetLevel() != Actor->GetLevel())
510           Возвращает false
517 Возвращает true
```

<a id="sym-1026633"></a>

## FComponentReferenceCustomization::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 520 · function

```
void FComponentReferenceCustomization::OnPropertyValueChanged()
```

Передаёт управление UpdateCachedValues с аргументами /*bResetValueIfInvalid*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает UpdateCachedValues(/*bResetValueIfInvalid*/ true)
```

<a id="sym-1026634"></a>

## FComponentReferenceCustomization::UpdateCachedValues

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 525 · function

```
void FComponentReferenceCustomization::UpdateCachedValues(bool bResetValueIfInvalid)
```

AST · строки 525–558

```
527 Вызывает CachedComponent.Reset()
528 Записывает в CachedFirstOuterActor значение GetFirstOuterActor()
529 Записывает в CachedFilterActor значение CachedFirstOuterActor
530 Объявляет — UWorld* PickerWorld = nullptr;
531 Вызывает RedirectActorToBPPreviewActor(CachedFilterActor, PickerWorld)
533 Объявляет — FComponentReference TmpComponentReference;
534 Записывает в CachedPropertyAccess значение GetValue(TmpComponentReference)
535 Если (CachedPropertyAccess != FPropertyAccess::Success)
537   Завершает вызов без значения
542 Если (TmpComponentReference.PathToComponent.IsEmpty() && TmpComponentReference.ComponentProperty == NAME_None && TmpComponentReference.OverrideComponent.IsExplicitlyNull())
546   Завершает вызов без значения
549 Записывает в CachedComponent значение TmpComponentReference.GetComponent(CachedFilterActor.Get())
550 Если (!IsComponentReferenceValid(TmpComponentReference))
552   Вызывает CachedComponent.Reset()
553   Если (bResetValueIfInvalid && !(TmpComponentReference == FComponentReference()))
555     Вызывает SetValue(FComponentReference())
```

<a id="sym-1026635"></a>

## FComponentReferenceCustomization::GetCachedComponent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 560 · function

```
UActorComponent * FComponentReferenceCustomization::GetCachedComponent() const
```

AST · строки 560–568

```
562 Объявляет — UActorComponent* Component = CachedComponent.Get();
563 Если (Component == nullptr)
565   Вызывает const_cast<FComponentReferenceCustomization*>(this)->UpdateCachedValues(false)
567 Возвращает CachedComponent.Get()
```

<a id="sym-1026636"></a>

## FComponentReferenceCustomization::OnGetComboContentWidgetIndex

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 570 · function

```
int32 FComponentReferenceCustomization::OnGetComboContentWidgetIndex() const
```

AST · строки 570–579

```
572 Выбор ветви — switch (CachedPropertyAccess)
574   Ветка FPropertyAccess::MultipleValues
574     Возвращает 0
575   Ветка FPropertyAccess::Success
576   Ветка default
577     Возвращает 1
```

<a id="sym-1026637"></a>

## FComponentReferenceCustomization::CanEdit

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 581 · function

```
bool FComponentReferenceCustomization::CanEdit() const
```

AST · строки 581–584

```
583 Возвращает PropertyHandle.IsValid() ? !PropertyHandle->IsEditConst() : true
```

<a id="sym-1026638"></a>

## FComponentReferenceCustomization::CanEditChildren

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 586 · function

```
bool FComponentReferenceCustomization::CanEditChildren() const
```

AST · строки 586–589

```
588 Возвращает CanEdit() && (!bUseComponentPicker || !CachedFirstOuterActor.IsValid())
```

<a id="sym-1026639"></a>

## FComponentReferenceCustomization::GetActorIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 591 · function

```
const FSlateBrush * FComponentReferenceCustomization::GetActorIcon() const
```

AST · строки 591–601

```
593 Если (UActorComponent* Component = GetCachedComponent())
595   Если (AActor* Owner = Component->GetOwner())
597     Возвращает FSlateIconFinder::FindIconBrushForClass(Owner->GetClass())
600 Возвращает FSlateIconFinder::FindIconBrushForClass(AActor::StaticClass())
600 Операция — ;
```

<a id="sym-1026640"></a>

## FComponentReferenceCustomization::OnGetActorName

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 603 · function

```
FText FComponentReferenceCustomization::OnGetActorName() const
```

AST · строки 603–613

```
605 Если (UActorComponent* Component = GetCachedComponent())
607   Если (AActor* Owner = Component->GetOwner())
609     Возвращает FText::AsCultureInvariant(Owner->GetActorLabel())
612 Возвращает LOCTEXT("NoActor", "None")
```

<a id="sym-1026641"></a>

## FComponentReferenceCustomization::GetComponentIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 615 · function

```
const FSlateBrush * FComponentReferenceCustomization::GetComponentIcon() const
```

AST · строки 615–622

```
617 Если (const UActorComponent* ActorComponent = GetCachedComponent())
619   Возвращает FSlateIconFinder::FindIconBrushForClass(ActorComponent->GetClass())
621 Возвращает FSlateIconFinder::FindIconBrushForClass(UActorComponent::StaticClass())
```

<a id="sym-1026642"></a>

## FComponentReferenceCustomization::OnGetComponentName

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 624 · function

```
FText FComponentReferenceCustomization::OnGetComponentName() const
```

AST · строки 624–645

```
626 Если (CachedPropertyAccess == FPropertyAccess::Success)
628   Если (UActorComponent* ActorComponent = GetCachedComponent())
630     Объявляет — const FName ComponentName = FComponentEditorUtils::FindVariableNameGivenComponentInstance(ActorComponent);
631     Объявляет — const bool bIsArrayVariable = !ComponentName.IsNone() && ActorComponent->GetOwner() != nullptr && FindFProperty<FArrayProperty>(ActorComponent->GetOwner()->GetClass(), ComponentName);
633     Если (!ComponentName.IsNone() && !bIsArrayVariable)
635       Возвращает FText::FromName(ComponentName)
637     Возвращает FText::AsCultureInvariant(ActorComponent->GetName())
640 Иначе
640   Если (CachedPropertyAccess == FPropertyAccess::MultipleValues)
642     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
644 Возвращает LOCTEXT("NoComponent", "None")
```

<a id="sym-1026643"></a>

## FComponentReferenceCustomization::GetStatusIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 647 · function

```
const FSlateBrush * FComponentReferenceCustomization::GetStatusIcon() const
```

AST · строки 647–656

```
649 Объявляет — static FSlateNoResource EmptyBrush = FSlateNoResource();
651 Если (CachedPropertyAccess == FPropertyAccess::Fail)
653   Возвращает FAppStyle::GetBrush("Icons.Error")
655 Возвращает &EmptyBrush
```

<a id="sym-1026644"></a>

## FComponentReferenceCustomization::RedirectActorToBPPreviewActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 658 · function

```
bool FComponentReferenceCustomization::RedirectActorToBPPreviewActor(TWeakObjectPtr<AActor> & InOutActor,UWorld * & OutWorld) const
```

AST · строки 658–686

```
660 Объявляет — bool bShowTransient = false;
661 Если (AActor* Actor = InOutActor.Get())
663   Если (Actor->HasAnyFlags(RF_ArchetypeObject))
665     Если (UBlueprint* Blueprint = Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy))
667       Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
668       Перебор — for (TSharedRef<IBlueprintEditor>& EditorInterface : BlueprintEditorModule.GetBlueprintEditors())
670         Объявляет — TSharedRef<FBlueprintEditor> Editor = StaticCastSharedRef<FBlueprintEditor>(EditorInterface);
671         Если (Editor->GetBlueprintObj() == Blueprint)
673           Если (AActor* PreviewActor = Editor->GetPreviewActor())
675             Записывает в InOutActor значение PreviewActor
676             Записывает в OutWorld значение PreviewActor->GetWorld()
677             Записывает в bShowTransient значение true
679           Выходит из ближайшего цикла или switch — break;
685 Возвращает bShowTransient
```

<a id="sym-1026645"></a>

## FComponentReferenceCustomization::OnGetMenuContent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 688 · function

```
TSharedRef<SWidget> FComponentReferenceCustomization::OnGetMenuContent()
```

AST · строки 688–705

```
690 Объявляет — UActorComponent* InitialComponent = CachedComponent.Get();
693 Записывает в CachedFilterActor значение CachedFirstOuterActor
694 Объявляет — UWorld* PickerWorld = nullptr;
695 Объявляет — bool bShowTransient = RedirectActorToBPPreviewActor(CachedFilterActor, PickerWorld);
697 Возвращает PropertyCustomizationHelpers::MakeComponentPickerWithMenu(InitialComponent , bAllowClear , FOnShouldFilterActor::CreateSP(this, &FComponentReferenceCustomization::IsFilteredActor) , FOnShouldFilterComponent::CreateSP(this, &FComponentReferenceCustomization::IsFilteredComponent) , FOnComponentSelected::CreateSP(this, &FComponentReferenceCustomization::OnComponentSelected) , FSimpleDelegate::CreateSP(this, &FComponentReferenceCustomization::CloseComboButton) , PickerWorld , bShowTransient)
```

<a id="sym-1026646"></a>

## FComponentReferenceCustomization::OnMenuOpenChanged

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 707 · function

```
void FComponentReferenceCustomization::OnMenuOpenChanged(bool bOpen)
```

AST · строки 707–713

```
709 Если (!bOpen)
711   Вызывает ComponentComboButton->SetMenuContent(SNullWidget::NullWidget)
```

<a id="sym-1026647"></a>

## FComponentReferenceCustomization::IsFilteredActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 715 · function

```
bool FComponentReferenceCustomization::IsFilteredActor(const AActor * const Actor) const
```

AST · строки 715–718

```
717 Возвращает bAllowAnyActor || Actor == CachedFilterActor.Get()
```

<a id="sym-1026648"></a>

## FComponentReferenceCustomization::IsFilteredComponent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 720 · function

```
bool FComponentReferenceCustomization::IsFilteredComponent(const UActorComponent * const Component) const
```

AST · строки 720–732

```
722 Объявляет — const USceneComponent* SceneComp = Cast<USceneComponent>(Component);
723 Объявляет — const USceneComponent* ParentSceneComp = SceneComp != nullptr ? SceneComp->GetAttachParent() : nullptr;
724 Объявляет — const AActor* FilterActor = CachedFilterActor.Get();
726 Возвращает Component->GetOwner() && (bAllowAnyActor || Component->GetOwner() == FilterActor) && (!bAllowAnyActor || (FilterActor && Component->GetOwner()->GetLevel() == FilterActor->GetLevel())) && FComponentEditorUtils::CanEditComponentInstance(Component, SceneComp, false) && IsFilteredObject(Component, AllowedComponentClassFilters, DisallowedComponentClassFilters) && IsFilteredObject(Component->GetOwner(), AllowedActorClassFilters, DisallowedActorClassFilters)
```

<a id="sym-1026649"></a>

## FComponentReferenceCustomization::IsFilteredObject

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 734 · function

```
bool FComponentReferenceCustomization::IsFilteredObject(const UObject * const Object,const TArray<const UClass * > & AllowedFilters,const TArray<const UClass * > & DisallowedFilters)
```

AST · строки 734–767

```
736 Объявляет — bool bAllowedToSetBasedOnFilter = true;
738 Объявляет — const UClass* ObjectClass = Object->GetClass();
739 Если (AllowedFilters.Num() > 0)
741   Записывает в bAllowedToSetBasedOnFilter значение false
742   Перебор — for (const UClass* AllowedClass : AllowedFilters)
744     Объявляет — const bool bAllowedClassIsInterface = AllowedClass->HasAnyClassFlags(CLASS_Interface);
745     Если (ObjectClass->IsChildOf(AllowedClass) || (bAllowedClassIsInterface && ObjectClass->ImplementsInterface(AllowedClass)))
747       Записывает в bAllowedToSetBasedOnFilter значение true
748       Выходит из ближайшего цикла или switch — break;
753 Если (DisallowedFilters.Num() > 0 && bAllowedToSetBasedOnFilter)
755   Перебор — for (const UClass* DisallowedClass : DisallowedFilters)
757     Объявляет — const bool bDisallowedClassIsInterface = DisallowedClass->HasAnyClassFlags(CLASS_Interface);
758     Если (ObjectClass->IsChildOf(DisallowedClass) || (bDisallowedClassIsInterface && ObjectClass->ImplementsInterface(DisallowedClass)))
760       Записывает в bAllowedToSetBasedOnFilter значение false
761       Выходит из ближайшего цикла или switch — break;
766 Возвращает bAllowedToSetBasedOnFilter
```

<a id="sym-1026650"></a>

## FComponentReferenceCustomization::OnComponentSelected

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 769 · function

```
void FComponentReferenceCustomization::OnComponentSelected(const UActorComponent * InComponent)
```

AST · строки 769–775

```
771 Вызывает ComponentComboButton->SetIsOpen(false)
773 Объявляет — FComponentReference ComponentReference = FComponentEditorUtils::MakeComponentReference(CachedFilterActor.Get(), InComponent);
774 Вызывает SetValue(ComponentReference)
```

<a id="sym-1026651"></a>

## FComponentReferenceCustomization::CloseComboButton

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.cpp, строка 777 · function

```
void FComponentReferenceCustomization::CloseComboButton()
```

Передаёт управление ComponentComboButton->SetIsOpen с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 777–780

```
779 Вызывает ComponentComboButton->SetIsOpen(false)
```

<a id="sym-1026652"></a>

## FComponentReferenceCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FComponentReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026622)

Комментарий исходника

```
Makes a new instance of this customization for a specific detail view requesting it
```

<a id="sym-1026653"></a>

## FComponentReferenceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 32 · prototype

```
void FComponentReferenceCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026623)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026654"></a>

## FComponentReferenceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 33 · prototype

```
void FComponentReferenceCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026624)

<a id="sym-1026655"></a>

## FComponentReferenceCustomization::BuildClassFilters

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 37 · prototype

```
void FComponentReferenceCustomization::BuildClassFilters()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026625)

Комментарий исходника

```
From the property metadata, build the list of allowed and disallowed class.
```

<a id="sym-1026656"></a>

## FComponentReferenceCustomization::BuildComboBox

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 40 · prototype

```
void FComponentReferenceCustomization::BuildComboBox()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026628)

Комментарий исходника

```
Build the combobox widget.
```

<a id="sym-1026657"></a>

## FComponentReferenceCustomization::GetFirstOuterActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 46 · prototype

```
AActor * FComponentReferenceCustomization::GetFirstOuterActor() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026629)

Комментарий исходника

```
From the Detail panel outer hierarchy, find the first actor or component owner we find.
This is use in case we want only component on the Self actor and to check if we did a cross-level reference.
```

<a id="sym-1026658"></a>

## FComponentReferenceCustomization::SetValue

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 52 · prototype

```
void FComponentReferenceCustomization::SetValue(const FComponentReference & Value)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026630)

Комментарий исходника

```
Set the value of the asset referenced by this property editor.
Will set the underlying property handle if there is one.
```

<a id="sym-1026659"></a>

## FComponentReferenceCustomization::GetValue

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 55 · prototype

```
FPropertyAccess::Result FComponentReferenceCustomization::GetValue(FComponentReference & OutValue) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026631)

Комментарий исходника

```
Get the value referenced by this widget.
```

<a id="sym-1026660"></a>

## FComponentReferenceCustomization::IsComponentReferenceValid

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 58 · prototype

```
bool FComponentReferenceCustomization::IsComponentReferenceValid(const FComponentReference & Value) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026632)

Комментарий исходника

```
Is the Value valid
```

<a id="sym-1026661"></a>

## FComponentReferenceCustomization::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 61 · prototype

```
void FComponentReferenceCustomization::OnPropertyValueChanged()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026633)

Комментарий исходника

```
Callback when the property value changed.
```

<a id="sym-1026662"></a>

## FComponentReferenceCustomization::OnGetComboContentWidgetIndex

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 68 · prototype

```
int32 FComponentReferenceCustomization::OnGetComboContentWidgetIndex() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026636)

Комментарий исходника

```
Return 0, if we have multiple values to edit.
Return 1, if we display the widget normally.
```

<a id="sym-1026663"></a>

## FComponentReferenceCustomization::CanEdit

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 70 · prototype

```
bool FComponentReferenceCustomization::CanEdit() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026637)

<a id="sym-1026664"></a>

## FComponentReferenceCustomization::CanEditChildren

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 71 · prototype

```
bool FComponentReferenceCustomization::CanEditChildren() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026638)

<a id="sym-1026665"></a>

## FComponentReferenceCustomization::GetActorIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 73 · prototype

```
const FSlateBrush * FComponentReferenceCustomization::GetActorIcon() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026639)

<a id="sym-1026666"></a>

## FComponentReferenceCustomization::OnGetActorName

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 74 · prototype

```
FText FComponentReferenceCustomization::OnGetActorName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026640)

<a id="sym-1026667"></a>

## FComponentReferenceCustomization::GetComponentIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 75 · prototype

```
const FSlateBrush * FComponentReferenceCustomization::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026641)

<a id="sym-1026668"></a>

## FComponentReferenceCustomization::OnGetComponentName

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 76 · prototype

```
FText FComponentReferenceCustomization::OnGetComponentName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026642)

<a id="sym-1026669"></a>

## FComponentReferenceCustomization::GetStatusIcon

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 77 · prototype

```
const FSlateBrush * FComponentReferenceCustomization::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026643)

<a id="sym-1026670"></a>

## FComponentReferenceCustomization::OnGetMenuContent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 83 · prototype

```
TSharedRef<SWidget> FComponentReferenceCustomization::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026645)

Комментарий исходника

```
Get the content to be displayed in the asset/actor picker menu
@returns the widget for the menu content
```

<a id="sym-1026671"></a>

## FComponentReferenceCustomization::OnMenuOpenChanged

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 89 · prototype

```
void FComponentReferenceCustomization::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026646)

Комментарий исходника

```
Called when the asset menu is closed, we handle this to force the destruction of the asset menu to
ensure any settings the user set are saved.
```

<a id="sym-1026672"></a>

## FComponentReferenceCustomization::IsFilteredActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 94 · prototype

```
bool FComponentReferenceCustomization::IsFilteredActor(const AActor * const Actor) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026647)

Комментарий исходника

```
Returns whether the actor/component should be filtered out from selection.
```

<a id="sym-1026673"></a>

## FComponentReferenceCustomization::IsFilteredComponent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 95 · prototype

```
bool FComponentReferenceCustomization::IsFilteredComponent(const UActorComponent * const Component) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026648)

<a id="sym-1026674"></a>

## FComponentReferenceCustomization::IsFilteredObject

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 96 · prototype

```
bool FComponentReferenceCustomization::IsFilteredObject(const UObject * const Object,const TArray<const UClass * > & AllowedFilters,const TArray<const UClass * > & DisallowedFilters)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026649)

<a id="sym-1026675"></a>

## FComponentReferenceCustomization::OnComponentSelected

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 102 · prototype

```
void FComponentReferenceCustomization::OnComponentSelected(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026650)

Комментарий исходника

```
Delegate for handling selection in the scene outliner.
@param	InActor	The chosen component
```

<a id="sym-1026676"></a>

## FComponentReferenceCustomization::CloseComboButton

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 107 · prototype

```
void FComponentReferenceCustomization::CloseComboButton()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026651)

Комментарий исходника

```
Closes the combo button.
```

<a id="sym-1026677"></a>

## FComponentReferenceCustomization::UpdateCachedValues

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 114 · prototype

```
void FComponentReferenceCustomization::UpdateCachedValues(bool bResetValueIfInvalid)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026634)

Комментарий исходника

```
Updates CachedFirstOuterActor, CachedComponent, and CachedPropertyAccess
@param bResetValueIfInvalid If true and the resulting component doesn't match the filters, do
 a SetValue call to reset the reference to null.
```

<a id="sym-1026678"></a>

## FComponentReferenceCustomization::RedirectActorToBPPreviewActor

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 117 · prototype

```
bool FComponentReferenceCustomization::RedirectActorToBPPreviewActor(TWeakObjectPtr<AActor> & InOutActor,UWorld * & OutWorld) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026644)

Комментарий исходника

```
Redirects the found actor to a BP preview actor to be able to choose components in a BP editor context
```

<a id="sym-1026679"></a>

## FComponentReferenceCustomization::GetCachedComponent

Source/Editor/DetailCustomizations/Private/ComponentReferenceCustomization.h, строка 120 · prototype

```
UActorComponent * FComponentReferenceCustomization::GetCachedComponent() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026635)

Комментарий исходника

```
Gets (or updates) the cached component
```

<a id="sym-1026680"></a>

## FScopedSwitchWorldForObject::FScopedSwitchWorldForObject

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 93 · function

```
FScopedSwitchWorldForObject::FScopedSwitchWorldForObject(UObject * Object)
```

AST · строки 93–107

```
94 Инициализирует — : PrevWorld( NULL )
96 Объявляет — bool bRequiresPlayWorld = false;
97 Если ( GUnrealEd->PlayWorld && !GIsPlayInEditorWorld )
99   Объявляет — UPackage* ObjectPackage = Object->GetOutermost();
100   Записывает в bRequiresPlayWorld значение ObjectPackage->HasAnyPackageFlags(PKG_PlayInEditor)
103 Если ( bRequiresPlayWorld )
105   Записывает в PrevWorld значение SetPlayInEditorWorld( GUnrealEd->PlayWorld )
```

<a id="sym-1026681"></a>

## FScopedSwitchWorldForObject::~FScopedSwitchWorldForObject

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 109 · function

```
FScopedSwitchWorldForObject::~FScopedSwitchWorldForObject()
```

AST · строки 109–115

```
111 Если ( PrevWorld )
113   Вызывает RestoreEditorWorld( PrevWorld )
```

<a id="sym-1026682"></a>

## GetSceneComponentFromDetailsObject

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 121 · function

```
USceneComponent * GetSceneComponentFromDetailsObject(UObject * InObject)
```

AST · строки 121–130

```
123 Объявляет — AActor* Actor = Cast<AActor>(InObject);
124 Если (Actor)
126   Возвращает Actor->GetRootComponent()
129 Возвращает Cast<USceneComponent>(InObject)
```

<a id="sym-1026683"></a>

## ComponentTransformDetails::Private::AreRotationsEqual

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 134 · function

```
bool ComponentTransformDetails::Private::AreRotationsEqual(const FVector & Lhs,const FVector & Rhs)
```

AST · строки 134–143

```
136 Объявляет — constexpr double RotationEpsilon = 1.e-4;
138 Объявляет — const double AbsDiffX = FMath::Abs(Lhs.X - Rhs.X);
139 Объявляет — const double AbsDiffY = FMath::Abs(Lhs.Y - Rhs.Y);
140 Объявляет — const double AbsDiffZ = FMath::Abs(Lhs.Z - Rhs.Z);
142 Возвращает AbsDiffX < RotationEpsilon && AbsDiffY < RotationEpsilon && AbsDiffZ < RotationEpsilon
```

<a id="sym-1026684"></a>

## FComponentTransformDetails::FComponentTransformDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 146 · function

```
FComponentTransformDetails::FComponentTransformDetails(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,const FSelectedActorInfo & InSelectedActorInfo,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 146–160

```
147 Инициализирует — : TNumericUnitTypeInterface(GetDefault<UEditorProjectAppearanceSettings>()->bDisplayUnitsOnComponentTransforms ? EUnit::Centimeters : EUnit::Unspecified) , SelectedActorInfo( InSelectedActorInfo ) , SelectedObjects( InSelectedObjects ) , NotifyHook( DetailBuilder.GetPropertyUtilities()->GetNotifyHook() ) , bPreserveScaleRatio( false ) , bEditingRotationInUI( false ) , bIsSliderTransaction( false ) , HiddenFieldMask( 0 ) , bIsEnabledCache( false ) , bIsAxisDisplayLeftUpForward( AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward )
158 Вызывает GConfig->GetBool(TEXT("SelectionDetails"), TEXT("PreserveScaleRatio"), bPreserveScaleRatio, GEditorPerProjectIni)
159 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FComponentTransformDetails::OnObjectsReplaced)
```

<a id="sym-1026685"></a>

## FComponentTransformDetails::~FComponentTransformDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 162 · function

```
FComponentTransformDetails::~FComponentTransformDetails()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1026686"></a>

## FComponentTransformDetails::BuildTransformFieldLabel

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 167 · function

```
TSharedRef<SWidget> FComponentTransformDetails::BuildTransformFieldLabel(ETransformField::Type TransformField)
```

AST · строки 167–272

```
169 Объявляет — FText Label;
170 Выбор ветви — switch( TransformField )
172   Ветка ETransformField::Rotation
173     Записывает в Label значение LOCTEXT( "RotationLabel", "Rotation")
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ETransformField::Scale
176     Записывает в Label значение LOCTEXT( "ScaleLabel", "Scale" )
177     Выходит из ближайшего цикла или switch — break;
178   Ветка ETransformField::Location
179   Ветка default
180     Записывает в Label значение LOCTEXT("LocationLabel", "Location")
181     Выходит из ближайшего цикла или switch — break;
184 Объявляет — FMenuBuilder MenuBuilder( true, NULL, NULL );
186 Объявляет — FUIAction SetRelativeLocationAction ( FExecuteAction::CreateSP( this, &FComponentTransformDetails::OnSetAbsoluteTransform, TransformField, false ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &FComponentTransformDetails::IsAbsoluteTransformChecked, TransformField, false ) );
193 Объявляет — FUIAction SetWorldLocationAction ( FExecuteAction::CreateSP( this, &FComponentTransformDetails::OnSetAbsoluteTransform, TransformField, true ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &FComponentTransformDetails::IsAbsoluteTransformChecked, TransformField, true ) );
200 Вызывает MenuBuilder.BeginSection( TEXT("TransformType"), FText::Format( LOCTEXT("TransformType", "{0} Type"), Label ) )
202 Вызывает MenuBuilder.AddMenuEntry ( FText::Format( LOCTEXT( "RelativeLabel", "Relative"), Label ), FText::Format( LOCTEXT( "RelativeLabel_ToolTip", "{0} is relative to its parent"), Label ), FSlateIcon(), SetRelativeLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
212 Вызывает MenuBuilder.AddMenuEntry ( FText::Format( LOCTEXT( "WorldLabel", "World"), Label ), FText::Format( LOCTEXT( "WorldLabel_ToolTip", "{0} is relative to the world"), Label ), FSlateIcon(), SetWorldLocationAction, NAME_None, EUserInterfaceActionType::RadioButton )
222 Вызывает MenuBuilder.EndSection()
224 Объявляет — TSharedRef<SHorizontalBox> NameContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SComboButton) .ContentPadding(0.f) .IsEnabled(this, &FComponentTransformDetails::CanChangeAbsoluteFlag, TransformField) .MenuContent() [ MenuBuilder.MakeWidget() ] .ButtonContent() [ SNew( SBox ) .Padding( FMargin( 0.0f, 0.0f, 2.0f, 0.0f ) ) .MinDesiredWidth(50.f) [ SNew(STextBlock) .Text(this, &FComponentTransformDetails::GetTransformFieldText, TransformField) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ];
249 Если (TransformField == ETransformField::Scale)
251   Операция — NameContent->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ // Add a checkbox to toggle between preserving the ratio of x,y,z components of scale when a value is entered SNew(SCheckBox) .IsChecked(this, &FComponentTransformDetails::IsPreserveScaleRatioChecked) .IsEnabled(this, &FComponentTransformDetails::GetIsScaleEnabled) .OnCheckStateChanged(this, &FComponentTransformDetails::OnPreserveScaleRatioToggled) .Style(FAppStyle::Get(), "TransparentCheckBox") .ToolTipText(LOCTEXT("PreserveScaleToolTip", "When locked, all axis values scale together so the object maintains its proportions in all directions.")) [ SNew(SImage) .Image(this, &FComponentTransformDetails::GetPreserveScaleRatioImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
271 Возвращает NameContent
```

<a id="sym-1026687"></a>

## FComponentTransformDetails::GetTransformFieldText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 274 · function

```
FText FComponentTransformDetails::GetTransformFieldText(ETransformField::Type TransformField) const
```

AST · строки 274–287

```
276 Выбор ветви — switch (TransformField)
278   Ветка ETransformField::Location
279     Возвращает GetLocationText()
280   Ветка ETransformField::Rotation
281     Возвращает GetRotationText()
282   Ветка ETransformField::Scale
283     Возвращает GetScaleText()
284   Ветка default
285     Возвращает FText::GetEmpty()
```

<a id="sym-1026688"></a>

## FComponentTransformDetails::OnCanCopy

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 289 · function

```
bool FComponentTransformDetails::OnCanCopy(ETransformField::Type TransformField) const
```

AST · строки 289–303

```
292 Выбор ветви — switch (TransformField)
294   Ветка ETransformField::Location
295     Возвращает CachedLocation.IsSet()
296   Ветка ETransformField::Rotation
297     Возвращает CachedRotation.IsSet()
298   Ветка ETransformField::Scale
299     Возвращает CachedScale.IsSet()
300   Ветка default
301     Возвращает false
```

<a id="sym-1026689"></a>

## FComponentTransformDetails::OnCopy

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 305 · function

```
void FComponentTransformDetails::OnCopy(ETransformField::Type TransformField)
```

AST · строки 305–317

```
307 Вызывает CacheDetails()
309 Объявляет — FString CopyStr;
311 Вызывает CopyToText(CopyStr, TransformField)
313 Если ( !CopyStr.IsEmpty() )
315   Вызывает FPlatformApplicationMisc::ClipboardCopy( *CopyStr )
```

<a id="sym-1026690"></a>

## FComponentTransformDetails::OnCopyToText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 319 · function

```
void FComponentTransformDetails::OnCopyToText(TSharedPtr<IPropertyHandle> PropertyHandle,FString & Text,const TOptional<FGuid> & InOperationId,ETransformField::Type InTransformField)
```

AST · строки 319–331

```
322 Объявляет — const FString PropertyPath = UE::PropertyEditor::GetPropertyPath(PropertyHandle);
325 Если (!PropertyPath.Equals(UE::DetailsCustomizations::Internal::TransformFieldToPropertyNameString[InTransformField]))
327   Завершает вызов без значения
330 Вызывает CopyToText(Text, InTransformField)
```

<a id="sym-1026691"></a>

## FComponentTransformDetails::CopyToText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 333 · function

```
void FComponentTransformDetails::CopyToText(FString & CopyStr,ETransformField::Type InTransformField)
```

AST · строки 333–350

```
335 Выбор ветви — switch (InTransformField)
337   Ветка ETransformField::Location
338     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), GetLocationX().GetValue(), GetLocationY().GetValue(), GetLocationZ().GetValue())
339     Выходит из ближайшего цикла или switch — break;
340   Ветка ETransformField::Rotation
341     Записывает в CopyStr значение FString::Printf(TEXT("(Pitch=%f,Yaw=%f,Roll=%f)"), CachedRotation.Y.GetValue(), CachedRotation.Z.GetValue(), CachedRotation.X.GetValue())
342     Выходит из ближайшего цикла или switch — break;
343   Ветка ETransformField::Scale
344     Записывает в CopyStr значение FString::Printf(TEXT("(X=%f,Y=%f,Z=%f)"), CachedScale.X.GetValue(), CachedScale.Y.GetValue(), CachedScale.Z.GetValue())
345     Выходит из ближайшего цикла или switch — break;
346   Ветка default
347     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026692"></a>

## FComponentTransformDetails::OnPaste

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 352 · function

```
void FComponentTransformDetails::OnPaste(ETransformField::Type TransformField)
```

AST · строки 352–358

```
354 Объявляет — FString PastedText;
355 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
357 Вызывает PasteFromText(TEXT(""), PastedText, TransformField)
```

<a id="sym-1026693"></a>

## FComponentTransformDetails::OnPasteFromText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 360 · function

```
void FComponentTransformDetails::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,ETransformField::Type InTransformField)
```

Передаёт управление PasteFromText с аргументами InTag, InText, InTransformField. Сам вызов записан как отдельная инструкция.

AST · строки 360–367

```
366 Вызывает PasteFromText(InTag, InText, InTransformField)
```

<a id="sym-1026694"></a>

## FComponentTransformDetails::PasteFromText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 369 · function

```
void FComponentTransformDetails::PasteFromText(const FString & InTag,const FString & InText,ETransformField::Type InTransformField)
```

AST · строки 369–429

```
374 Если (InText.IsEmpty())
376   Завершает вызов без значения
379 Объявляет — FString Text = InText;
380 Если (!InTag.IsEmpty())
382   Объявляет — const FString PropertyPath = UE::PropertyEditor::GetPropertyPath(GetPropertyHandle());
385   Если (!InTag.Equals(UE::DetailsCustomizations::Internal::TransformFieldToPropertyNameString[InTransformField]))
387     Завершает вызов без значения
391 Выбор ветви — switch (InTransformField)
393   Ветка ETransformField::Location
395     Объявляет — FVector Location;
396     Если (Location.InitFromString(Text))
398       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteLocation", "Paste Location"));
399       Вызывает OnSetTransform(ETransformField::Location, EAxisList::All, Location, false, true)
402     Выходит из ближайшего цикла или switch — break;
403   Ветка ETransformField::Rotation
405     Объявляет — FRotator Rotation;
406     Вызывает Text.ReplaceInline(TEXT("Pitch="), TEXT("P="))
407     Вызывает Text.ReplaceInline(TEXT("Yaw="), TEXT("Y="))
408     Вызывает Text.ReplaceInline(TEXT("Roll="), TEXT("R="))
409     Если (Rotation.InitFromString(Text))
411       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteRotation", "Paste Rotation"));
412       Вызывает OnSetTransform(ETransformField::Rotation, EAxisList::All, Rotation.Euler(), false, true)
415     Выходит из ближайшего цикла или switch — break;
416   Ветка ETransformField::Scale
418     Объявляет — FVector Scale;
419     Если (Scale.InitFromString(Text))
421       Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteScale", "Paste Scale"));
422       Вызывает OnSetTransform(ETransformField::Scale, EAxisList::All, Scale, false, true)
425     Выходит из ближайшего цикла или switch — break;
426   Ветка default
427     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026695"></a>

## FComponentTransformDetails::CreateCopyAction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 431 · function

```
FUIAction FComponentTransformDetails::CreateCopyAction(ETransformField::Type TransformField) const
```

AST · строки 431–439

```
433 Возвращает FUIAction ( FExecuteAction::CreateSP(const_cast<FComponentTransformDetails*>(this), &FComponentTransformDetails::OnCopy, TransformField ), FCanExecuteAction::CreateSP(const_cast<FComponentTransformDetails*>(this), &FComponentTransformDetails::OnCanCopy, TransformField ) )
```

<a id="sym-1026696"></a>

## FComponentTransformDetails::CreatePasteAction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 441 · function

```
FUIAction FComponentTransformDetails::CreatePasteAction(ETransformField::Type TransformField) const
```

AST · строки 441–445

```
443 Возвращает FUIAction( FExecuteAction::CreateSP(const_cast<FComponentTransformDetails*>(this), &FComponentTransformDetails::OnPaste, TransformField ) )
```

<a id="sym-1026697"></a>

## FComponentTransformDetails::GenerateChildContent

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 448 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FComponentTransformDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 448–660

```
450 Объявляет — UClass* SceneComponentClass = USceneComponent::StaticClass();
452 Объявляет — FSlateFontInfo FontInfo = IDetailLayoutBuilder::GetDetailFont();
454 Объявляет — const bool bHideLocationField = ( HiddenFieldMask & ( 1 << ETransformField::Location ) ) != 0;
455 Объявляет — const bool bHideRotationField = ( HiddenFieldMask & ( 1 << ETransformField::Rotation ) ) != 0;
456 Объявляет — const bool bHideScaleField = ( HiddenFieldMask & ( 1 << ETransformField::Scale ) ) != 0;
458 Объявляет — IDetailCategoryBuilder& ParentCategory = ChildrenBuilder.GetParentCategory();
460 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ParentCategory.GetParentLayout();
461 Объявляет — TSharedPtr<IPropertyHandle> LocationPropertyHandle = LayoutBuilder.GetProperty(USceneComponent::GetRelativeLocationPropertyName(), USceneComponent::StaticClass());
462 Объявляет — TSharedPtr<IPropertyHandle> RotationPropertyHandle = LayoutBuilder.GetProperty(USceneComponent::GetRelativeRotationPropertyName(), USceneComponent::StaticClass());
463 Объявляет — TSharedPtr<IPropertyHandle> ScalePropertyHandle = LayoutBuilder.GetProperty(USceneComponent::GetRelativeScale3DPropertyName(), USceneComponent::StaticClass());
465 Объявляет — const FString& MetaLocationDeltaString = LocationPropertyHandle->GetMetaData("Delta");
466 Объявляет — const FString& MetaRotationDeltaString = RotationPropertyHandle->GetMetaData("Delta");
467 Объявляет — const FString& MetaRotationMinString = RotationPropertyHandle->GetMetaData("UIMin");
468 Объявляет — const FString& MetaRotationMaxString = RotationPropertyHandle->GetMetaData("UIMax");
469 Объявляет — const FString& MetaScaleDeltaString = ScalePropertyHandle->GetMetaData("Delta");
471 Объявляет — float LocationSpinDelta = !MetaLocationDeltaString.IsEmpty() ? FCString::Atof(*MetaLocationDeltaString) : 1.f;
472 Объявляет — float RotationSpinDelta = !MetaRotationDeltaString.IsEmpty() ? FCString::Atof(*MetaRotationDeltaString) : 1.f;
473 Объявляет — TOptional<FRotator::FReal> RotationMin = !MetaRotationMinString.IsEmpty() ? FCString::Atof(*MetaRotationMinString) : TOptional<FRotator::FReal>();
474 Объявляет — TOptional<FRotator::FReal> RotationMax = !MetaRotationMaxString.IsEmpty() ? FCString::Atof(*MetaRotationMaxString) : TOptional<FRotator::FReal>();
475 Объявляет — float ScaleSpinDelta = !MetaScaleDeltaString.IsEmpty() ? FCString::Atof(*MetaScaleDeltaString) : 0.0025f;
478 Если (!bHideLocationField)
480   Объявляет — TSharedPtr<INumericTypeInterface<FVector::FReal>> TypeInterface;
481   Если ( FUnitConversion::Settings().ShouldDisplayUnits() )
483     Записывает в TypeInterface значение SharedThis(this)
486   Вызывает ParentCategory.OnPasteFromText()->AddSP(this, &FComponentTransformDetails::OnPasteFromText, ETransformField::Location)
487   Вызывает ParentCategory.OnCopyToText()->AddSP(this, &FComponentTransformDetails::OnCopyToText, ETransformField::Location)
489   Вызывает FindOrCreatePropertyHandle(USceneComponent::GetAbsoluteLocationPropertyName(), ChildrenBuilder)
491   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = FindOrCreatePropertyHandle(USceneComponent::GetRelativeLocationPropertyName(), ChildrenBuilder);
493   Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("LocationFilter", "Location") ) .RowTag("Location") .CopyAction( CreateCopyAction( ETransformField::Location ) ) .PasteAction( CreatePasteAction( ETransformField::Location ) ) .OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>(this, &FComponentTransformDetails::GetLocationResetVisibility), FSimpleDelegate::CreateSP(this, &FComponentTransformDetails::OnLocationResetClicked))) .PropertyHandleList({ PropertyHandle }) .IsEnabled(TAttribute<bool>(this, &FComponentTransformDetails::GetIsEnabled)) .NameContent() .VAlign(VAlign_Center) [ BuildTransformFieldLabel( ETransformField::Location ) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) .VAlign(VAlign_Center) [ SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FComponentTransformDetails::GetLocationX) .Y(this, &FComponentTransformDetails::GetLocationY) .Z(this, &FComponentTransformDetails::GetLocationZ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .bColorAxisLabels(true) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .IsEnabled(this, &FComponentTransformDetails::GetIsLocationEnabled) .OnXChanged(this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Location, EAxisList::X, false) .OnYChanged(this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Location, EAxisList::Y, false) .OnZChanged(this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Location, EAxisList::Z, false) .OnXCommitted(this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Location, EAxisList::X, true) .OnYCommitted(this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Location, EAxisList::Y, true) .OnZCommitted(this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Location, EAxisList::Z, true) .Font(FontInfo) .TypeInterface(TypeInterface) .AllowSpin(SelectedObjects.Num() == 1) .SpinDelta(LocationSpinDelta) .OnBeginSliderMovement(this, &FComponentTransformDetails::OnBeginLocationSlider) .OnEndSliderMovement(this, &FComponentTransformDetails::OnEndLocationSlider) .PreventThrottling(true) ]
537 Если (!bHideRotationField)
539   Объявляет — TSharedPtr<INumericTypeInterface<FRotator::FReal>> TypeInterface;
540   Если ( FUnitConversion::Settings().ShouldDisplayUnits() )
542     Записывает в TypeInterface значение MakeShareable( new TNumericUnitTypeInterface<FRotator::FReal>(EUnit::Degrees) )
543     Если (bIsAxisDisplayLeftUpForward)
545       Вызывает TypeInterface->SetMaxFractionalDigits(3)
546       Вызывает TypeInterface->SetIndicateNearlyInteger(false)
550   Вызывает ParentCategory.OnPasteFromText()->AddSP(this, &FComponentTransformDetails::OnPasteFromText, ETransformField::Rotation)
551   Вызывает ParentCategory.OnCopyToText()->AddSP(this, &FComponentTransformDetails::OnCopyToText, ETransformField::Rotation)
553   Вызывает FindOrCreatePropertyHandle(USceneComponent::GetAbsoluteRotationPropertyName(), ChildrenBuilder)
555   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = FindOrCreatePropertyHandle(USceneComponent::GetRelativeRotationPropertyName(), ChildrenBuilder);
557   Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("RotationFilter", "Rotation") ) .RowTag("Rotation") .CopyAction( CreateCopyAction(ETransformField::Rotation) ) .PasteAction( CreatePasteAction(ETransformField::Rotation) ) .OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>(this, &FComponentTransformDetails::GetRotationResetVisibility), FSimpleDelegate::CreateSP(this, &FComponentTransformDetails::OnRotationResetClicked))) .PropertyHandleList({ PropertyHandle }) .IsEnabled(TAttribute<bool>(this, &FComponentTransformDetails::GetIsEnabled)) .NameContent() .VAlign(VAlign_Center) [ BuildTransformFieldLabel(ETransformField::Rotation) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) .VAlign(VAlign_Center) [ SNew( SNumericRotatorInputBox<FRotator::FReal> ) .AllowSpin( SelectedObjects.Num() == 1 ) .SpinDelta(RotationSpinDelta) .MinSliderValue(RotationMin) .MaxSliderValue(RotationMax) .Roll( this, &FComponentTransformDetails::GetRotationX ) .Pitch( this, &FComponentTransformDetails::GetRotationY ) .Yaw( this, &FComponentTransformDetails::GetRotationZ ) .RollDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Forward)) .PitchDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Left)) .YawDisplayName(AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Up)) .bColorAxisLabels( true ) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .IsEnabled( this, &FComponentTransformDetails::GetIsRotationEnabled ) .OnPitchBeginSliderMovement( this, &FComponentTransformDetails::OnBeginRotationSlider ) .OnYawBeginSliderMovement( this, &FComponentTransformDetails::OnBeginRotationSlider ) .OnRollBeginSliderMovement( this, &FComponentTransformDetails::OnBeginRotationSlider ) .OnPitchEndSliderMovement( this, &FComponentTransformDetails::OnEndRotationSlider ) .OnYawEndSliderMovement( this, &FComponentTransformDetails::OnEndRotationSlider ) .OnRollEndSliderMovement( this, &FComponentTransformDetails::OnEndRotationSlider ) .OnRollChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Rotation, EAxisList::X, false ) .OnPitchChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Rotation, EAxisList::Y, false ) .OnYawChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Rotation, EAxisList::Z, false ) .OnRollCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Rotation, EAxisList::X, true ) .OnPitchCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Rotation, EAxisList::Y, true ) .OnYawCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Rotation, EAxisList::Z, true ) .TypeInterface( TypeInterface ) .Font( FontInfo ) .PreventThrottling(true) ]
607 Если (!bHideScaleField)
609   Вызывает ParentCategory.OnPasteFromText()->AddSP(this, &FComponentTransformDetails::OnPasteFromText, ETransformField::Scale)
610   Вызывает ParentCategory.OnCopyToText()->AddSP(this, &FComponentTransformDetails::OnCopyToText, ETransformField::Scale)
612   Вызывает FindOrCreatePropertyHandle(USceneComponent::GetAbsoluteScalePropertyName(), ChildrenBuilder)
614   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = FindOrCreatePropertyHandle(USceneComponent::GetRelativeScale3DPropertyName(), ChildrenBuilder);
616   Операция — ChildrenBuilder.AddCustomRow( LOCTEXT("ScaleFilter", "Scale") ) .RowTag("Scale") .CopyAction( CreateCopyAction(ETransformField::Scale) ) .PasteAction( CreatePasteAction(ETransformField::Scale) ) .OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>(this, &FComponentTransformDetails::GetScaleResetVisibility), FSimpleDelegate::CreateSP(this, &FComponentTransformDetails::OnScaleResetClicked))) .PropertyHandleList({ PropertyHandle }) .IsEnabled(TAttribute<bool>(this, &FComponentTransformDetails::GetIsEnabled)) .NameContent() .VAlign(VAlign_Center) [ BuildTransformFieldLabel(ETransformField::Scale) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) .VAlign(VAlign_Center) [ SNew( SNumericVectorInputBox<FVector::FReal> ) .X( this, &FComponentTransformDetails::GetScaleX ) .Y( this, &FComponentTransformDetails::GetScaleY ) .Z( this, &FComponentTransformDetails::GetScaleZ ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .bColorAxisLabels( true ) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .IsEnabled( this, &FComponentTransformDetails::GetIsScaleEnabled ) .OnXChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Scale, EAxisList::X, false ) .OnYChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Scale, EAxisList::Y, false ) .OnZChanged( this, &FComponentTransformDetails::OnSetTransformAxis, ETextCommit::Default, ETransformField::Scale, EAxisList::Z, false ) .OnXCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Scale, EAxisList::X, true ) .OnYCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Scale, EAxisList::Y, true ) .OnZCommitted( this, &FComponentTransformDetails::OnSetTransformAxis, ETransformField::Scale, EAxisList::Z, true ) .ContextMenuExtenderX( this, &FComponentTransformDetails::ExtendXScaleContextMenu ) .ContextMenuExtenderY( this, &FComponentTransformDetails::ExtendYScaleContextMenu ) .ContextMenuExtenderZ( this, &FComponentTransformDetails::ExtendZScaleContextMenu ) .Font( FontInfo ) .AllowSpin( SelectedObjects.Num() == 1 ) .SpinDelta( ScaleSpinDelta ) .OnBeginSliderMovement( this, &FComponentTransformDetails::OnBeginScaleSlider ) .OnEndSliderMovement(this, &FComponentTransformDetails::OnEndScaleSlider) .PreventThrottling(true) ]
```

<a id="sym-1026698"></a>

## FComponentTransformDetails::Tick

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 663 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FComponentTransformDetails::Tick(float DeltaTime)
```

AST · строки 663–670

```
665 Вызывает CacheDetails()
666 Если (!FixedDisplayUnits.IsSet())
668   Вызывает CacheCommonLocationUnits()
```

<a id="sym-1026699"></a>

## FComponentTransformDetails::CacheCommonLocationUnits

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 672 · function

```
void FComponentTransformDetails::CacheCommonLocationUnits()
```

AST · строки 672–692

```
674 Объявляет — const TOptional<FVector::FReal> LocationX = GetLocationX();
675 Объявляет — const TOptional<FVector::FReal> LocationY = GetLocationY();
676 Объявляет — const TOptional<FVector::FReal> LocationZ = GetLocationZ();
677 Объявляет — FVector::FReal LargestValue = 0.0;
678 Если (LocationX.IsSet() && LocationX.GetValue() > LargestValue)
680   Записывает в LargestValue значение LocationX.GetValue()
682 Если (LocationY.IsSet() && LocationY.GetValue() > LargestValue)
684   Записывает в LargestValue значение LocationY.GetValue()
686 Если (LocationZ.IsSet() && LocationZ.GetValue() > LargestValue)
688   Записывает в LargestValue значение LocationZ.GetValue()
691 Вызывает SetupFixedDisplay(LargestValue)
```

<a id="sym-1026700"></a>

## FComponentTransformDetails::FindOrCreatePropertyHandle

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 694 · function

```
TSharedPtr<IPropertyHandle> FComponentTransformDetails::FindOrCreatePropertyHandle(FName PropertyName,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 694–718

```
696 Если (TSharedPtr<IPropertyHandle>* HandlePtr = PropertyHandles.Find(PropertyName))
698   Возвращает *HandlePtr
702 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildrenBuilder.GetParentCategory().GetParentLayout();
703 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = LayoutBuilder.GetProperty(PropertyName, USceneComponent::StaticClass());
704 Если (!PropertyHandle || !PropertyHandle->IsValidHandle())
707   Объявляет — TArray<UObject*> SceneComponents;
708   Вызывает Algo::Transform(SelectedObjects, SceneComponents, [](TWeakObjectPtr<UObject> Obj) { return GetSceneComponentFromDetailsObject(Obj.Get()); })
709   Записывает в PropertyHandle значение LayoutBuilder.AddObjectPropertyData(SceneComponents, PropertyName)
710   Вызывает CachedHandlesObjects.Append(SceneComponents)
713 Если (PropertyHandle && PropertyHandle->IsValidHandle())
715   Вызывает PropertyHandles.Add(PropertyName, PropertyHandle)
717 Возвращает PropertyHandle
```

<a id="sym-1026701"></a>

## FComponentTransformDetails::FindOrCreatePropertyHandle::__anona363fa990102

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 708 · function

```
FComponentTransformDetails::FindOrCreatePropertyHandle::__anona363fa990102(TWeakObjectPtr<UObject> Obj)
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — []
708 Возвращает GetSceneComponentFromDetailsObject(Obj.Get())
```

<a id="sym-1026702"></a>

## FComponentTransformDetails::UpdatePropertyHandlesObjects

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 720 · function

```
void FComponentTransformDetails::UpdatePropertyHandlesObjects(const TArray<UObject * > NewSceneComponents)
```

AST · строки 720–734

```
723 Вызывает CachedHandlesObjects.Reset(NewSceneComponents.Num())
724 Вызывает Algo::Transform(NewSceneComponents, CachedHandlesObjects, [](UObject* Obj) { return TWeakObjectPtr<UObject>(Obj); })
726 Цикл — for (TMap<FName, TSharedPtr<IPropertyHandle>>::TIterator It(PropertyHandles); It; ++It)
728   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = It.Value();
729   Если (PropertyHandle && PropertyHandle->IsValidHandle())
731     Вызывает PropertyHandle->ReplaceOuterObjects(NewSceneComponents)
```

<a id="sym-1026703"></a>

## FComponentTransformDetails::UpdatePropertyHandlesObjects::__anona363fa990202

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 724 · function

```
FComponentTransformDetails::UpdatePropertyHandlesObjects::__anona363fa990202(UObject* Obj)
```

Лямбда AST · строки 724–724

```
724 Захват лямбды — []
724 Возвращает TWeakObjectPtr<UObject>(Obj)
```

<a id="sym-1026704"></a>

## FComponentTransformDetails::GetIsEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 736 · function

```
bool FComponentTransformDetails::GetIsEnabled() const
```

AST · строки 736–739

```
738 Возвращает bIsEnabledCache
```

<a id="sym-1026705"></a>

## FComponentTransformDetails::GetIsLocationEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 741 · function

```
bool FComponentTransformDetails::GetIsLocationEnabled() const
```

AST · строки 741–744

```
743 Возвращает GetIsTransformComponentEnabled(USceneComponent::GetRelativeLocationPropertyName())
```

<a id="sym-1026706"></a>

## FComponentTransformDetails::GetIsRotationEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 746 · function

```
bool FComponentTransformDetails::GetIsRotationEnabled() const
```

AST · строки 746–749

```
748 Возвращает GetIsTransformComponentEnabled(USceneComponent::GetRelativeRotationPropertyName())
```

<a id="sym-1026707"></a>

## FComponentTransformDetails::GetIsScaleEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 751 · function

```
bool FComponentTransformDetails::GetIsScaleEnabled() const
```

AST · строки 751–754

```
753 Возвращает GetIsTransformComponentEnabled(USceneComponent::GetRelativeScale3DPropertyName())
```

<a id="sym-1026708"></a>

## FComponentTransformDetails::GetIsTransformComponentEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 756 · function

```
bool FComponentTransformDetails::GetIsTransformComponentEnabled(FName ComponentName) const
```

AST · строки 756–766

```
758 Если (GetIsEnabled())
760   Если (const TSharedPtr<IPropertyHandle>* PropertyHandle = PropertyHandles.Find(ComponentName))
762     Возвращает (*PropertyHandle)->IsEditable()
765 Возвращает false
```

<a id="sym-1026709"></a>

## FComponentTransformDetails::GetPreserveScaleRatioImage

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 768 · function

```
const FSlateBrush * FComponentTransformDetails::GetPreserveScaleRatioImage() const
```

AST · строки 768–771

```
770 Возвращает bPreserveScaleRatio ? FAppStyle::GetBrush( TEXT("Icons.Lock") ) : FAppStyle::GetBrush( TEXT("Icons.Unlock") )
```

<a id="sym-1026710"></a>

## FComponentTransformDetails::IsPreserveScaleRatioChecked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 773 · function

```
ECheckBoxState FComponentTransformDetails::IsPreserveScaleRatioChecked() const
```

Выбирает возвращаемое выражение по условию bPreserveScaleRatio. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 773–776

```
775 Возвращает bPreserveScaleRatio ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1026711"></a>

## FComponentTransformDetails::OnPreserveScaleRatioToggled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 778 · function

```
void FComponentTransformDetails::OnPreserveScaleRatioToggled(ECheckBoxState NewState)
```

AST · строки 778–782

```
780 Записывает в bPreserveScaleRatio значение (NewState == ECheckBoxState::Checked) ? true : false
781 Вызывает GConfig->SetBool(TEXT("SelectionDetails"), TEXT("PreserveScaleRatio"), bPreserveScaleRatio, GEditorPerProjectIni)
```

<a id="sym-1026712"></a>

## FComponentTransformDetails::GetLocationText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 784 · function

```
FText FComponentTransformDetails::GetLocationText() const
```

AST · строки 784–787

```
786 Возвращает bAbsoluteLocation ? LOCTEXT( "AbsoluteLocation", "Absolute Location" ) : LOCTEXT( "Location", "Location" )
```

<a id="sym-1026713"></a>

## FComponentTransformDetails::GetRotationText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 789 · function

```
FText FComponentTransformDetails::GetRotationText() const
```

AST · строки 789–792

```
791 Возвращает bAbsoluteRotation ? LOCTEXT( "AbsoluteRotation", "Absolute Rotation" ) : LOCTEXT( "Rotation", "Rotation" )
```

<a id="sym-1026714"></a>

## FComponentTransformDetails::GetScaleText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 794 · function

```
FText FComponentTransformDetails::GetScaleText() const
```

AST · строки 794–797

```
796 Возвращает bAbsoluteScale ? LOCTEXT( "AbsoluteScale", "Absolute Scale" ) : LOCTEXT( "Scale", "Scale" )
```

<a id="sym-1026715"></a>

## FComponentTransformDetails::OnSetAbsoluteTransform

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 799 · function

```
void FComponentTransformDetails::OnSetAbsoluteTransform(ETransformField::Type TransformField,bool bAbsoluteEnabled)
```

AST · строки 799–941

```
801 Объявляет — FBoolProperty* AbsoluteProperty = nullptr;
802 Объявляет — FText TransactionText;
804 Выбор ветви — switch (TransformField)
806   Ветка ETransformField::Location
807     Записывает в AbsoluteProperty значение FindFProperty<FBoolProperty>(USceneComponent::StaticClass(), USceneComponent::GetAbsoluteLocationPropertyName())
808     Записывает в TransactionText значение LOCTEXT("ToggleAbsoluteLocation", "Toggle Absolute Location")
809     Выходит из ближайшего цикла или switch — break;
810   Ветка ETransformField::Rotation
811     Записывает в AbsoluteProperty значение FindFProperty<FBoolProperty>(USceneComponent::StaticClass(), USceneComponent::GetAbsoluteRotationPropertyName())
812     Записывает в TransactionText значение LOCTEXT("ToggleAbsoluteRotation", "Toggle Absolute Rotation")
813     Выходит из ближайшего цикла или switch — break;
814   Ветка ETransformField::Scale
815     Записывает в AbsoluteProperty значение FindFProperty<FBoolProperty>(USceneComponent::StaticClass(), USceneComponent::GetAbsoluteScalePropertyName())
816     Записывает в TransactionText значение LOCTEXT("ToggleAbsoluteScale", "Toggle Absolute Scale")
817     Выходит из ближайшего цикла или switch — break;
818   Ветка default
819     Завершает вызов без значения
822 Объявляет — bool bBeganTransaction = false;
823 Объявляет — TArray<UObject*> ModifiedObjects;
824 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
826   Объявляет — TWeakObjectPtr<UObject> ObjectPtr = SelectedObjects[ObjectIndex];
827   Если (ObjectPtr.IsValid())
829     Объявляет — UObject* Object = ObjectPtr.Get();
830     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
831     Если (SceneComponent)
833       Объявляет — bool bOldValue = TransformField == ETransformField::Location ? SceneComponent->IsUsingAbsoluteLocation() : (TransformField == ETransformField::Rotation ? SceneComponent->IsUsingAbsoluteRotation() : SceneComponent->IsUsingAbsoluteScale());
835       Если (bOldValue == bAbsoluteEnabled)
838         Переходит к следующей итерации — continue;
841       Если (!bBeganTransaction)
844         Вызывает GEditor->BeginTransaction(TransactionText)
845         Записывает в bBeganTransaction значение true
848       Объявляет — FScopedSwitchWorldForObject WorldSwitcher(Object);
850       Если (SceneComponent->HasAnyFlags(RF_DefaultSubObject))
853         Вызывает SceneComponent->SetFlags(RF_Transactional)
856       Вызывает SceneComponent->PreEditChange(AbsoluteProperty)
858       Если (NotifyHook)
860         Вызывает NotifyHook->NotifyPreChange(AbsoluteProperty)
863       Объявляет — TOptional<FTransform> TransformToPreserve;
864       Если (SceneComponent->GetAttachParent())
866         Если (bAbsoluteEnabled)
868           Записывает в TransformToPreserve значение SceneComponent->GetComponentTransform()
870         Иначе
872           Объявляет — FTransform ParentToWorld = SceneComponent->GetAttachParent()->GetSocketTransform(SceneComponent->GetAttachSocketName());
873           Записывает в TransformToPreserve значение SceneComponent->GetComponentTransform().GetRelativeTransform(ParentToWorld)
877       Выбор ветви — switch (TransformField)
879         Ветка ETransformField::Location
880           Вызывает SceneComponent->SetUsingAbsoluteLocation(bAbsoluteEnabled)
882           Если (TransformToPreserve.IsSet())
884             Вызывает SceneComponent->SetRelativeLocation_Direct(TransformToPreserve->GetTranslation())
886           Выходит из ближайшего цикла или switch — break;
887         Ветка ETransformField::Rotation
888           Вызывает SceneComponent->SetUsingAbsoluteRotation(bAbsoluteEnabled)
890           Если (TransformToPreserve.IsSet())
892             Вызывает SceneComponent->SetRelativeRotation_Direct(FRotator(TransformToPreserve->GetRotation()))
894           Выходит из ближайшего цикла или switch — break;
895         Ветка ETransformField::Scale
896           Вызывает SceneComponent->SetUsingAbsoluteScale(bAbsoluteEnabled)
898           Если (TransformToPreserve.IsSet())
900             Вызывает SceneComponent->SetRelativeScale3D_Direct(TransformToPreserve->GetScale3D())
902           Выходит из ближайшего цикла или switch — break;
905       Вызывает ModifiedObjects.Add(Object)
910 Если (bBeganTransaction)
912   Объявляет — FPropertyChangedEvent PropertyChangedEvent(AbsoluteProperty, EPropertyChangeType::ValueSet, MakeArrayView(ModifiedObjects));
914   Перебор — for (UObject* Object : ModifiedObjects)
916     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
917     Если (SceneComponent)
919       Вызывает SceneComponent->PostEditChangeProperty(PropertyChangedEvent)
922       Если (SceneComponent->IsTemplate())
924         Объявляет — bool NewValue = bAbsoluteEnabled;
925         Объявляет — bool OldValue = !NewValue;
926         Объявляет — TSet<USceneComponent*> UpdatedInstances;
927         Вызывает FComponentEditorUtils::PropagateDefaultValueChange(SceneComponent, AbsoluteProperty, OldValue, NewValue, UpdatedInstances)
932   Если (NotifyHook)
934     Вызывает NotifyHook->NotifyPostChange(PropertyChangedEvent, AbsoluteProperty)
937   Вызывает GEditor->EndTransaction()
939   Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1026716"></a>

## FComponentTransformDetails::IsAbsoluteTransformChecked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 943 · function

```
bool FComponentTransformDetails::IsAbsoluteTransformChecked(ETransformField::Type TransformField,bool bAbsoluteEnabled) const
```

AST · строки 943–956

```
945 Выбор ветви — switch (TransformField)
947   Ветка ETransformField::Location
948     Возвращает bAbsoluteLocation == bAbsoluteEnabled
949   Ветка ETransformField::Rotation
950     Возвращает bAbsoluteRotation == bAbsoluteEnabled
951   Ветка ETransformField::Scale
952     Возвращает bAbsoluteScale == bAbsoluteEnabled
953   Ветка default
954     Возвращает false
```

<a id="sym-1026717"></a>

## FComponentTransformDetails::CanChangeAbsoluteFlag

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 958 · function

```
bool FComponentTransformDetails::CanChangeAbsoluteFlag(ETransformField::Type TransformField) const
```

AST · строки 958–986

```
960 Объявляет — FName PropertyName;
962 Выбор ветви — switch (TransformField)
964   Ветка ETransformField::Location
965     Записывает в PropertyName значение USceneComponent::GetAbsoluteLocationPropertyName()
966     Выходит из ближайшего цикла или switch — break;
967   Ветка ETransformField::Rotation
968     Записывает в PropertyName значение USceneComponent::GetAbsoluteRotationPropertyName()
969     Выходит из ближайшего цикла или switch — break;
970   Ветка ETransformField::Scale
971     Записывает в PropertyName значение USceneComponent::GetAbsoluteScalePropertyName()
972     Выходит из ближайшего цикла или switch — break;
973   Ветка default
974     Выходит из ближайшего цикла или switch — break;
977 Если (!PropertyName.IsNone())
979   Если (const TSharedPtr<IPropertyHandle>* HandlePtr = PropertyHandles.Find(PropertyName))
981     Возвращает (*HandlePtr)->IsEditable()
985 Возвращает false
```

<a id="sym-1026718"></a>

## FGetRootComponentArchetype::Get

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 990 · function

```
USceneComponent * FGetRootComponentArchetype::Get(UObject * Object)
```

AST · строки 990–994

```
992 Объявляет — auto RootComponent = Object ? GetSceneComponentFromDetailsObject(Object) : nullptr;
993 Возвращает RootComponent ? Cast<USceneComponent>(PropertyEditorPolicy::GetArchetype(RootComponent)) : nullptr
```

<a id="sym-1026719"></a>

## FComponentTransformDetails::GetLocationX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 997 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationX() const
```

AST · строки 997–1000

```
999 Возвращает CachedLocation.X
```

<a id="sym-1026720"></a>

## FComponentTransformDetails::GetLocationY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1002 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationY() const
```

AST · строки 1002–1009

```
1004 Если (bIsAxisDisplayLeftUpForward && CachedLocation.Y.IsSet())
1006   Возвращает TOptional<FVector::FReal>(-CachedLocation.Y.GetValue())
1008 Возвращает CachedLocation.Y
```

<a id="sym-1026721"></a>

## FComponentTransformDetails::GetLocationZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1011 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationZ() const
```

AST · строки 1011–1014

```
1013 Возвращает CachedLocation.Z
```

<a id="sym-1026722"></a>

## FComponentTransformDetails::GetRotationX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1016 · function

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationX() const
```

AST · строки 1016–1019

```
1018 Возвращает CachedRotation.X
```

<a id="sym-1026723"></a>

## FComponentTransformDetails::GetRotationY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1021 · function

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationY() const
```

AST · строки 1021–1024

```
1023 Возвращает CachedRotation.Y
```

<a id="sym-1026724"></a>

## FComponentTransformDetails::GetRotationZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1026 · function

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationZ() const
```

AST · строки 1026–1029

```
1028 Возвращает CachedRotation.Z
```

<a id="sym-1026725"></a>

## FComponentTransformDetails::GetScaleX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1031 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleX() const
```

AST · строки 1031–1034

```
1033 Возвращает CachedScale.X
```

<a id="sym-1026726"></a>

## FComponentTransformDetails::GetScaleY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1036 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleY() const
```

AST · строки 1036–1039

```
1038 Возвращает CachedScale.Y
```

<a id="sym-1026727"></a>

## FComponentTransformDetails::GetScaleZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1041 · function

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleZ() const
```

AST · строки 1041–1044

```
1043 Возвращает CachedScale.Z
```

<a id="sym-1026728"></a>

## FComponentTransformDetails::GetLocationResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1046 · function

```
bool FComponentTransformDetails::GetLocationResetVisibility() const
```

AST · строки 1046–1053

```
1048 Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1049 Объявляет — const FVector Data = Archetype ? Archetype->GetRelativeLocation() : FVector::ZeroVector;
1052 Возвращает CachedLocation.IsSet() && CachedLocation.X.GetValue() == Data.X && CachedLocation.Y.GetValue() == Data.Y && CachedLocation.Z.GetValue() == Data.Z ? false : true
```

<a id="sym-1026729"></a>

## FComponentTransformDetails::OnLocationResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1055 · function

```
void FComponentTransformDetails::OnLocationResetClicked()
```

AST · строки 1055–1067

```
1057 Если (GetIsLocationEnabled())
1059   Объявляет — const FText TransactionName = LOCTEXT("ResetLocation", "Reset Location");
1060   Объявляет — FScopedTransaction Transaction(TransactionName);
1062   Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1063   Объявляет — const FVector Data = Archetype ? Archetype->GetRelativeLocation() : FVector::ZeroVector;
1065   Вызывает OnSetTransform(ETransformField::Location, EAxisList::All, Data, false, true)
```

<a id="sym-1026730"></a>

## FComponentTransformDetails::GetRotationResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1069 · function

```
bool FComponentTransformDetails::GetRotationResetVisibility() const
```

AST · строки 1069–1090

```
1071 Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1074 Если (!CachedRotation.IsSet())
1076   Возвращает true
1079 Если (!bIsAxisDisplayLeftUpForward)
1081   Объявляет — const FVector Data = Archetype ? Archetype->GetRelativeRotation().Euler() : FVector::ZeroVector;
1083   Возвращает CachedRotation.X.GetValue() != Data.X || CachedRotation.Y.GetValue() != Data.Y || CachedRotation.Z.GetValue() != Data.Z
1085 Иначе
1087   Объявляет — const FVector Data = Archetype ? ConvertFromUnrealSpace_EulerDeg(Archetype->GetRelativeRotation()) : FVector::ZeroVector;
1088   Возвращает !ComponentTransformDetails::Private::AreRotationsEqual(Data, CachedRotation.ToVector())
```

<a id="sym-1026731"></a>

## FComponentTransformDetails::OnRotationResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1092 · function

```
void FComponentTransformDetails::OnRotationResetClicked()
```

AST · строки 1092–1104

```
1094 Если (GetIsRotationEnabled())
1096   Объявляет — const FText TransactionName = LOCTEXT("ResetRotation", "Reset Rotation");
1097   Объявляет — FScopedTransaction Transaction(TransactionName);
1099   Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1100   Объявляет — const FVector Data = Archetype ? ConvertFromUnrealSpace_EulerDeg(Archetype->GetRelativeRotation()) : FVector::ZeroVector;
1102   Вызывает OnSetTransform(ETransformField::Rotation, EAxisList::All, Data, false, true)
```

<a id="sym-1026732"></a>

## FComponentTransformDetails::GetScaleResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1106 · function

```
bool FComponentTransformDetails::GetScaleResetVisibility() const
```

AST · строки 1106–1113

```
1108 Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1109 Объявляет — const FVector Data = Archetype ? Archetype->GetRelativeScale3D() : FVector(1.0f);
1112 Возвращает CachedScale.IsSet() && CachedScale.X.GetValue() == Data.X && CachedScale.Y.GetValue() == Data.Y && CachedScale.Z.GetValue() == Data.Z ? false : true
```

<a id="sym-1026733"></a>

## FComponentTransformDetails::OnScaleResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1115 · function

```
void FComponentTransformDetails::OnScaleResetClicked()
```

AST · строки 1115–1127

```
1117 Если (GetIsScaleEnabled())
1119   Объявляет — const FText TransactionName = LOCTEXT("ResetScale", "Reset Scale");
1120   Объявляет — FScopedTransaction Transaction(TransactionName);
1122   Объявляет — const USceneComponent* Archetype = FGetRootComponentArchetype::Get(SelectedObjects[0].Get());
1123   Объявляет — const FVector Data = Archetype ? Archetype->GetRelativeScale3D() : FVector(1.0f);
1125   Вызывает OnSetTransform(ETransformField::Scale, EAxisList::All, Data, false, true)
```

<a id="sym-1026734"></a>

## FComponentTransformDetails::ExtendXScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1129 · function

```
void FComponentTransformDetails::ExtendXScaleContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1129–1139

```
1131 Вызывает MenuBuilder.BeginSection( "ScaleOperations", LOCTEXT( "ScaleOperations", "Scale Operations" ) )
1132 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("MirrorValue", "Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Forward)), FText::Format(LOCTEXT("MirrorValue_Tooltip", "Mirror scale value on the {0} axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Forward)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FComponentTransformDetails::OnXScaleMirrored ), FCanExecuteAction::CreateSP( this, &FComponentTransformDetails::GetIsScaleEnabled ) ) )
1138 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1026735"></a>

## FComponentTransformDetails::ExtendYScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1141 · function

```
void FComponentTransformDetails::ExtendYScaleContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1141–1151

```
1143 Вызывает MenuBuilder.BeginSection( "ScaleOperations", LOCTEXT( "ScaleOperations", "Scale Operations" ) )
1144 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("MirrorValue", "Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Left)), FText::Format(LOCTEXT("MirrorValue_Tooltip", "Mirror scale value on the {0} axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Left)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FComponentTransformDetails::OnYScaleMirrored ), FCanExecuteAction::CreateSP( this, &FComponentTransformDetails::GetIsScaleEnabled ) ) )
1150 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1026736"></a>

## FComponentTransformDetails::ExtendZScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1153 · function

```
void FComponentTransformDetails::ExtendZScaleContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1153–1163

```
1155 Вызывает MenuBuilder.BeginSection( "ScaleOperations", LOCTEXT( "ScaleOperations", "Scale Operations" ) )
1156 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("MirrorValue", "Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Up)), FText::Format(LOCTEXT("MirrorValue_Tooltip", "Mirror scale value on the {0} axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Up)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FComponentTransformDetails::OnZScaleMirrored ), FCanExecuteAction::CreateSP( this, &FComponentTransformDetails::GetIsScaleEnabled ) ) )
1162 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1026737"></a>

## FComponentTransformDetails::OnXScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1165 · function

```
void FComponentTransformDetails::OnXScaleMirrored()
```

AST · строки 1165–1170

```
1167 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
1168 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("MirrorScaleTransaction", "Scale - Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Forward)));
1169 Вызывает OnSetTransform(ETransformField::Scale, EAxisList::X, FVector(1.0f), true, true)
```

<a id="sym-1026738"></a>

## FComponentTransformDetails::OnYScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1172 · function

```
void FComponentTransformDetails::OnYScaleMirrored()
```

AST · строки 1172–1177

```
1174 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
1175 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("MirrorScaleTransaction", "Scale - Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Left)));
1176 Вызывает OnSetTransform(ETransformField::Scale, EAxisList::Y, FVector(1.0f), true, true)
```

<a id="sym-1026739"></a>

## FComponentTransformDetails::OnZScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1179 · function

```
void FComponentTransformDetails::OnZScaleMirrored()
```

AST · строки 1179–1184

```
1181 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
1182 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("MirrorScaleTransaction", "Scale - Mirror {0} Axis"), AxisDisplayInfo::GetAxisDisplayName(EAxisList::Up)));
1183 Вызывает OnSetTransform(ETransformField::Scale, EAxisList::Z, FVector(1.0f), true, true)
```

<a id="sym-1026740"></a>

## FComponentTransformDetails::CacheDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1186 · function

```
void FComponentTransformDetails::CacheDetails()
```

AST · строки 1186–1262

```
1188 Объявляет — FVector CurLoc = FVector::ZeroVector;
1189 Объявляет — FRotator CurRot = FRotator::ZeroRotator;
1190 Объявляет — FVector CurScale = FVector::ZeroVector;
1191 Записывает в bIsEnabledCache значение true
1192 Цикл — for( int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex )
1194   Объявляет — TWeakObjectPtr<UObject> ObjectPtr = SelectedObjects[ObjectIndex];
1195   Если ( ObjectPtr.IsValid() )
1197     Объявляет — UObject* Object = ObjectPtr.Get();
1198     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject( Object );
1200     Объявляет — FVector Loc;
1201     Объявляет — FRotator Rot;
1202     Объявляет — FVector Scale;
1203     Если ( SceneComponent )
1205       Если (AActor* Owner = SceneComponent->GetOwner(); Owner && Owner->GetRootComponent() == SceneComponent)
1207         Обновляет bIsEnabledCache операцией &= с !Owner->IsLockLocation()
1210       Записывает в Loc значение SceneComponent->GetRelativeLocation()
1211       Объявляет — FRotator* FoundRotator = ObjectToRelativeRotationMap.Find(SceneComponent);
1212       Записывает в Rot значение (bEditingRotationInUI && !Object->IsTemplate() && FoundRotator) ? *FoundRotator : SceneComponent->GetRelativeRotation()
1213       Если (bIsAxisDisplayLeftUpForward)
1215         Объявляет — FVector Euler = ConvertFromUnrealSpace_EulerDeg(Rot);
1216         Записывает в Rot значение FRotator(Euler.X, Euler.Y, Euler.Z)
1220       Записывает в Scale значение SceneComponent->GetRelativeScale3D()
1222       Если ( ObjectIndex == 0 )
1225         Записывает в CurLoc значение Loc
1226         Записывает в CurRot значение Rot
1227         Записывает в CurScale значение Scale
1229         Вызывает CachedLocation.Set( Loc )
1230         Вызывает CachedRotation.Set( Rot )
1231         Вызывает CachedScale.Set( Scale )
1233         Записывает в bAbsoluteLocation значение SceneComponent->IsUsingAbsoluteLocation()
1234         Записывает в bAbsoluteScale значение SceneComponent->IsUsingAbsoluteScale()
1235         Записывает в bAbsoluteRotation значение SceneComponent->IsUsingAbsoluteRotation()
1237       Иначе
1237         Если ( CurLoc != Loc || CurRot != Rot || CurScale != Scale )
1240           Записывает в CachedLocation.X значение Loc.X == CurLoc.X && CachedLocation.X.IsSet() ? Loc.X : TOptional<FVector::FReal>()
1241           Записывает в CachedLocation.Y значение Loc.Y == CurLoc.Y && CachedLocation.Y.IsSet() ? Loc.Y : TOptional<FVector::FReal>()
1242           Записывает в CachedLocation.Z значение Loc.Z == CurLoc.Z && CachedLocation.Z.IsSet() ? Loc.Z : TOptional<FVector::FReal>()
1244           Записывает в CachedRotation.X значение Rot.Roll == CurRot.Roll && CachedRotation.X.IsSet() ? Rot.Roll : TOptional<FRotator::FReal>()
1245           Записывает в CachedRotation.Y значение Rot.Pitch == CurRot.Pitch && CachedRotation.Y.IsSet() ? Rot.Pitch : TOptional<FRotator::FReal>()
1246           Записывает в CachedRotation.Z значение Rot.Yaw == CurRot.Yaw && CachedRotation.Z.IsSet() ? Rot.Yaw : TOptional<FRotator::FReal>()
1248           Записывает в CachedScale.X значение Scale.X == CurScale.X && CachedScale.X.IsSet() ? Scale.X : TOptional<FVector::FReal>()
1249           Записывает в CachedScale.Y значение Scale.Y == CurScale.Y && CachedScale.Y.IsSet() ? Scale.Y : TOptional<FVector::FReal>()
1250           Записывает в CachedScale.Z значение Scale.Z == CurScale.Z && CachedScale.Z.IsSet() ? Scale.Z : TOptional<FVector::FReal>()
1253           Объявляет — const bool bAllValuesDiffer = !CachedLocation.IsSet() && !CachedRotation.IsSet() && !CachedScale.IsSet();
1254           Если ( bAllValuesDiffer )
1256             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1026741"></a>

## FComponentTransformDetails::GetAxisFilteredVector

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1264 · function

```
FVector FComponentTransformDetails::GetAxisFilteredVector(EAxisList::Type Axis,const FVector & NewValue,const FVector & OldValue)
```

AST · строки 1264–1269

```
1266 Возвращает FVector((Axis & EAxisList::X) ? NewValue.X : OldValue.X, (Axis & EAxisList::Y) ? NewValue.Y : OldValue.Y, (Axis & EAxisList::Z) ? NewValue.Z : OldValue.Z)
```

<a id="sym-1026742"></a>

## FComponentTransformDetails::OnSetTransform

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1271 · function

```
void FComponentTransformDetails::OnSetTransform(ETransformField::Type TransformField,EAxisList::Type Axis,FVector NewValue,bool bMirror,bool bCommitted)
```

AST · строки 1271–1753

```
1273 Если (!bCommitted && SelectedObjects.Num() > 1)
1276   Завершает вызов без значения
1279 Объявляет — FText TransactionText;
1280 Объявляет — FProperty* ValueProperty = nullptr;
1281 Объявляет — FProperty* AxisProperty = nullptr;
1283 Выбор ветви — switch (TransformField)
1285   Ветка ETransformField::Location
1286     Записывает в TransactionText значение LOCTEXT("OnSetLocation", "Set Location")
1287     Записывает в ValueProperty значение FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName())
1290     Если (Axis == EAxisList::X)
1292       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, X))
1293       Вызывает check(AxisProperty != nullptr)
1295     Иначе
1295       Если (Axis == EAxisList::Y)
1297         Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Y))
1298         Вызывает check(AxisProperty != nullptr)
1300       Иначе
1300         Если (Axis == EAxisList::Z)
1302           Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Z))
1303           Вызывает check(AxisProperty != nullptr)
1305     Выходит из ближайшего цикла или switch — break;
1306   Ветка ETransformField::Rotation
1307     Записывает в TransactionText значение LOCTEXT("OnSetRotation", "Set Rotation")
1308     Записывает в ValueProperty значение FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeRotationPropertyName())
1311     Если (Axis == EAxisList::X)
1313       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Roll))
1314       Вызывает check(AxisProperty != nullptr)
1316     Иначе
1316       Если (Axis == EAxisList::Y)
1318         Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Pitch))
1319         Вызывает check(AxisProperty != nullptr)
1321       Иначе
1321         Если (Axis == EAxisList::Z)
1323           Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FRotator>::Get(), GET_MEMBER_NAME_CHECKED(FRotator, Yaw))
1324           Вызывает check(AxisProperty != nullptr)
1326     Выходит из ближайшего цикла или switch — break;
1327   Ветка ETransformField::Scale
1328     Записывает в TransactionText значение LOCTEXT("OnSetScale", "Set Scale")
1329     Записывает в ValueProperty значение FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeScale3DPropertyName())
1332     Если (!bPreserveScaleRatio && Axis == EAxisList::X)
1334       Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, X))
1335       Вызывает check(AxisProperty != nullptr)
1337     Иначе
1337       Если (!bPreserveScaleRatio && Axis == EAxisList::Y)
1339         Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Y))
1340         Вызывает check(AxisProperty != nullptr)
1342       Иначе
1342         Если (!bPreserveScaleRatio && Axis == EAxisList::Z)
1344           Записывает в AxisProperty значение FindFProperty<FDoubleProperty>(TBaseStructure<FVector>::Get(), GET_MEMBER_NAME_CHECKED(FVector, Z))
1345           Вызывает check(AxisProperty != nullptr)
1347     Выходит из ближайшего цикла или switch — break;
1348   Ветка default
1349     Завершает вызов без значения
1352 Объявляет — bool bBeganTransaction = false;
1353 Объявляет — TArray<UObject*> ModifiedObjects;
1355 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ValueProperty, !bCommitted ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet, MakeArrayView(ModifiedObjects));
1356 Объявляет — FEditPropertyChain PropertyChain;
1358 Если (AxisProperty)
1360   Вызывает PropertyChain.AddHead(AxisProperty)
1362 Вызывает PropertyChain.AddHead(ValueProperty)
1363 Объявляет — FPropertyChangedChainEvent PropertyChangedChainEvent(PropertyChain, PropertyChangedEvent);
1365 Объявляет — EAxisList::Type RemappedAxis = Axis;
1366 Объявляет — FVector SwizzledNewValue = NewValue;
1368 Если (bIsAxisDisplayLeftUpForward)
1370   Если (TransformField == ETransformField::Location)
1372     Записывает в SwizzledNewValue.Y значение -NewValue.Y
1375   Если (TransformField == ETransformField::Rotation)
1384     Записывает в RemappedAxis значение [&]() { switch (Axis) { case EAxisList::X: return EAxisList::Z; case EAxisList::Y: return EAxisList::X; case EAxisList::Z: return EAxisList::Y; case EAxisList::All: return EAxisList::All; default: return EAxisList::X; } }()
1396     Записывает в SwizzledNewValue значение FVector(NewValue.Y, NewValue.Z, NewValue.X)
1409 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
1411   Объявляет — TWeakObjectPtr<UObject> ObjectPtr = SelectedObjects[ObjectIndex];
1412   Если (ObjectPtr.IsValid())
1414     Объявляет — UObject* Object = ObjectPtr.Get();
1415     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
1416     Если (SceneComponent)
1418       Объявляет — AActor* EditedActor = SceneComponent->GetOwner();
1419       Объявляет — const bool bIsEditingTemplateObject = Object->IsTemplate();
1421       Объявляет — FRotator OldComponentRotator;
1422       Объявляет — FVector OldComponentValue;
1423       Объявляет — FVector NewComponentValue;
1425       Выбор ветви — switch (TransformField)
1427         Ветка ETransformField::Location
1428           Записывает в OldComponentValue значение SceneComponent->GetRelativeLocation()
1429           Выходит из ближайшего цикла или switch — break;
1430         Ветка ETransformField::Rotation
1432           Если (bEditingRotationInUI && !bIsEditingTemplateObject && ObjectToRelativeRotationMap.Find(SceneComponent))
1434             Записывает в OldComponentRotator значение *ObjectToRelativeRotationMap.Find(SceneComponent)
1436           Иначе
1438             Записывает в OldComponentRotator значение SceneComponent->GetRelativeRotation()
1440           Записывает в OldComponentValue значение ConvertFromUnrealSpace_EulerDeg(OldComponentRotator)
1441           Выходит из ближайшего цикла или switch — break;
1442         Ветка ETransformField::Scale
1443           Записывает в OldComponentValue значение SceneComponent->GetRelativeScale3D()
1444           Выходит из ближайшего цикла или switch — break;
1448       Если (bMirror)
1450         Записывает в NewComponentValue значение GetAxisFilteredVector(RemappedAxis, -OldComponentValue, OldComponentValue)
1452       Иначе
1454         Записывает в NewComponentValue значение GetAxisFilteredVector(RemappedAxis, SwizzledNewValue, OldComponentValue)
1458       Если (TransformField == ETransformField::Location)
1460         Объявляет — double MaxMagnitude = HALF_WORLD_MAX;
1461         Если (UWorld* World = SceneComponent->GetWorld())
1463           Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings(false);
1464           Объявляет — bool bEnableWorldBoundsChecks = WorldSettings ? WorldSettings->bEnableWorldBoundsChecks : true;
1465           Если (!bEnableWorldBoundsChecks)
1467             Записывает в MaxMagnitude значение UE_DOUBLE_HUGE_DISTANCE
1471         Записывает в NewComponentValue значение FVector { FMath::Clamp(NewComponentValue.X, -MaxMagnitude, MaxMagnitude), FMath::Clamp(NewComponentValue.Y, -MaxMagnitude, MaxMagnitude), FMath::Clamp(NewComponentValue.Z, -MaxMagnitude, MaxMagnitude) }
1479       Объявляет — auto AreValuesEqual = [this, TransformField](const FVector& NewComponentValue_, const FVector& OldComponentValue_) { if (!bIsAxisDisplayLeftUpForward || TransformField != ETransformField::Rotation) { // Bit-wise identical check return NewComponentValue_ == OldComponentValue_; } else { // LeftUpForward uses alternative XYZ intrinsic rotation but rotation is stored // still as FRotator in Yaw-Pitch-Roll intrinsic convention. The conversion between // these two conventions prevents bit-exact comparisons. If values set are close enough // to what exists on the component, then skip the setting rotation // This prevents accidental small errors accumulating due to automatic conversion from the cached // euler rotation representations and the underlying data return ComponentTransformDetails::Private::AreRotationsEqual(NewComponentValue_, OldComponentValue_); } };
1500       Если (!AreValuesEqual(NewComponentValue, OldComponentValue) || (bCommitted && bIsSliderTransaction))
1503         Если (!bBeganTransaction && bCommitted)
1506           Вызывает GEditor->BeginTransaction(TransactionText)
1507           Записывает в bBeganTransaction значение true
1510         Объявляет — FScopedSwitchWorldForObject WorldSwitcher(Object);
1512         Если (bCommitted)
1514           Если (!bIsEditingTemplateObject)
1517             Вызывает GEditor->BroadcastBeginObjectMovement(*SceneComponent)
1518             Если (EditedActor && EditedActor->GetRootComponent() == SceneComponent)
1520               Вызывает GEditor->BroadcastBeginObjectMovement(*EditedActor)
1524           Если (SceneComponent->HasAnyFlags(RF_DefaultSubObject))
1527             Вызывает SceneComponent->SetFlags(RF_Transactional)
1532         Вызывает ((UObject*)SceneComponent)->PreEditChange(PropertyChain)
1533         Если (EditedActor && EditedActor->GetRootComponent() == SceneComponent)
1535           Вызывает ((UObject*)EditedActor)->PreEditChange(PropertyChain)
1538         Если (NotifyHook)
1540           Вызывает NotifyHook->NotifyPreChange(ValueProperty)
1543         Выбор ветви — switch (TransformField)
1545           Ветка ETransformField::Location
1547             Если (!bIsEditingTemplateObject)
1550               Записывает в ObjectToRelativeRotationMap.FindOrAdd(SceneComponent) значение SceneComponent->GetRelativeRotation()
1553             Вызывает SceneComponent->SetRelativeLocation(NewComponentValue)
1556             Вызывает SceneComponent->SetRelativeLocation_Direct(NewComponentValue)
1559             Если (bIsEditingTemplateObject)
1561               Объявляет — TSet<USceneComponent*> UpdatedInstances;
1562               Вызывает FComponentEditorUtils::PropagateDefaultValueChange(SceneComponent, ValueProperty, OldComponentValue, NewComponentValue, UpdatedInstances)
1565             Выходит из ближайшего цикла или switch — break;
1567           Ветка ETransformField::Rotation
1569             Объявляет — FRotator NewRotation = ConvertToUnrealSpace_EulerDeg(NewComponentValue);
1571             Если (!bIsEditingTemplateObject)
1574               Записывает в ObjectToRelativeRotationMap.FindOrAdd(SceneComponent) значение NewRotation
1577             Вызывает SceneComponent->SetRelativeRotationExact(NewRotation)
1580             Если (bIsEditingTemplateObject)
1582               Объявляет — TSet<USceneComponent*> UpdatedInstances;
1583               Вызывает FComponentEditorUtils::PropagateDefaultValueChange(SceneComponent, ValueProperty, ConvertToUnrealSpace_EulerDeg(OldComponentValue), NewRotation, UpdatedInstances)
1586             Выходит из ближайшего цикла или switch — break;
1588           Ветка ETransformField::Scale
1590             Если (bPreserveScaleRatio)
1593               Объявляет — FVector::FReal Ratio = 0.0f;
1595               Выбор ветви — switch (Axis)
1597                 Ветка EAxisList::X
1598                   Если (bIsSliderTransaction)
1600                     Записывает в Ratio значение SliderScaleRatio.X == 0.0f ? SliderScaleRatio.Y : (SliderScaleRatio.Y / SliderScaleRatio.X)
1601                     Записывает в NewComponentValue.Y значение NewComponentValue.X * Ratio
1603                     Записывает в Ratio значение SliderScaleRatio.X == 0.0f ? SliderScaleRatio.Z : (SliderScaleRatio.Z / SliderScaleRatio.X)
1604                     Записывает в NewComponentValue.Z значение NewComponentValue.X * Ratio
1606                   Иначе
1608                     Записывает в Ratio значение OldComponentValue.X == 0.0f ? NewComponentValue.Z : NewComponentValue.X / OldComponentValue.X
1609                     Обновляет NewComponentValue.Y операцией *= с Ratio
1610                     Обновляет NewComponentValue.Z операцией *= с Ratio
1612                   Выходит из ближайшего цикла или switch — break;
1613                 Ветка EAxisList::Y
1614                   Если (bIsSliderTransaction)
1616                     Записывает в Ratio значение SliderScaleRatio.Y == 0.0f ? SliderScaleRatio.X : (SliderScaleRatio.X / SliderScaleRatio.Y)
1617                     Записывает в NewComponentValue.X значение NewComponentValue.Y * Ratio
1619                     Записывает в Ratio значение SliderScaleRatio.Y == 0.0f ? SliderScaleRatio.Z : (SliderScaleRatio.Z / SliderScaleRatio.Y)
1620                     Записывает в NewComponentValue.Z значение NewComponentValue.Y * Ratio
1622                   Иначе
1624                     Записывает в Ratio значение OldComponentValue.Y == 0.0f ? NewComponentValue.Z : NewComponentValue.Y / OldComponentValue.Y
1625                     Обновляет NewComponentValue.X операцией *= с Ratio
1626                     Обновляет NewComponentValue.Z операцией *= с Ratio
1628                   Выходит из ближайшего цикла или switch — break;
1629                 Ветка EAxisList::Z
1630                   Если (bIsSliderTransaction)
1632                     Записывает в Ratio значение SliderScaleRatio.Z == 0.0f ? SliderScaleRatio.X : (SliderScaleRatio.X / SliderScaleRatio.Z)
1633                     Записывает в NewComponentValue.X значение NewComponentValue.Z * Ratio
1635                     Записывает в Ratio значение SliderScaleRatio.Z == 0.0f ? SliderScaleRatio.Y : (SliderScaleRatio.Y / SliderScaleRatio.Z)
1636                     Записывает в NewComponentValue.Y значение NewComponentValue.Z * Ratio
1638                   Иначе
1640                     Записывает в Ratio значение OldComponentValue.Z == 0.0f ? NewComponentValue.Z : NewComponentValue.Z / OldComponentValue.Z
1641                     Обновляет NewComponentValue.X операцией *= с Ratio
1642                     Обновляет NewComponentValue.Y операцией *= с Ratio
1644                   Выходит из ближайшего цикла или switch — break;
1645                 Ветка default
1647                   Выходит из ближайшего цикла или switch — break;
1651             Вызывает SceneComponent->SetRelativeScale3D(NewComponentValue)
1654             Если (bIsEditingTemplateObject)
1656               Объявляет — TSet<USceneComponent*> UpdatedInstances;
1657               Вызывает FComponentEditorUtils::PropagateDefaultValueChange(SceneComponent, ValueProperty, OldComponentValue, NewComponentValue, UpdatedInstances)
1660             Выходит из ближайшего цикла или switch — break;
1664         Вызывает ModifiedObjects.Add(Object)
1670 Если (ModifiedObjects.Num())
1672   Перебор — for (UObject* Object : ModifiedObjects)
1674     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
1675     Объявляет — USceneComponent* OldSceneComponent = SceneComponent;
1677     Если (SceneComponent)
1679       Объявляет — AActor* EditedActor = SceneComponent->GetOwner();
1680       Объявляет — FString SceneComponentPath = SceneComponent->GetPathName(EditedActor);
1683       Вызывает OldSceneComponent->PostEditChangeChainProperty(PropertyChangedChainEvent)
1685       Если (!bCommitted)
1687         Объявляет — const FProperty* ConstValueProperty = ValueProperty;
1688         Вызывает SnapshotTransactionBuffer(OldSceneComponent, MakeArrayView(&ConstValueProperty, 1))
1691       Записывает в SceneComponent значение FindObject<USceneComponent>(EditedActor, *SceneComponentPath)
1693       Если (EditedActor && EditedActor->GetRootComponent() == SceneComponent)
1695         Вызывает EditedActor->PostEditChangeChainProperty(PropertyChangedChainEvent)
1696         Записывает в SceneComponent значение FindObject<USceneComponent>(EditedActor, *SceneComponentPath)
1698         Если (!bCommitted && OldSceneComponent != SceneComponent)
1700           Объявляет — const FProperty* ConstValueProperty = ValueProperty;
1701           Вызывает SnapshotTransactionBuffer(SceneComponent, MakeArrayView(&ConstValueProperty, 1))
1705       Если (SceneComponent && !Object->IsTemplate())
1707         Если (TransformField == ETransformField::Rotation || TransformField == ETransformField::Location)
1709           Объявляет — FRotator* FoundRotator = ObjectToRelativeRotationMap.Find(OldSceneComponent);
1711           Если (FoundRotator)
1713             Объявляет — FQuat OldQuat = FoundRotator->GetDenormalized().Quaternion();
1714             Объявляет — FQuat NewQuat = SceneComponent->GetRelativeRotation().GetDenormalized().Quaternion();
1716             Если (OldQuat.Equals(NewQuat))
1719               Вызывает SceneComponent->SetRelativeRotation_Direct(*FoundRotator)
1724         Если (bCommitted)
1727           Вызывает GEditor->BroadcastEndObjectMovement(*SceneComponent)
1728           Если (EditedActor && EditedActor->GetRootComponent() == SceneComponent)
1730             Вызывает GEditor->BroadcastEndObjectMovement(*EditedActor)
1737   Если (NotifyHook)
1739     Вызывает NotifyHook->NotifyPostChange(PropertyChangedEvent, ValueProperty)
1743 Если (bCommitted && bBeganTransaction)
1745   Вызывает GEditor->EndTransaction()
1746   Вызывает CacheDetails()
1749 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
1750 Вызывает GUnrealEd->SetPivotMovedIndependently(false)
1752 Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1026743"></a>

## FComponentTransformDetails::OnSetTransform::__anona363fa990302

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1385 · function

```
FComponentTransformDetails::OnSetTransform::__anona363fa990302()
```

Лямбда AST · строки 1385–1394

```
1384 Захват лямбды — [&]
1386 Выбор ветви — switch (Axis)
1388   Ветка EAxisList::X
1388     Возвращает EAxisList::Z
1389   Ветка EAxisList::Y
1389     Возвращает EAxisList::X
1390   Ветка EAxisList::Z
1390     Возвращает EAxisList::Y
1391   Ветка EAxisList::All
1391     Возвращает EAxisList::All
1392   Ветка default
1392     Возвращает EAxisList::X
```

<a id="sym-1026744"></a>

## FComponentTransformDetails::OnSetTransform::__anona363fa990402

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1480 · function

```
FComponentTransformDetails::OnSetTransform::__anona363fa990402(const FVector& NewComponentValue_, const FVector& OldComponentValue_)
```

Лямбда AST · строки 1480–1496

```
1479 Захват лямбды — [this, TransformField]
1481 Если (!bIsAxisDisplayLeftUpForward || TransformField != ETransformField::Rotation)
1484   Возвращает NewComponentValue_ == OldComponentValue_
1486 Иначе
1494   Возвращает ComponentTransformDetails::Private::AreRotationsEqual(NewComponentValue_, OldComponentValue_)
```

<a id="sym-1026745"></a>

## FComponentTransformDetails::OnSetTransformAxis

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1755 · function

```
void FComponentTransformDetails::OnSetTransformAxis(FVector::FReal NewValue,ETextCommit::Type CommitInfo,ETransformField::Type TransformField,EAxisList::Type Axis,bool bCommitted)
```

AST · строки 1755–1759

```
1757 Объявляет — FVector NewVector = GetAxisFilteredVector(Axis, FVector(NewValue), FVector::ZeroVector);
1758 Вызывает OnSetTransform(TransformField, Axis, NewVector, false, bCommitted)
```

<a id="sym-1026746"></a>

## FComponentTransformDetails::BeginSliderTransaction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1761 · function

```
void FComponentTransformDetails::BeginSliderTransaction(FText ActorTransaction,FText ComponentTransaction) const
```

AST · строки 1761–1809

```
1763 Объявляет — bool bBeganTransaction = false;
1764 Перебор — for (TWeakObjectPtr<UObject> ObjectPtr : SelectedObjects)
1766   Если (ObjectPtr.IsValid())
1768     Объявляет — UObject* Object = ObjectPtr.Get();
1773     Если (!bBeganTransaction)
1775       Если (Object->IsA<AActor>())
1777         Вызывает GEditor->BeginTransaction(ActorTransaction)
1779       Иначе
1781         Вызывает GEditor->BeginTransaction(ComponentTransaction)
1784       Записывает в bBeganTransaction значение true
1787     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
1788     Если (SceneComponent)
1790       Объявляет — FScopedSwitchWorldForObject WorldSwitcher(Object);
1792       Если (SceneComponent->HasAnyFlags(RF_DefaultSubObject))
1795         Вызывает SceneComponent->SetFlags(RF_Transactional)
1799       Вызывает SceneComponent->Modify()
1805 Если (!bBeganTransaction)
1807   Вызывает GEditor->BeginTransaction(ActorTransaction)
```

<a id="sym-1026747"></a>

## FComponentTransformDetails::OnBeginRotationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1811 · function

```
void FComponentTransformDetails::OnBeginRotationSlider()
```

AST · строки 1811–1836

```
1813 Объявляет — FText ActorTransaction = LOCTEXT("OnSetRotation", "Set Rotation");
1814 Объявляет — FText ComponentTransaction = LOCTEXT("OnSetRotation_ComponentDirect", "Modify Component(s)");
1815 Вызывает BeginSliderTransaction(ActorTransaction, ComponentTransaction)
1817 Записывает в bEditingRotationInUI значение true
1818 Записывает в bIsSliderTransaction значение true
1820 Перебор — for (TWeakObjectPtr<UObject> ObjectPtr : SelectedObjects)
1822   Если (ObjectPtr.IsValid())
1824     Объявляет — UObject* Object = ObjectPtr.Get();
1826     Объявляет — USceneComponent* SceneComponent = GetSceneComponentFromDetailsObject(Object);
1827     Если (SceneComponent)
1829       Объявляет — FScopedSwitchWorldForObject WorldSwitcher(Object);
1832       Записывает в ObjectToRelativeRotationMap.FindOrAdd(SceneComponent) значение SceneComponent->GetRelativeRotation()
```

<a id="sym-1026748"></a>

## FComponentTransformDetails::OnEndRotationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1838 · function

```
void FComponentTransformDetails::OnEndRotationSlider(FRotator::FReal NewValue)
```

AST · строки 1838–1844

```
1841 Записывает в bEditingRotationInUI значение false
1842 Записывает в bIsSliderTransaction значение false
1843 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026749"></a>

## FComponentTransformDetails::OnBeginLocationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1846 · function

```
void FComponentTransformDetails::OnBeginLocationSlider()
```

AST · строки 1846–1852

```
1848 Записывает в bIsSliderTransaction значение true
1849 Объявляет — FText ActorTransaction = LOCTEXT("OnSetLocation", "Set Location");
1850 Объявляет — FText ComponentTransaction = LOCTEXT("OnSetLocation_ComponentDirect", "Modify Component Location");
1851 Вызывает BeginSliderTransaction(ActorTransaction, ComponentTransaction)
```

<a id="sym-1026750"></a>

## FComponentTransformDetails::OnEndLocationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1854 · function

```
void FComponentTransformDetails::OnEndLocationSlider(FVector::FReal NewValue)
```

AST · строки 1854–1858

```
1856 Записывает в bIsSliderTransaction значение false
1857 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026751"></a>

## FComponentTransformDetails::OnBeginScaleSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1860 · function

```
void FComponentTransformDetails::OnBeginScaleSlider()
```

AST · строки 1860–1871

```
1863 Записывает в SliderScaleRatio.X значение CachedScale.X.GetValue()
1864 Записывает в SliderScaleRatio.Y значение CachedScale.Y.GetValue()
1865 Записывает в SliderScaleRatio.Z значение CachedScale.Z.GetValue()
1867 Записывает в bIsSliderTransaction значение true
1868 Объявляет — FText ActorTransaction = LOCTEXT("OnSetScale", "Set Scale");
1869 Объявляет — FText ComponentTransaction = LOCTEXT("OnSetScale_ComponentDirect", "Modify Component Scale");
1870 Вызывает BeginSliderTransaction(ActorTransaction, ComponentTransaction)
```

<a id="sym-1026752"></a>

## FComponentTransformDetails::OnEndScaleSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1873 · function

```
void FComponentTransformDetails::OnEndScaleSlider(FVector::FReal NewValue)
```

AST · строки 1873–1877

```
1875 Записывает в bIsSliderTransaction значение false
1876 Вызывает GEditor->EndTransaction()
```

<a id="sym-1026753"></a>

## FComponentTransformDetails::OnObjectsReplaced

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1879 · function

```
void FComponentTransformDetails::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1879–1894

```
1881 Объявляет — TArray<UObject*> NewSceneComponents;
1882 Перебор — for (const TWeakObjectPtr<UObject> Obj : CachedHandlesObjects)
1884   Если (UObject* Replacement = ReplacementMap.FindRef(Obj.GetEvenIfUnreachable()))
1886     Вызывает NewSceneComponents.Add(Replacement)
1890 Если (NewSceneComponents.Num())
1892   Вызывает UpdatePropertyHandlesObjects(NewSceneComponents)
```

<a id="sym-1026754"></a>

## ComponentTransformDetailsPrivate::RadiansToDegrees

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1898 · function

```
TTuple<FQuat::FReal,FQuat::FReal,FQuat::FReal> ComponentTransformDetailsPrivate::RadiansToDegrees(const TTuple<FQuat::FReal,FQuat::FReal,FQuat::FReal> & Rads)
```

AST · строки 1898–1908

```
1900 Объявляет — constexpr FQuat::FReal RadsToDegrees = (180.f / UE_PI);
1901 Объявляет — TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> Output { Rads.Get<0>() * RadsToDegrees, Rads.Get<1>() * RadsToDegrees, Rads.Get<2>() * RadsToDegrees };
1907 Возвращает Output
```

<a id="sym-1026755"></a>

## ComponentTransformDetailsPrivate::DegreesToRadians

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1910 · function

```
TTuple<FQuat::FReal,FQuat::FReal,FQuat::FReal> ComponentTransformDetailsPrivate::DegreesToRadians(const TTuple<FQuat::FReal,FQuat::FReal,FQuat::FReal> & Rads)
```

AST · строки 1910–1920

```
1912 Объявляет — constexpr FQuat::FReal DegreesToRadians = (UE_PI / 180.f);
1913 Объявляет — TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> Output { Rads.Get<0>() * DegreesToRadians, Rads.Get<1>() * DegreesToRadians, Rads.Get<2>() * DegreesToRadians };
1919 Возвращает Output
```

<a id="sym-1026756"></a>

## FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1923 · function

```
FVector FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg(const FRotator & Rotator) const
```

AST · строки 1923–1952

```
1925 Объявляет — using namespace ComponentTransformDetailsPrivate;
1926 Если (!bIsAxisDisplayLeftUpForward)
1928   Возвращает Rotator.Euler()
1931 Объявляет — FQuat Q = Rotator.Quaternion().GetNormalized();
1932 Объявляет — TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> VerseEulerRads = Q.ToLUFEuler();
1935 Объявляет — auto SanitizeFloat = [](FQuat::FReal Val)->FQuat::FReal { if (FMath::IsNearlyZero(Val)) { return 0.0; } return Val; };
1944 Объявляет — FVector VerseEulerRadsV { SanitizeFloat(VerseEulerRads.Get<0>()), SanitizeFloat(VerseEulerRads.Get<1>()), SanitizeFloat(VerseEulerRads.Get<2>()) };
1950 Объявляет — FVector VerseEulerDegrees = FMath::RadiansToDegrees(VerseEulerRadsV);
1951 Возвращает VerseEulerDegrees
```

<a id="sym-1026757"></a>

## FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg::__anona363fa990502

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1936 · function

```
FQuat::FReal FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg::__anona363fa990502(FQuat::FReal Val)
```

Лямбда AST · строки 1936–1942

```
1935 Захват лямбды — []
1937 Если (FMath::IsNearlyZero(Val))
1939   Возвращает 0.0
1941 Возвращает Val
```

<a id="sym-1026758"></a>

## FComponentTransformDetails::ConvertToUnrealSpace_EulerDeg

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.cpp, строка 1954 · function

```
FRotator FComponentTransformDetails::ConvertToUnrealSpace_EulerDeg(const FVector & Rotation) const
```

AST · строки 1954–1977

```
1956 Объявляет — using namespace ComponentTransformDetailsPrivate;
1957 Если (!bIsAxisDisplayLeftUpForward)
1959   Возвращает FRotator::MakeFromEuler(Rotation)
1962 Объявляет — const FVector RotationRads = FMath::DegreesToRadians(Rotation);
1964 Объявляет — TTuple<FQuat::FReal, FQuat::FReal, FQuat::FReal> RotationRadsT = { RotationRads.X, RotationRads.Y, RotationRads.Z };
1972 Объявляет — FQuat Quat = FQuat::MakeFromLUFEuler(RotationRadsT);
1973 Вызывает Quat.Normalize()
1975 Объявляет — FRotator Result(Quat);
1976 Возвращает Result
```

<a id="sym-1026759"></a>

## FComponentTransformDetails::FComponentTransformDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 51 · prototype

```
FComponentTransformDetails::FComponentTransformDetails(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects,const FSelectedActorInfo & InSelectedActorInfo,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026684)

<a id="sym-1026760"></a>

## FComponentTransformDetails::~FComponentTransformDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 52 · prototype

```
FComponentTransformDetails::~FComponentTransformDetails()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026685)

<a id="sym-1026761"></a>

## FComponentTransformDetails::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 54 · function

```
void FComponentTransformDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1026762"></a>

## FComponentTransformDetails::GenerateChildContent

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 55 · prototype

```
void FComponentTransformDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1026763"></a>

## FComponentTransformDetails::RequiresTick

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 56 · function

```
bool FComponentTransformDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1026764"></a>

## FComponentTransformDetails::GetName

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 57 · function

```
FName FComponentTransformDetails::GetName() const
```

AST · строки 57–57

```
57 Возвращает "Transform"
```

<a id="sym-1026765"></a>

## FComponentTransformDetails::InitiallyCollapsed

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 58 · function

```
bool FComponentTransformDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1026766"></a>

## FComponentTransformDetails::Tick

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 59 · prototype

```
void FComponentTransformDetails::Tick(float DeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1026767"></a>

## FComponentTransformDetails::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 60 · function

```
void FComponentTransformDetails::SetOnRebuildChildren(FSimpleDelegate OnRebuildChildren)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1026768"></a>

## FComponentTransformDetails::HideTransformField

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 62 · function

```
void FComponentTransformDetails::HideTransformField(const ETransformField::Type InTransformField)
```

AST · строки 62–65

```
64 Обновляет HiddenFieldMask операцией |= с (1 << InTransformField)
```

<a id="sym-1026769"></a>

## FComponentTransformDetails::CacheDetails

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 69 · prototype

```
void FComponentTransformDetails::CacheDetails()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026740)

Комментарий исходника

```
Caches some information of the actor (transform, locked location) for the user input boxes
```

<a id="sym-1026770"></a>

## FComponentTransformDetails::GetIsEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 72 · prototype

```
bool FComponentTransformDetails::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026704)

Комментарий исходника

```
@return Whether the transform details panel should be enabled (editable) or not (read-only / greyed out)
```

<a id="sym-1026771"></a>

## FComponentTransformDetails::GetIsLocationEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 73 · prototype

```
bool FComponentTransformDetails::GetIsLocationEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026705)

<a id="sym-1026772"></a>

## FComponentTransformDetails::GetIsRotationEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 74 · prototype

```
bool FComponentTransformDetails::GetIsRotationEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026706)

<a id="sym-1026773"></a>

## FComponentTransformDetails::GetIsScaleEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 75 · prototype

```
bool FComponentTransformDetails::GetIsScaleEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026707)

<a id="sym-1026774"></a>

## FComponentTransformDetails::GetIsTransformComponentEnabled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 76 · prototype

```
bool FComponentTransformDetails::GetIsTransformComponentEnabled(FName ComponentName) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026708)

<a id="sym-1026775"></a>

## FComponentTransformDetails::GetAxisFilteredVector

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 79 · prototype

```
FVector FComponentTransformDetails::GetAxisFilteredVector(EAxisList::Type Axis,const FVector & NewValue,const FVector & OldValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026741)

Комментарий исходника

```
Sets a vector based on two source vectors and an axis list
```

<a id="sym-1026776"></a>

## FComponentTransformDetails::OnSetTransform

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 90 · prototype

```
void FComponentTransformDetails::OnSetTransform(ETransformField::Type TransformField,EAxisList::Type Axis,FVector NewValue,bool bMirror,bool bCommitted)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026742)

Комментарий исходника

```
Sets the selected object(s) axis to passed in value

@param TransformField	The field (location/rotation/scale) to modify
@param Axis				Bitfield of which axis to set, can be multiple
@param NewValue			The new vector values, it only uses the ones with specified axis
@param bMirror			If true, set the value to it's inverse instead of using NewValue
@param bCommittted		True if the value was committed, false is the value comes from the slider
```

<a id="sym-1026777"></a>

## FComponentTransformDetails::OnSetTransformAxis

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 101 · prototype

```
void FComponentTransformDetails::OnSetTransformAxis(FVector::FReal NewValue,ETextCommit::Type CommitInfo,ETransformField::Type TransformField,EAxisList::Type Axis,bool bCommitted)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026745)

Комментарий исходника

```
Sets a single axis value, called from UI

@param TransformField	The field (location/rotation/scale) to modify
@param NewValue			The new translation value
@param CommitInfo		Whether or not this was committed from pressing enter or losing focus
@param Axis				Bitfield of which axis to set, can be multiple
@param bCommittted		true if the value was committed, false is the value comes from the slider
```

<a id="sym-1026778"></a>

## FComponentTransformDetails::BeginSliderTransaction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 108 · prototype

```
void FComponentTransformDetails::BeginSliderTransaction(FText ActorTransaction,FText ComponentTransaction) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026746)

Комментарий исходника

```
Helper to begin a new transaction for a slider interaction. 
@param ActorTransaction		The name to give the transaction when changing an actor transform.
@param ComponentTransaction	The name to give the transaction when directly editing a component transform.
```

<a id="sym-1026779"></a>

## FComponentTransformDetails::OnBeginRotationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 111 · prototype

```
void FComponentTransformDetails::OnBeginRotationSlider()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026747)

Комментарий исходника

```
Called when the one of the axis sliders for object rotation begins to change for the first time
```

<a id="sym-1026780"></a>

## FComponentTransformDetails::OnEndRotationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 114 · prototype

```
void FComponentTransformDetails::OnEndRotationSlider(FRotator::FReal NewValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026748)

Комментарий исходника

```
Called when the one of the axis sliders for object rotation is released
```

<a id="sym-1026781"></a>

## FComponentTransformDetails::OnBeginLocationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 117 · prototype

```
void FComponentTransformDetails::OnBeginLocationSlider()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026749)

Комментарий исходника

```
Called when one of the axis sliders for object location begins to change
```

<a id="sym-1026782"></a>

## FComponentTransformDetails::OnEndLocationSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 120 · prototype

```
void FComponentTransformDetails::OnEndLocationSlider(FVector::FReal NewValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026750)

Комментарий исходника

```
Called when one of the axis sliders for object location is released
```

<a id="sym-1026783"></a>

## FComponentTransformDetails::OnBeginScaleSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 123 · prototype

```
void FComponentTransformDetails::OnBeginScaleSlider()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026751)

Комментарий исходника

```
Called when one of the axis sliders for object scale begins to change
```

<a id="sym-1026784"></a>

## FComponentTransformDetails::OnEndScaleSlider

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 126 · prototype

```
void FComponentTransformDetails::OnEndScaleSlider(FVector::FReal NewValue)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026752)

Комментарий исходника

```
Called when one of the axis sliders for object scale is released
```

<a id="sym-1026785"></a>

## FComponentTransformDetails::GetPreserveScaleRatioImage

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 129 · prototype

```
const FSlateBrush * FComponentTransformDetails::GetPreserveScaleRatioImage() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026709)

Комментарий исходника

```
@return Icon to use in the preserve scale ratio check box
```

<a id="sym-1026786"></a>

## FComponentTransformDetails::IsPreserveScaleRatioChecked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 132 · prototype

```
ECheckBoxState FComponentTransformDetails::IsPreserveScaleRatioChecked() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026710)

Комментарий исходника

```
@return The state of the preserve scale ratio checkbox
```

<a id="sym-1026787"></a>

## FComponentTransformDetails::OnPreserveScaleRatioToggled

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 137 · prototype

```
void FComponentTransformDetails::OnPreserveScaleRatioToggled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026711)

Комментарий исходника

```
Called when the preserve scale ratio checkbox is toggled
```

<a id="sym-1026788"></a>

## FComponentTransformDetails::BuildTransformFieldLabel

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 145 · prototype

```
TSharedRef<SWidget> FComponentTransformDetails::BuildTransformFieldLabel(ETransformField::Type TransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026686)

Комментарий исходника

```
Builds a transform field label

@param TransformField The field to build the label for
@return The label widget
```

<a id="sym-1026789"></a>

## FComponentTransformDetails::GetTransformFieldText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 153 · prototype

```
FText FComponentTransformDetails::GetTransformFieldText(ETransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026687)

Комментарий исходника

```
Gets display text for a transform field

@param TransformField	The field to get the text for
@return The text label for TransformField
```

<a id="sym-1026790"></a>

## FComponentTransformDetails::GetLocationText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 158 · prototype

```
FText FComponentTransformDetails::GetLocationText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026712)

Комментарий исходника

```
@return the text to display for translation
```

<a id="sym-1026791"></a>

## FComponentTransformDetails::GetRotationText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 163 · prototype

```
FText FComponentTransformDetails::GetRotationText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026713)

Комментарий исходника

```
@return the text to display for rotation
```

<a id="sym-1026792"></a>

## FComponentTransformDetails::GetScaleText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 168 · prototype

```
FText FComponentTransformDetails::GetScaleText() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026714)

Комментарий исходника

```
@return the text to display for scale
```

<a id="sym-1026793"></a>

## FComponentTransformDetails::OnSetAbsoluteTransform

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 175 · prototype

```
void FComponentTransformDetails::OnSetAbsoluteTransform(ETransformField::Type TransformField,bool bAbsoluteEnabled)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026715)

Комментарий исходника

```
Sets relative transform on the specified field

@param The field that should be set to relative
```

<a id="sym-1026794"></a>

## FComponentTransformDetails::IsAbsoluteTransformChecked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 178 · prototype

```
bool FComponentTransformDetails::IsAbsoluteTransformChecked(ETransformField::Type TransformField,bool bAbsoluteEnabled=true) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026716)

Комментарий исходника

```
@return true if Absolute flag of transform type matches passed in bCheckAbsolute
```

<a id="sym-1026795"></a>

## FComponentTransformDetails::CanChangeAbsoluteFlag

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 181 · prototype

```
bool FComponentTransformDetails::CanChangeAbsoluteFlag(ETransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026717)

Комментарий исходника

```
@return true if Absolute flag of transform can be changed
```

<a id="sym-1026796"></a>

## FComponentTransformDetails::OnCanCopy

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 184 · prototype

```
bool FComponentTransformDetails::OnCanCopy(ETransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026688)

Комментарий исходника

```
@return true of copy is enabled for the specified field
```

<a id="sym-1026797"></a>

## FComponentTransformDetails::OnCopy

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 189 · prototype

```
void FComponentTransformDetails::OnCopy(ETransformField::Type TransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026689)

Комментарий исходника

```
Copies the specified transform field to the clipboard
```

<a id="sym-1026798"></a>

## FComponentTransformDetails::OnCopyToText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 191 · prototype

```
void FComponentTransformDetails::OnCopyToText(TSharedPtr<IPropertyHandle> PropertyHandle,FString & Text,const TOptional<FGuid> & InOperationId,ETransformField::Type InTransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026690)

<a id="sym-1026799"></a>

## FComponentTransformDetails::CopyToText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 193 · prototype

```
void FComponentTransformDetails::CopyToText(FString & Text,ETransformField::Type InTransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026691)

<a id="sym-1026800"></a>

## FComponentTransformDetails::OnPaste

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 199 · prototype

```
void FComponentTransformDetails::OnPaste(ETransformField::Type TransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026692)

Комментарий исходника

```
Pastes the specified transform field from the clipboard
```

<a id="sym-1026801"></a>

## FComponentTransformDetails::OnPasteFromText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 201 · prototype

```
void FComponentTransformDetails::OnPasteFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId,ETransformField::Type InTransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026693)

<a id="sym-1026802"></a>

## FComponentTransformDetails::PasteFromText

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 203 · prototype

```
void FComponentTransformDetails::PasteFromText(const FString & InTag,const FString & InText,ETransformField::Type InTransformField)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026694)

<a id="sym-1026803"></a>

## FComponentTransformDetails::CreateCopyAction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 208 · prototype

```
FUIAction FComponentTransformDetails::CreateCopyAction(ETransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026695)

Комментарий исходника

```
Creates a UI action for copying a specified transform field
```

<a id="sym-1026804"></a>

## FComponentTransformDetails::CreatePasteAction

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 213 · prototype

```
FUIAction FComponentTransformDetails::CreatePasteAction(ETransformField::Type TransformField) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026696)

Комментарий исходника

```
Creates a UI action for pasting a specified transform field
```

<a id="sym-1026805"></a>

## FComponentTransformDetails::OnLocationResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 216 · prototype

```
void FComponentTransformDetails::OnLocationResetClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026729)

Комментарий исходника

```
Called when the "Reset to Default" button for the location has been clicked
```

<a id="sym-1026806"></a>

## FComponentTransformDetails::OnRotationResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 219 · prototype

```
void FComponentTransformDetails::OnRotationResetClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026731)

Комментарий исходника

```
Called when the "Reset to Default" button for the rotation has been clicked
```

<a id="sym-1026807"></a>

## FComponentTransformDetails::OnScaleResetClicked

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 222 · prototype

```
void FComponentTransformDetails::OnScaleResetClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026733)

Комментарий исходника

```
Called when the "Reset to Default" button for the scale has been clicked
```

<a id="sym-1026808"></a>

## FComponentTransformDetails::ExtendXScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 225 · prototype

```
void FComponentTransformDetails::ExtendXScaleContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026734)

Комментарий исходника

```
Extend the context menu for the X component
```

<a id="sym-1026809"></a>

## FComponentTransformDetails::ExtendYScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 227 · prototype

```
void FComponentTransformDetails::ExtendYScaleContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026735)

Комментарий исходника

```
Extend the context menu for the Y component
```

<a id="sym-1026810"></a>

## FComponentTransformDetails::ExtendZScaleContextMenu

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 229 · prototype

```
void FComponentTransformDetails::ExtendZScaleContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026736)

Комментарий исходника

```
Extend the context menu for the Z component
```

<a id="sym-1026811"></a>

## FComponentTransformDetails::OnXScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 232 · prototype

```
void FComponentTransformDetails::OnXScaleMirrored()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026737)

Комментарий исходника

```
Called when the X axis scale is mirrored
```

<a id="sym-1026812"></a>

## FComponentTransformDetails::OnYScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 234 · prototype

```
void FComponentTransformDetails::OnYScaleMirrored()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026738)

Комментарий исходника

```
Called when the Y axis scale is mirrored
```

<a id="sym-1026813"></a>

## FComponentTransformDetails::OnZScaleMirrored

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 236 · prototype

```
void FComponentTransformDetails::OnZScaleMirrored()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026739)

Комментарий исходника

```
Called when the Z axis scale is mirrored
```

<a id="sym-1026814"></a>

## FComponentTransformDetails::GetLocationX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 239 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationX() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026719)

Комментарий исходника

```
@return The X component of location
```

<a id="sym-1026815"></a>

## FComponentTransformDetails::GetLocationY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 241 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationY() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026720)

Комментарий исходника

```
@return The Y component of location
```

<a id="sym-1026816"></a>

## FComponentTransformDetails::GetLocationZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 243 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetLocationZ() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026721)

Комментарий исходника

```
@return The Z component of location
```

<a id="sym-1026817"></a>

## FComponentTransformDetails::GetLocationResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 245 · prototype

```
bool FComponentTransformDetails::GetLocationResetVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026728)

Комментарий исходника

```
@return The visibility of the "Reset to Default" button for the location component
```

<a id="sym-1026818"></a>

## FComponentTransformDetails::GetRotationX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 248 · prototype

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationX() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026722)

Комментарий исходника

```
@return The X component of rotation
```

<a id="sym-1026819"></a>

## FComponentTransformDetails::GetRotationY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 250 · prototype

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationY() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026723)

Комментарий исходника

```
@return The Y component of rotation
```

<a id="sym-1026820"></a>

## FComponentTransformDetails::GetRotationZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 252 · prototype

```
TOptional<FRotator::FReal> FComponentTransformDetails::GetRotationZ() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026724)

Комментарий исходника

```
@return The Z component of rotation
```

<a id="sym-1026821"></a>

## FComponentTransformDetails::GetRotationResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 254 · prototype

```
bool FComponentTransformDetails::GetRotationResetVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026730)

Комментарий исходника

```
@return The visibility of the "Reset to Default" button for the rotation component
```

<a id="sym-1026822"></a>

## FComponentTransformDetails::GetScaleX

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 257 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleX() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026725)

Комментарий исходника

```
@return The X component of scale
```

<a id="sym-1026823"></a>

## FComponentTransformDetails::GetScaleY

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 259 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleY() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026726)

Комментарий исходника

```
@return The Y component of scale
```

<a id="sym-1026824"></a>

## FComponentTransformDetails::GetScaleZ

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 261 · prototype

```
TOptional<FVector::FReal> FComponentTransformDetails::GetScaleZ() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026727)

Комментарий исходника

```
@return The Z component of scale
```

<a id="sym-1026825"></a>

## FComponentTransformDetails::GetScaleResetVisibility

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 263 · prototype

```
bool FComponentTransformDetails::GetScaleResetVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026732)

Комментарий исходника

```
@return The visibility of the "Reset to Default" button for the scale component
```

<a id="sym-1026826"></a>

## FComponentTransformDetails::CacheCommonLocationUnits

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 266 · prototype

```
void FComponentTransformDetails::CacheCommonLocationUnits()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026699)

Комментарий исходника

```
Cache a single unit to display all location components in
```

<a id="sym-1026827"></a>

## FComponentTransformDetails::FindOrCreatePropertyHandle

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 269 · prototype

```
TSharedPtr<IPropertyHandle> FComponentTransformDetails::FindOrCreatePropertyHandle(FName PropertyName,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026700)

Комментарий исходника

```
Get a property handle from a property name.
```

<a id="sym-1026828"></a>

## FComponentTransformDetails::UpdatePropertyHandlesObjects

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 271 · prototype

```
void FComponentTransformDetails::UpdatePropertyHandlesObjects(const TArray<UObject * > NewSceneComponents)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026702)

Комментарий исходника

```
Update the outer objects of the property handles generated from this transform.
```

<a id="sym-1026829"></a>

## FComponentTransformDetails::OnObjectsReplaced

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 274 · prototype

```
void FComponentTransformDetails::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026753)

Комментарий исходника

```
Delegate called when the OnObjectsReplaced is broadcast by the engine.
```

<a id="sym-1026830"></a>

## FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 279 · prototype

```
FVector FComponentTransformDetails::ConvertFromUnrealSpace_EulerDeg(const FRotator & Rotator) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026756)

Комментарий исходника

```
Gets Euler angles from Unreal's Rotator space and converts to the display/edit space
If display space is the Rotator space, then just Euler()
Otherwise performs handedness and rotation order calculations
```

<a id="sym-1026831"></a>

## FComponentTransformDetails::ConvertToUnrealSpace_EulerDeg

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 282 · prototype

```
FRotator FComponentTransformDetails::ConvertToUnrealSpace_EulerDeg(const FVector & Rotation) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026758)

Комментарий исходника

```
Converts back to Unreal's Rotator if display space is different than Rotator's space
Assumes that the Rotation provided is in degrees
```

<a id="sym-1026832"></a>

## FComponentTransformDetails::FOptionalVector::Set

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 292 · function

```
void FComponentTransformDetails::FOptionalVector::Set(const FVector & InVec)
```

AST · строки 292–297

```
294 Записывает в X значение InVec.X
295 Записывает в Y значение InVec.Y
296 Записывает в Z значение InVec.Z
```

<a id="sym-1026833"></a>

## FComponentTransformDetails::FOptionalVector::Set

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 302 · function

```
void FComponentTransformDetails::FOptionalVector::Set(const FRotator & InRot)
```

AST · строки 302–307

```
304 Записывает в X значение InRot.Roll
305 Записывает в Y значение InRot.Pitch
306 Записывает в Z значение InRot.Yaw
```

<a id="sym-1026834"></a>

## FComponentTransformDetails::FOptionalVector::IsSet

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 310 · function

```
bool FComponentTransformDetails::FOptionalVector::IsSet() const
```

AST · строки 310–314

```
313 Возвращает X.IsSet() && Y.IsSet() && Z.IsSet()
```

<a id="sym-1026835"></a>

## FComponentTransformDetails::FOptionalVector::ToVector

Source/Editor/DetailCustomizations/Private/ComponentTransformDetails.h, строка 316 · function

```
FVector FComponentTransformDetails::FOptionalVector::ToVector() const
```

AST · строки 316–320

```
318 Вызывает check(IsSet())
319 Возвращает FVector(X.GetValue(), Y.GetValue(), Z.GetValue())
```

<a id="sym-1026836"></a>

## FCompositeRerouteCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FCompositeRerouteCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FCompositeRerouteCustomization())
```

<a id="sym-1026837"></a>

## FCompositeRerouteCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.cpp, строка 18 · function

```
void FCompositeRerouteCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-1026838"></a>

## FCompositeRerouteCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.cpp, строка 23 · function

```
void FCompositeRerouteCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–36

```
25 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCompositeReroute, Name))->CreatePropertyValueWidget() ]
```

<a id="sym-1026839"></a>

## FCompositeRerouteCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCompositeRerouteCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026836)

Комментарий исходника

```
Makes a new instance of this property customization
```

<a id="sym-1026840"></a>

## FCompositeRerouteCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.h, строка 15 · prototype

```
void FCompositeRerouteCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026837)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026841"></a>

## FCompositeRerouteCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CompositeRerouteCustomization.h, строка 16 · prototype

```
void FCompositeRerouteCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026838)

<a id="sym-1026842"></a>

## FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 26 · function

```
FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder(UAnimSequence * InAnimSequence)
```

AST · строки 26–48

```
26 Инициализирует — : WeakAnimSequence(InAnimSequence)
28 Записывает в CurrentTargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
29 Записывает в SelectedPlatformName значение CurrentTargetPlatform->CookingDeviceProfileName()
31 Перебор — for (const FName& PlatformName : PlatformInfo::GetAllVanillaPlatformNames())
33   Вызывает PlatformsList.Add(MakeShared<FString>(PlatformName.ToString()))
36 Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfo::GetPlatformInfoArray())
38   Если (PlatformInfo->PlatformType == EBuildTargetType::Game || PlatformInfo->PlatformType == EBuildTargetType::Program)
40     Переходит к следующей итерации — continue;
43   Вызывает PlatformsList.Add(MakeShared<FString>(PlatformInfo->Name.ToString()))
46 Вызывает PlatformsList.Sort([](TSharedPtr<FString> A, TSharedPtr<FString> B) { return *A < *B; })
47 Вызывает ensure(PlatformsList.ContainsByPredicate([this](TSharedPtr<FString> SharedPlatform) { return *SharedPlatform == CurrentTargetPlatform->IniPlatformName(); }))
```

<a id="sym-1026843"></a>

## FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder::__anon8c5ba8a00102

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 46 · function

```
FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder::__anon8c5ba8a00102(TSharedPtr<FString> A, TSharedPtr<FString> B)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает *A < *B
```

<a id="sym-1026844"></a>

## FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder::__anon8c5ba8a00202

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 47 · function

```
FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder::__anon8c5ba8a00202(TSharedPtr<FString> SharedPlatform)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [this]
47 Возвращает *SharedPlatform == CurrentTargetPlatform->IniPlatformName()
```

<a id="sym-1026845"></a>

## FCompressedAnimationDataNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 50 · function

```
void FCompressedAnimationDataNodeBuilder::Tick(float DeltaTime)
```

AST · строки 50–61

```
52 Если (const UAnimSequence* Sequence = WeakAnimSequence.Get())
54   Объявляет — const bool bHasCompressionData = Sequence->HasCompressedDataForPlatform(CurrentTargetPlatform);
55   Если (bCachedHasCompressionData != bHasCompressionData )
57     Записывает в bCachedHasCompressionData значение bHasCompressionData
58     Вызывает OnRegenerateChildren.Execute()
```

<a id="sym-1026846"></a>

## FCompressedAnimationDataNodeBuilder::GetSelectedPlatformBrush

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 63 · function

```
const FSlateBrush * FCompressedAnimationDataNodeBuilder::GetSelectedPlatformBrush() const
```

AST · строки 63–72

```
65 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(SelectedPlatformName));
66 Если (PlatformInfo != nullptr)
68   Возвращает FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal))
71 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1026847"></a>

## FCompressedAnimationDataNodeBuilder::OnGeneratePlatformListWidget

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 74 · function

```
TSharedRef<SWidget> FCompressedAnimationDataNodeBuilder::OnGeneratePlatformListWidget(TSharedPtr<FString> Platform)
```

AST · строки 74–94

```
76 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(*Platform));
77 Если (PlatformInfo != nullptr)
79   Объявляет — const float Indent = PlatformInfo->IsVanilla() ? 0.f : 16.f;
81   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4+Indent) [ SNew(STextBlock) .Text(PlatformInfo->DisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-1026848"></a>

## FCompressedAnimationDataNodeBuilder::OnPlatformSelectionChanged

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 96 · function

```
void FCompressedAnimationDataNodeBuilder::OnPlatformSelectionChanged(TSharedPtr<FString> Platform,ESelectInfo::Type InSelectInfo)
```

AST · строки 96–115

```
98 Если (Platform.IsValid())
100   Записывает в SelectedPlatformName значение *Platform
103 Объявляет — const FName PlatformName(*Platform);
104 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformName);
105 Записывает в CurrentTargetPlatform значение GetTargetPlatformManagerRef().FindTargetPlatform(PlatformName)
107 Вызывает check(CurrentTargetPlatform)
109 Если (UAnimSequence* Sequence = WeakAnimSequence.Get())
111   Вызывает Sequence->BeginCacheDerivedData(CurrentTargetPlatform)
112   Записывает в bCachedHasCompressionData значение false
113   Вызывает OnRegenerateChildren.Execute()
```

<a id="sym-1026849"></a>

## FCompressedAnimationDataNodeBuilder::GetSelectedPlatformName

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 117 · function

```
FText FCompressedAnimationDataNodeBuilder::GetSelectedPlatformName() const
```

Возвращает результат FText::FromString с аргументами SelectedPlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FText::FromString(SelectedPlatformName)
```

<a id="sym-1026850"></a>

## FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 122 · function

```
void FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 122–191

```
124 Операция — NodeRow.NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(FMargin(0,2,0,2)) .OnClicked_Lambda( [this]() { bExpanded = !bExpanded; OnToggleExpansion.ExecuteIfBound(bExpanded); return FReply::Handled(); } ) .ForegroundColor( FSlateColor::UseForeground() ) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { return LOCTEXT("CompressedAnimationDataLabel", "Compressed Animation Data"); }) ] ] ]
146 Операция — NodeRow.ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&PlatformsList) .InitiallySelectedItem(*PlatformsList.FindByPredicate([this](TSharedPtr<FString> SharedPlatform) { return *SharedPlatform == CurrentTargetPlatform->CookingDeviceProfileName();})) .OnGenerateWidget_Static(&FCompressedAnimationDataNodeBuilder::OnGeneratePlatformListWidget) .OnSelectionChanged_Raw(this, &FCompressedAnimationDataNodeBuilder::OnPlatformSelectionChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image_Raw(this, &FCompressedAnimationDataNodeBuilder::GetSelectedPlatformBrush) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text_Raw(this, &FCompressedAnimationDataNodeBuilder::GetSelectedPlatformName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SThrobber) .Visibility_Raw(this, &FCompressedAnimationDataNodeBuilder::GetCompressionIndicatorVisibility) .ToolTipText(LOCTEXT("CompressionTooltip", "Waiting for compressed data...")) ] ]
```

<a id="sym-1026851"></a>

## FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00302

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 132 · function

```
FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00302()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Записывает в bExpanded значение !bExpanded
132 Вызывает OnToggleExpansion.ExecuteIfBound(bExpanded)
132 Возвращает FReply::Handled()
```

<a id="sym-1026852"></a>

## FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00402

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 139 · function

```
FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00402()
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [this]
140 Возвращает LOCTEXT("CompressedAnimationDataLabel", "Compressed Animation Data")
```

<a id="sym-1026853"></a>

## FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00502

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 153 · function

```
FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent::__anon8c5ba8a00502(TSharedPtr<FString> SharedPlatform)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает *SharedPlatform == CurrentTargetPlatform->CookingDeviceProfileName()
```

<a id="sym-1026854"></a>

## FCompressedAnimationDataNodeBuilder::GetCompressionIndicatorVisibility

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 193 · function

```
EVisibility FCompressedAnimationDataNodeBuilder::GetCompressionIndicatorVisibility() const
```

AST · строки 193–200

```
195 Если (const UAnimSequence* Sequence = WeakAnimSequence.Get())
197   Возвращает Sequence->HasCompressedDataForPlatform(CurrentTargetPlatform) ? EVisibility::Collapsed : EVisibility::Visible
199 Возвращает EVisibility::Collapsed
```

<a id="sym-1026855"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 202 · function

```
void FCompressedAnimationDataNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 202–562

```
204 Объявляет — auto GetCompressedData = [this]() -> UAnimSequence::FScopedCompressedAnimSequence { const UAnimSequence* Sequence = WeakAnimSequence.Get(); check(Sequence); return Sequence->GetCompressedData(CurrentTargetPlatform); };
211 Объявляет — TAttribute<EVisibility> VisibilityAttribute = TAttribute<EVisibility>::Create([this]() -> EVisibility { const UAnimSequence* Sequence = WeakAnimSequence.Get(); check(Sequence); return Sequence->GetCompressedData(CurrentTargetPlatform).Get().IsValid(Sequence) ? EVisibility::Visible : EVisibility::Collapsed; });
218 Объявляет — FNumberFormattingOptions Options;
219 Записывает в Options.MaximumFractionalDigits значение 3
220 Объявляет — const FText InvalidText = LOCTEXT("InvalidData", "Invalid");
223 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("CompressedDataHash", "Compressed Data Hash")) .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedDataHash", "Compressed Data Hash")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText]() -> FText { if (const UAnimSequence* AnimSequence = WeakAnimSequence.Get()) { const FIoHash Hash = AnimSequence->GetDerivedDataKeyHash(CurrentTargetPlatform); const FString HashString = LexToString(Hash); return FText::FromString(HashString); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
250 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("UncompressedSize", "Uncompressed (source) Data Size")) .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("UncompressedSize", "Uncompressed (source) Data Size")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get())) { return FText::AsMemory(Data.Get().CompressedRawDataSize, &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
276 Вызывает ChildrenBuilder.AddCustomRow(LOCTEXT("CompressedDataSize", "Compressed Data Size")) .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedSize", "Compressed Data Size")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get())) { return FText::AsMemory((Data.Get().CompressedDataStructure ? Data.Get().CompressedDataStructure->GetApproxCompressedSize() : 0) + Data.Get().CompressedCurveByteStream.Num(), &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
301 Объявляет — const FName BoneGroupName("BoneGroup");
302 Объявляет — IDetailGroup& BoneGroup = ChildrenBuilder.AddGroup(BoneGroupName, LOCTEXT("BoneGroupLabel", "Bone Data"), true);
305 Вызывает BoneGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedBoneSize", "Compressed Bone Data Size")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get())) { return FText::AsMemory(Data.Get().CompressedDataStructure ? Data.Get().CompressedDataStructure->GetApproxCompressedSize() : 0, &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
331 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
332 Объявляет — const TArray<FTrackToSkeletonMap>& Tracks = Data.Get().CompressedTrackToSkeletonMapTable;
333 Объявляет — const int32 NumTracks = Tracks.Num();
334 Объявляет — const UAnimSequence* Sequence = WeakAnimSequence.Get();
335 Объявляет — const USkeleton* Skeleton = Sequence ? Sequence->GetSkeleton() : nullptr;
336 Если (NumTracks && Skeleton)
338   Объявляет — const FName CompressedTrackNamesGroup("CompressedTrackNamesGroup");
339   Объявляет — IDetailGroup& CompressedTrackNameGroup = BoneGroup.AddGroup(CompressedTrackNamesGroup, LOCTEXT("CompressedTrackLabel", "Compressed Track Names"));
341   Операция — CompressedTrackNameGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedTrackLabel", "Compressed Track Names")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("NumCompressedBonesFormat", "Number of Tracks: {0}"), FText::AsNumber(NumTracks))) ]
354   Цикл — for (int32 Index = 0; Index < NumTracks; ++Index)
356     Объявляет — const int32 SkeletonIndex = Data.Get().GetSkeletonIndexFromTrackIndex(Index);
358     Вызывает CompressedTrackNameGroup.AddWidgetRow() .WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(Skeleton->GetReferenceSkeleton().GetBoneName(SkeletonIndex))) ] ] .Visibility(VisibilityAttribute)
379 Объявляет — const FName CompressedBoneErrorStats("CompressedBoneErrorStats");
380 Объявляет — IDetailGroup& CompressedBoneErrorStatGroup = BoneGroup.AddGroup(CompressedBoneErrorStats, LOCTEXT("BoneErrorStatGroupLabel", "Bone Compression Statistics"));
382 Вызывает CompressedBoneErrorStatGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("AverageErrorLabel", "Average Error")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid()) { return FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.AverageError); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
406 Вызывает CompressedBoneErrorStatGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaximumErrorLabel", "Maximum Error")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid()) { return FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxError, &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
430 Вызывает CompressedBoneErrorStatGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxErrorTimeLabel", "Maximum Error Time-Interval")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid()) { return FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxErrorTime, &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
454 Вызывает CompressedBoneErrorStatGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MaxErrorBoneLabel", "Maximum Error Bone Name")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid()) { FName BoneName = NAME_None; const int32 ErrorBoneIndex = Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxErrorBone; if (const UAnimSequence* AnimSequence = WeakAnimSequence.Get()) { if (const USkeleton* Skeleton = AnimSequence->GetSkeleton()) { BoneName = Skeleton->GetReferenceSkeleton().GetBoneName(ErrorBoneIndex); } } return FText::Format(LOCTEXT("MaxErrorBoneNameFormat", "{0}"), FText::FromName(BoneName)); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
489 Объявляет — const FName CurveGroupName("CurveGroup");
490 Объявляет — IDetailGroup& CurveGroup = ChildrenBuilder.AddGroup(BoneGroupName, LOCTEXT("CurveGroupLabel", "Curve Data"), true);
493 Вызывает CurveGroup.AddWidgetRow() .NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedCurveSize", "Compressed Curve Data Size")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this, GetCompressedData, InvalidText, Options]() -> FText { UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData(); if (Data.Get().IsValid(WeakAnimSequence.Get())) { return FText::AsMemory(Data.Get().CompressedCurveByteStream.Num(), &Options); } return InvalidText; }) ] .Visibility(VisibilityAttribute)
519 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
520 Объявляет — const TArray<FAnimCompressedCurveIndexedName>& IndexedNames = Data.Get().IndexedCurveNames;
521 Если (IndexedNames.Num())
523   Объявляет — const FName CompressedCurveNamesGroup("CompressedCurveNamesGroup");
524   Объявляет — IDetailGroup& CompressedCurveNameGroup = CurveGroup.AddGroup(CompressedCurveNamesGroup, LOCTEXT("CompressedCurvesLabel", "Compressed Curve Names"));
525   Операция — CompressedCurveNameGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("CompressedCurvesLabel", "Compressed Curve Names")) ] .ValueWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("NumCompressedCurvesFormat", "Number of Curves: {0}"), FText::AsNumber(IndexedNames.Num()))) ]
539   Объявляет — const int32 NumCurves = IndexedNames.Num();
540   Цикл — for (int32 Index = 0; Index < NumCurves; ++Index)
542     Вызывает CompressedCurveNameGroup.AddWidgetRow() .WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromName(IndexedNames[Index].CurveName)) ] ] .Visibility(VisibilityAttribute)
```

<a id="sym-1026856"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00602

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 205 · function

```
UAnimSequence::FScopedCompressedAnimSequence FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00602()
```

Лямбда AST · строки 205–209

```
204 Захват лямбды — [this]
206 Объявляет — const UAnimSequence* Sequence = WeakAnimSequence.Get();
207 Вызывает check(Sequence)
208 Возвращает Sequence->GetCompressedData(CurrentTargetPlatform)
```

<a id="sym-1026857"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00702

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 212 · function

```
EVisibility FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00702()
```

Лямбда AST · строки 212–216

```
211 Захват лямбды — [this]
213 Объявляет — const UAnimSequence* Sequence = WeakAnimSequence.Get();
214 Вызывает check(Sequence)
215 Возвращает Sequence->GetCompressedData(CurrentTargetPlatform).Get().IsValid(Sequence) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1026858"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00802

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 235 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00802()
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [this, GetCompressedData, InvalidText]
236 Если (const UAnimSequence* AnimSequence = WeakAnimSequence.Get())
238   Объявляет — const FIoHash Hash = AnimSequence->GetDerivedDataKeyHash(CurrentTargetPlatform);
239   Объявляет — const FString HashString = LexToString(Hash);
240   Возвращает FText::FromString(HashString)
243 Возвращает InvalidText
```

<a id="sym-1026859"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00902

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 262 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00902()
```

Лямбда AST · строки 262–270

```
261 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
263 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
264 Если (Data.Get().IsValid(WeakAnimSequence.Get()))
266   Возвращает FText::AsMemory(Data.Get().CompressedRawDataSize, &Options)
269 Возвращает InvalidText
```

<a id="sym-1026860"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00a02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 288 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00a02()
```

Лямбда AST · строки 288–296

```
287 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
289 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
290 Если (Data.Get().IsValid(WeakAnimSequence.Get()))
292   Возвращает FText::AsMemory((Data.Get().CompressedDataStructure ? Data.Get().CompressedDataStructure->GetApproxCompressedSize() : 0) + Data.Get().CompressedCurveByteStream.Num(), &Options)
295 Возвращает InvalidText
```

<a id="sym-1026861"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00b02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 317 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00b02()
```

Лямбда AST · строки 317–325

```
316 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
318 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
319 Если (Data.Get().IsValid(WeakAnimSequence.Get()))
321   Возвращает FText::AsMemory(Data.Get().CompressedDataStructure ? Data.Get().CompressedDataStructure->GetApproxCompressedSize() : 0, &Options)
324 Возвращает InvalidText
```

<a id="sym-1026862"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00c02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 394 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00c02()
```

Лямбда AST · строки 394–402

```
393 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
395 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
396 Если (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid())
398   Возвращает FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.AverageError)
401 Возвращает InvalidText
```

<a id="sym-1026863"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00d02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 418 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00d02()
```

Лямбда AST · строки 418–426

```
417 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
419 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
420 Если (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid())
422   Возвращает FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxError, &Options)
425 Возвращает InvalidText
```

<a id="sym-1026864"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00e02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 442 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00e02()
```

Лямбда AST · строки 442–450

```
441 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
443 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
444 Если (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid())
446   Возвращает FText::AsNumber(Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxErrorTime, &Options)
449 Возвращает InvalidText
```

<a id="sym-1026865"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00f02

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 466 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a00f02()
```

Лямбда AST · строки 466–483

```
465 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
467 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
468 Если (Data.Get().IsValid(WeakAnimSequence.Get()) && Data.Get().CompressedDataStructure.IsValid())
470   Объявляет — FName BoneName = NAME_None;
471   Объявляет — const int32 ErrorBoneIndex = Data.Get().CompressedDataStructure->BoneCompressionErrorStats.MaxErrorBone;
472   Если (const UAnimSequence* AnimSequence = WeakAnimSequence.Get())
474     Если (const USkeleton* Skeleton = AnimSequence->GetSkeleton())
476       Записывает в BoneName значение Skeleton->GetReferenceSkeleton().GetBoneName(ErrorBoneIndex)
479   Возвращает FText::Format(LOCTEXT("MaxErrorBoneNameFormat", "{0}"), FText::FromName(BoneName))
482 Возвращает InvalidText
```

<a id="sym-1026866"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a01002

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.cpp, строка 505 · function

```
FText FCompressedAnimationDataNodeBuilder::GenerateChildContent::__anon8c5ba8a01002()
```

Лямбда AST · строки 505–513

```
504 Захват лямбды — [this, GetCompressedData, InvalidText, Options]
506 Объявляет — UAnimSequence::FScopedCompressedAnimSequence Data = GetCompressedData();
507 Если (Data.Get().IsValid(WeakAnimSequence.Get()))
509   Возвращает FText::AsMemory(Data.Get().CompressedCurveByteStream.Num(), &Options)
512 Возвращает InvalidText
```

<a id="sym-1026867"></a>

## FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 14 · prototype

```
FCompressedAnimationDataNodeBuilder::FCompressedAnimationDataNodeBuilder(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026842)

<a id="sym-1026868"></a>

## FCompressedAnimationDataNodeBuilder::SetOnRebuildChildren

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 16 · function

```
void FCompressedAnimationDataNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1026869"></a>

## FCompressedAnimationDataNodeBuilder::SetOnToggleExpansion

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 17 · function

```
void FCompressedAnimationDataNodeBuilder::SetOnToggleExpansion(FOnToggleNodeExpansion InOnToggleExpansion)
```

Выполняет присваивание OnToggleExpansion из InOnToggleExpansion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–17

```
17 Записывает в OnToggleExpansion значение InOnToggleExpansion
```

<a id="sym-1026870"></a>

## FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 18 · prototype

```
void FCompressedAnimationDataNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026850)

<a id="sym-1026871"></a>

## FCompressedAnimationDataNodeBuilder::GenerateChildContent

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 19 · prototype

```
void FCompressedAnimationDataNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026855)

<a id="sym-1026872"></a>

## FCompressedAnimationDataNodeBuilder::GetName

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 20 · function

```
FName FCompressedAnimationDataNodeBuilder::GetName() const
```

Возвращает результат FName с аргументами "FCompressedAnimationDataNodeBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FName("FCompressedAnimationDataNodeBuilder")
```

<a id="sym-1026873"></a>

## FCompressedAnimationDataNodeBuilder::Tick

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 22 · prototype

```
void FCompressedAnimationDataNodeBuilder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026845)

<a id="sym-1026874"></a>

## FCompressedAnimationDataNodeBuilder::RequiresTick

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 23 · function

```
bool FCompressedAnimationDataNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1026875"></a>

## FCompressedAnimationDataNodeBuilder::GetCompressionIndicatorVisibility

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 25 · prototype

```
EVisibility FCompressedAnimationDataNodeBuilder::GetCompressionIndicatorVisibility() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026854)

<a id="sym-1026876"></a>

## FCompressedAnimationDataNodeBuilder::GetSelectedPlatformBrush

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 26 · prototype

```
const FSlateBrush * FCompressedAnimationDataNodeBuilder::GetSelectedPlatformBrush() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026846)

<a id="sym-1026877"></a>

## FCompressedAnimationDataNodeBuilder::OnGeneratePlatformListWidget

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 27 · prototype

```
TSharedRef<SWidget> FCompressedAnimationDataNodeBuilder::OnGeneratePlatformListWidget(TSharedPtr<FString> Platform)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026847)

<a id="sym-1026878"></a>

## FCompressedAnimationDataNodeBuilder::OnPlatformSelectionChanged

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 28 · prototype

```
void FCompressedAnimationDataNodeBuilder::OnPlatformSelectionChanged(TSharedPtr<FString> Platform,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026848)

<a id="sym-1026879"></a>

## FCompressedAnimationDataNodeBuilder::GetSelectedPlatformName

Source/Editor/DetailCustomizations/Private/CompressedAnimationDataNodeBuilder.h, строка 29 · prototype

```
FText FCompressedAnimationDataNodeBuilder::GetSelectedPlatformName() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026849)

<a id="sym-1026880"></a>

## FConfigPropertyHelperDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.cpp, строка 48 · function

```
void FConfigPropertyHelperDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 48–90

```
50 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty("EditProperty");
51 Вызывает DetailBuilder.HideProperty(PropertyHandle)
53 Объявляет — FProperty* PropValue;
54 Вызывает PropertyHandle->GetValue(PropValue)
55 Записывает в OriginalProperty значение CastFieldChecked<FProperty>(PropValue)
58 Объявляет — FName TempClassName = *(FString(TEXT("TempConfigEditorUClass_")) + OriginalProperty->GetOwnerVariant().GetName() + OriginalProperty->GetName());
59 Записывает в ConfigEditorPropertyViewClass значение NewObject<UClass>(GetTransientPackage(), TempClassName, RF_Standalone)
62 Записывает в ConfigEditorCopyOfEditProperty значение CastField<FProperty>(FField::Duplicate(OriginalProperty, ConfigEditorPropertyViewClass, PropValue->GetFName()))
63 Записывает в ConfigEditorPropertyViewClass->ClassConfigName значение OriginalProperty->GetOwnerClass()->ClassConfigName
64 Вызывает ConfigEditorPropertyViewClass->SetSuperStruct(UObject::StaticClass())
65 Обновляет ConfigEditorPropertyViewClass->ClassFlags операцией |= с (CLASS_DefaultConfig | CLASS_Config)
66 Вызывает ConfigEditorPropertyViewClass->AddCppProperty(ConfigEditorCopyOfEditProperty)
67 Вызывает ConfigEditorPropertyViewClass->Bind()
68 Вызывает ConfigEditorPropertyViewClass->StaticLink(true)
69 Вызывает ConfigEditorPropertyViewClass->AssembleReferenceTokenStream()
70 Вызывает ConfigEditorPropertyViewClass->AddToRoot()
73 Записывает в ConfigEditorPropertyViewCDO значение ConfigEditorPropertyViewClass->GetDefaultObject(true)
74 Вызывает ConfigEditorPropertyViewCDO->AddToRoot()
77 Записывает в ConfigFilesHandle значение DetailBuilder.GetProperty("ConfigFilePropertyObjects")
78 Вызывает DetailBuilder.HideProperty(ConfigFilesHandle)
81 Объявляет — IDetailCategoryBuilder& ConfigHierarchyCategory = DetailBuilder.EditCategory("ConfigHierarchy");
82 Операция — ConfigHierarchyCategory.AddCustomRow(LOCTEXT("ConfigHierarchy", "ConfigHierarchy")) [ // Create a property table with the values. ConstructPropertyTable(DetailBuilder) ]
89 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FConfigPropertyHelperDetails::OnPropertyValueChanged)
```

<a id="sym-1026881"></a>

## FConfigPropertyHelperDetails::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.cpp, строка 93 · function

```
void FConfigPropertyHelperDetails::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 93–117

```
95 Объявляет — UClass* OwnerClass = ConfigEditorCopyOfEditProperty->GetOwnerClass();
96 Если (Object->IsA(OwnerClass))
98   Объявляет — const FString* FileName = ConfigFileAndPropertySourcePairings.FindKey(Object);
99   Если (FileName != nullptr)
101     Объявляет — const FString& ConfigIniName = *FileName;
106     Объявляет — UObject::FSaveConfigContext Context;
107     Записывает в Context.Filename значение ConfigIniName
108     Записывает в Context.bSaveToLayer значение true
109     Записывает в Context.PropertyNames значение { OriginalProperty->GetFName() }
110     Записывает в Context.OverrideConfigSectionName значение OriginalProperty->GetOwnerClass()->GetPathName()
111     Вызывает Object->SaveConfig(Context)
114     Вызывает OriginalProperty->GetOwnerClass()->GetDefaultObject()->ReloadConfig()
```

<a id="sym-1026882"></a>

## FConfigPropertyHelperDetails::AddEditablePropertyForConfig

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.cpp, строка 120 · function

```
void FConfigPropertyHelperDetails::AddEditablePropertyForConfig(IDetailLayoutBuilder & DetailBuilder,UPropertyConfigFileDisplayRow * ConfigFilePropertyRowObj)
```

AST · строки 120–174

```
122 Вызывает AssociatedConfigFileAndObjectPairings.Add(ConfigFilePropertyRowObj->NormalizedConfigFileName, (UObject*)ConfigFilePropertyRowObj)
125 Объявляет — IDetailCategoryBuilder& TempCategory = DetailBuilder.EditCategory("TempCategory");
127 Объявляет — UObject* ConfigEntryObject = StaticDuplicateObject(ConfigEditorPropertyViewCDO, GetTransientPackage(), *(ConfigFilePropertyRowObj->ConfigFileName + TEXT("_cdoDupe_") + ConfigEditorPropertyViewCDO->GetName()));
128 Вызывает ConfigEntryObject->AddToRoot()
130 Записывает в ConfigFilePropertyRowObj->TempConfigObject значение ConfigEntryObject
133 Объявляет — FString ExistingConfigEntryValue;
134 Объявляет — FString SectionName = OriginalProperty->GetOwnerClass()->GetPathName();
135 Объявляет — FString ConfigName = OriginalProperty->GetOwnerClass()->GetConfigName();
136 Объявляет — FName PropertyName = ConfigEditorCopyOfEditProperty->GetFName();
139 Если (const FConfigBranch* Branch = GConfig->FindBranch(*ConfigName, ConfigName))
141   Если (const FConfigCommandStream* Layer = Branch->GetStaticLayer(ConfigFilePropertyRowObj->NormalizedConfigFileName))
143     Если (const FConfigCommandStreamSection* Sec = Layer->Find(SectionName))
145       Если (const FConfigValue* Value = Sec->Find(PropertyName))
147         Вызывает ConfigEditorCopyOfEditProperty->ImportText_InContainer(*Value->GetValueForWriting(), ConfigEntryObject, nullptr, 0)
154 Вызывает ConfigFileAndPropertySourcePairings.Add(ConfigFilePropertyRowObj->NormalizedConfigFileName, (UObject*)ConfigEntryObject)
158 Объявляет — TArray<UObject*> ConfigPropertyDisplayObjects;
159 Вызывает ConfigPropertyDisplayObjects.Add(ConfigEntryObject)
160 Если (IDetailPropertyRow* ExternalRow = TempCategory.AddExternalObjectProperty(ConfigPropertyDisplayObjects, ConfigEditorCopyOfEditProperty->GetFName()))
162   Объявляет — TSharedPtr<SWidget> NameWidget;
163   Объявляет — TSharedPtr<SWidget> ValueWidget;
164   Вызывает ExternalRow->GetDefaultWidgets(NameWidget, ValueWidget)
168   Объявляет — IConfigEditorModule& ConfigEditor = FModuleManager::Get().LoadModuleChecked<IConfigEditorModule>("ConfigEditor");
169   Вызывает ConfigEditor.AddExternalPropertyValueWidgetAndConfigPairing(ConfigFilePropertyRowObj->ConfigFileName, ValueWidget)
172   Вызывает ExternalRow->Visibility(EVisibility::Hidden)
```

<a id="sym-1026883"></a>

## FConfigPropertyHelperDetails::ConstructPropertyTable

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.cpp, строка 177 · function

```
TSharedRef<SWidget> FConfigPropertyHelperDetails::ConstructPropertyTable(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 177–199

```
179 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
181 Записывает в PropertyTable значение PropertyEditorModule.CreatePropertyTable()
182 Вызывает PropertyTable->SetSelectionMode(ESelectionMode::None)
183 Вызывает PropertyTable->SetSelectionUnit(EPropertyTableSelectionUnit::None)
184 Вызывает PropertyTable->SetIsUserAllowedToChangeRoot(false)
185 Вызывает PropertyTable->SetShowObjectName(false)
187 Вызывает RepopulatePropertyTable(DetailBuilder)
189 Объявляет — TArray< TSharedRef<class IPropertyTableCustomColumn>> CustomColumns;
190 Объявляет — TSharedRef<FConfigPropertyCustomColumn> EditPropertyColumn = MakeShareable(new FConfigPropertyCustomColumn());
191 Записывает в EditPropertyColumn->EditProperty значение ConfigEditorCopyOfEditProperty
192 Вызывает CustomColumns.Add(EditPropertyColumn)
198 Возвращает PropertyEditorModule.CreatePropertyTableWidget(PropertyTable.ToSharedRef(), CustomColumns)
```

<a id="sym-1026884"></a>

## FConfigPropertyHelperDetails::RepopulatePropertyTable

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.cpp, строка 202 · function

```
void FConfigPropertyHelperDetails::RepopulatePropertyTable(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 202–246

```
205 Вызывает AssociatedConfigFileAndObjectPairings.Empty()
208 Объявляет — uint32 ConfigCount = 0;
209 Объявляет — TSharedPtr<IPropertyHandleArray> ConfigFilesArrayHandle = ConfigFilesHandle->AsArray();
210 Вызывает ConfigFilesArrayHandle->GetNumElements(ConfigCount)
213 Цикл — for (uint32 Index = 0; Index < ConfigCount; Index++)
215   Объявляет — FString ConfigFile;
216   Объявляет — TSharedRef<IPropertyHandle> ConfigFileElementHandle = ConfigFilesArrayHandle->GetElement(Index);
218   Объявляет — UObject* ConfigFileSinglePropertyHelperObj = nullptr;
219   Вызывает ensure(ConfigFileElementHandle->GetValue(ConfigFileSinglePropertyHelperObj) == FPropertyAccess::Success)
221   Объявляет — UPropertyConfigFileDisplayRow* ConfigFileSinglePropertyHelper = CastChecked<UPropertyConfigFileDisplayRow>(ConfigFileSinglePropertyHelperObj);
223   Вызывает AddEditablePropertyForConfig(DetailBuilder, ConfigFileSinglePropertyHelper)
227 Объявляет — TArray<UObject*> ConfigPropertyDisplayObjects;
228 Вызывает AssociatedConfigFileAndObjectPairings.GenerateValueArray(ConfigPropertyDisplayObjects)
229 Вызывает PropertyTable->SetObjects(ConfigPropertyDisplayObjects)
232 Цикл — for (FProperty* NextProperty = UPropertyConfigFileDisplayRow::StaticClass()->PropertyLink; NextProperty; NextProperty = NextProperty->PropertyLinkNext)
234   Вызывает PropertyTable->AddColumn((TWeakFieldPtr<FProperty>)NextProperty)
238 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = PropertyTable->GetColumns();
239 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
241   Вызывает Column->SetFrozen(true)
245 Вызывает PropertyTable->RequestRefresh()
```

<a id="sym-1026885"></a>

## FConfigPropertyHelperDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 34 · function

```
TSharedRef<IDetailCustomization> FConfigPropertyHelperDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FConfigPropertyHelperDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FConfigPropertyHelperDetails)
```

<a id="sym-1026886"></a>

## FConfigPropertyHelperDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 40 · prototype

```
void FConfigPropertyHelperDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026880)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1026887"></a>

## FConfigPropertyHelperDetails::ConstructPropertyTable

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 52 · prototype

```
TSharedRef<SWidget> FConfigPropertyHelperDetails::ConstructPropertyTable(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026883)

Комментарий исходника

```
Create a property table of the Config Files vs Property we are editing

@return The created instance of the property table.
```

<a id="sym-1026888"></a>

## FConfigPropertyHelperDetails::RepopulatePropertyTable

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 57 · prototype

```
void FConfigPropertyHelperDetails::RepopulatePropertyTable(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026884)

Комментарий исходника

```
Populate the Property table with entries for the provided config files.
```

<a id="sym-1026889"></a>

## FConfigPropertyHelperDetails::OnPropertyValueChanged

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 65 · prototype

```
void FConfigPropertyHelperDetails::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026881)

Комментарий исходника

```
Event which is triggered through changes in our editor.

@param Object				- The object whose property has changed.
@param PropertyChangedEvent	- The event information of the change.
```

<a id="sym-1026890"></a>

## FConfigPropertyHelperDetails::AddEditablePropertyForConfig

Source/Editor/DetailCustomizations/Private/ConfigEditorPropertyDetails.h, строка 76 · prototype

```
void FConfigPropertyHelperDetails::AddEditablePropertyForConfig(IDetailLayoutBuilder & DetailBuilder,class UPropertyConfigFileDisplayRow * ConfigFileProperty)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026882)

<a id="sym-1026891"></a>

## FCurveColorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 62 · function

```
TSharedRef<IPropertyTypeCustomization> FCurveColorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCurveColorCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает MakeShareable( new FCurveColorCustomization )
```

<a id="sym-1026892"></a>

## FCurveColorCustomization::~FCurveColorCustomization

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 67 · function

```
FCurveColorCustomization::~FCurveColorCustomization()
```

AST · строки 67–75

```
69 Если (CurveWidget.IsValid() && CurveWidget->GetCurveOwner() == this)
71   Вызывает CurveWidget->SetCurveOwner(nullptr, false)
74 Вызывает DestroyPopOutWindow()
```

<a id="sym-1026893"></a>

## FCurveColorCustomization::FCurveColorCustomization

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 77 · function

```
FCurveColorCustomization::FCurveColorCustomization()
```

AST · строки 77–83

```
78 Инициализирует — : RuntimeCurve(NULL) , Owner(NULL) , ViewMinInput(0.0f) , ViewMaxInput(5.0f)
82 Пустое тело функции.
```

<a id="sym-1026894"></a>

## FCurveColorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 85 · function

```
void FCurveColorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 85–187

```
87 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
89 Объявляет — TArray<UObject*> OuterObjects;
90 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
92 Объявляет — TArray<void*> StructPtrs;
93 Вызывает StructPropertyHandle->AccessRawData( StructPtrs )
94 Вызывает check(StructPtrs.Num()!=0)
96 Если (StructPtrs.Num() == 1)
98   Объявляет — static const FName AlwaysDisplayColorCurves(TEXT("AlwaysDisplayColorCurves"));
99   Объявляет — static const FName AlwaysHideGradientEditor(TEXT("AlwaysHideGradientEditor"));
101   Объявляет — TOptional<bool> bAlwaysDisplayColorCurves;
102   Если (InStructPropertyHandle->HasMetaData(AlwaysDisplayColorCurves))
104     Записывает в bAlwaysDisplayColorCurves значение InStructPropertyHandle->GetBoolMetaData(AlwaysDisplayColorCurves)
107   Объявляет — TOptional<bool> bAlwaysHideGradientEditor;
108   Если (InStructPropertyHandle->HasMetaData(AlwaysHideGradientEditor))
110     Записывает в bAlwaysHideGradientEditor значение InStructPropertyHandle->GetBoolMetaData(AlwaysHideGradientEditor)
113   Записывает в RuntimeCurve значение reinterpret_cast<FRuntimeCurveLinearColor*>(StructPtrs[0])
115   Если (OuterObjects.Num() == 1)
117     Записывает в Owner значение OuterObjects[0]
120   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget( FText::GetEmpty(), FText::GetEmpty() ) ] .ValueContent() .HAlign(HAlign_Fill) .MinDesiredWidth(200) [ SNew(SBorder) .VAlign(VAlign_Fill) .OnMouseDoubleClick(this, &FCurveColorCustomization::OnCurvePreviewDoubleClick) [ SAssignNew(CurveWidget, SCurveEditor) .ViewMinInput(this, &FCurveColorCustomization::GetViewMinInput) .ViewMaxInput(this, &FCurveColorCustomization::GetViewMaxInput) .TimelineLength(this, &FCurveColorCustomization::GetTimelineLength) .OnSetInputViewRange(this, &FCurveColorCustomization::SetInputViewRange) .HideUI(false) .DesiredSize(FVector2D(300, 150)) .AlwaysDisplayColorCurves(bAlwaysDisplayColorCurves.Get(false)) .AlwaysHideGradientEditor(bAlwaysHideGradientEditor.Get(false)) ] ]
145   Вызывает check(CurveWidget.IsValid())
146   Объявляет — FCurveOwnerInterface* CurveOwner = nullptr;
147   Объявляет — bool bCanEdit = true;
148   Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
150     Записывает в CurveOwner значение RuntimeCurve->ExternalCurve
151     Записывает в bCanEdit значение false
153   Иначе
155     Записывает в CurveOwner значение this
158   Вызывает CurveWidget->SetCurveOwner(CurveOwner, bCanEdit)
159   Вызывает CurveWidget->SetPropertyUtils(StructCustomizationUtils.GetPropertyUtilities())
162   Объявляет — TSharedPtr<IPropertyHandle> RootHandle = StructPropertyHandle;
163   Цикл с условием — while (RootHandle->GetParentHandle().IsValid())
165     Записывает в RootHandle значение RootHandle->GetParentHandle()
168   Вызывает CurveWidget->RegisterToPropertyChangedEvent(RootHandle)
170 Иначе
172   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBorder) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("MultipleCurves", "Multiple Curves - unable to modify")) ] ]
```

<a id="sym-1026895"></a>

## FCurveColorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 189 · function

```
void FCurveColorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 189–255

```
191 Объявляет — uint32 NumChildren = 0;
192 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
194 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
196   Объявляет — TSharedPtr<IPropertyHandle> Child = StructPropertyHandle->GetChildHandle( ChildIndex );
198   Если ( Child->GetProperty()->GetName() == TEXT("ExternalCurve") )
200     Записывает в ExternalCurveHandle значение Child
202     Объявляет — FSimpleDelegate OnCurveChangedDelegate = FSimpleDelegate::CreateSP( this, &FCurveColorCustomization::OnExternalCurveChanged, InStructPropertyHandle );
203     Вызывает Child->SetOnPropertyValueChanged(OnCurveChangedDelegate)
205     Операция — StructBuilder.AddCustomRow(LOCTEXT("ExternalCurveLabel", "ExternalCurve")) .NameContent() [ Child->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ Child->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(1.f) .ToolTipText(LOCTEXT("ConvertInternalCurveTooltip", "Convert to Internal Color Curve")) .OnClicked(this, &FCurveColorCustomization::OnConvertButtonClicked) .IsEnabled(this, &FCurveColorCustomization::IsConvertButtonEnabled) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("PropertyWindow.Button_Clear")) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .HAlign(HAlign_Center) .Text( LOCTEXT( "CreateAssetButton", "Create External Curve" ) ) .ToolTipText(LOCTEXT( "CreateAssetTooltip", "Create a new Color Curve asset from this curve") ) .OnClicked(this, &FCurveColorCustomization::OnCreateButtonClicked) .IsEnabled(this, &FCurveColorCustomization::IsCreateButtonEnabled) ] ]
250   Иначе
252     Вызывает StructBuilder.AddProperty(Child.ToSharedRef())
```

<a id="sym-1026896"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 262 · function

```
TArray<FRichCurveEditInfoConst> FCurveColorCustomization::GetCurves() const
```

AST · строки 262–270

```
264 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
265 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[0], RedCurveName))
266 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[1], GreenCurveName))
267 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[2], BlueCurveName))
268 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[3], AlphaCurveName))
269 Возвращает Curves
```

<a id="sym-1026897"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 272 · function

```
void FCurveColorCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 272–278

```
274 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[0], RedCurveName))
275 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[1], GreenCurveName))
276 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[2], BlueCurveName))
277 Вызывает Curves.Add(FRichCurveEditInfoConst(&RuntimeCurve->ColorCurves[3], AlphaCurveName))
```

<a id="sym-1026898"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 280 · function

```
TArray<FRichCurveEditInfo> FCurveColorCustomization::GetCurves()
```

AST · строки 280–288

```
282 Объявляет — TArray<FRichCurveEditInfo> Curves;
283 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->ColorCurves[0], RedCurveName))
284 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->ColorCurves[1], GreenCurveName))
285 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->ColorCurves[2], BlueCurveName))
286 Вызывает Curves.Add(FRichCurveEditInfo(&RuntimeCurve->ColorCurves[3], AlphaCurveName))
287 Возвращает Curves
```

<a id="sym-1026899"></a>

## FCurveColorCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 290 · function

```
void FCurveColorCustomization::ModifyOwner()
```

AST · строки 290–296

```
292 Если (Owner)
294   Вызывает Owner->Modify(true)
```

<a id="sym-1026900"></a>

## FCurveColorCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 298 · function

```
TArray<const UObject * > FCurveColorCustomization::GetOwners() const
```

AST · строки 298–307

```
300 Объявляет — TArray<const UObject*> Owners;
301 Если (Owner)
303   Вызывает Owners.Add(Owner)
306 Возвращает Owners
```

<a id="sym-1026901"></a>

## FCurveColorCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 309 · function

```
void FCurveColorCustomization::MakeTransactional()
```

AST · строки 309–315

```
311 Если (Owner)
313   Вызывает Owner->SetFlags(Owner->GetFlags() | RF_Transactional)
```

<a id="sym-1026902"></a>

## FCurveColorCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 317 · function

```
void FCurveColorCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Передаёт управление StructPropertyHandle->NotifyPostChange с аргументами EPropertyChangeType::Unspecified. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
```

<a id="sym-1026903"></a>

## FCurveColorCustomization::GetLinearColorValue

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 322 · function

```
FLinearColor FCurveColorCustomization::GetLinearColorValue(float InTime) const
```

AST · строки 322–329

```
324 Если (RuntimeCurve)
326   Возвращает RuntimeCurve->GetLinearColorValue(InTime)
328 Возвращает FLinearColor::Black
```

<a id="sym-1026904"></a>

## FCurveColorCustomization::HasAnyAlphaKeys

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 331 · function

```
bool FCurveColorCustomization::HasAnyAlphaKeys() const
```

AST · строки 331–338

```
333 Если (RuntimeCurve)
335   Возвращает RuntimeCurve->ColorCurves[3].GetNumKeys() > 0
337 Возвращает false
```

<a id="sym-1026905"></a>

## FCurveColorCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 340 · function

```
bool FCurveColorCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 340–347

```
342 Возвращает CurveInfo.CurveToEdit == &RuntimeCurve->ColorCurves[0] || CurveInfo.CurveToEdit == &RuntimeCurve->ColorCurves[1] || CurveInfo.CurveToEdit == &RuntimeCurve->ColorCurves[2] || CurveInfo.CurveToEdit == &RuntimeCurve->ColorCurves[3]
```

<a id="sym-1026906"></a>

## FCurveColorCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 349 · function

```
float FCurveColorCustomization::GetTimelineLength() const
```

AST · строки 349–352

```
351 Возвращает 0.f
```

<a id="sym-1026907"></a>

## FCurveColorCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 354 · function

```
void FCurveColorCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 354–358

```
356 Записывает в ViewMaxInput значение InViewMaxInput
357 Записывает в ViewMinInput значение InViewMinInput
```

<a id="sym-1026908"></a>

## FCurveColorCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 360 · function

```
void FCurveColorCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

AST · строки 360–375

```
362 Если (RuntimeCurve)
364   Если (RuntimeCurve->ExternalCurve)
366     Вызывает CurveWidget->SetCurveOwner(RuntimeCurve->ExternalCurve, false)
368   Иначе
370     Вызывает CurveWidget->SetCurveOwner(this)
373   Вызывает CurvePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1026909"></a>

## FCurveColorCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 377 · function

```
FReply FCurveColorCustomization::OnCreateButtonClicked()
```

AST · строки 377–441

```
379 Если (CurveWidget.IsValid())
381   Объявляет — FString DefaultAsset = FPackageName::GetLongPackagePath(Owner->GetOutermost()->GetName()) + TEXT("/") + Owner->GetName() + TEXT("_ExternalCurve");
383   Объявляет — TSharedRef<SDlgPickAssetPath> NewCurveDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("NewCurveDialogTitle", "Choose Location for External Curve Asset")) .DefaultAssetPath(FText::FromString(DefaultAsset));
388   Если (NewCurveDlg->ShowModal() != EAppReturnType::Cancel)
390     Объявляет — FString Package(NewCurveDlg->GetFullAssetPath().ToString());
391     Объявляет — FString Name(NewCurveDlg->GetAssetName().ToString());
394     Объявляет — UPackage* Pkg = CreatePackage( *Package);
395     Объявляет — UPackage* OutermostPkg = Pkg->GetOutermost();
397     Объявляет — TArray<UPackage*> TopLevelPackages;
398     Вызывает TopLevelPackages.Add( OutermostPkg )
399     Если (!UPackageTools::HandleFullyLoadingPackages(TopLevelPackages, LOCTEXT("CreateANewObject", "Create a new object")))
402       Возвращает FReply::Handled()
405     Если (!PromptUserIfExistingObject(Name, Package, Pkg))
407       Возвращает FReply::Handled()
411     Записывает в OutermostPkg значение Pkg->GetOutermost()
414     Объявляет — FName AssetName = *Name;
415     Объявляет — UCurveLinearColor* NewCurve = Cast<UCurveLinearColor>(CurveWidget->CreateCurveObject(UCurveLinearColor::StaticClass(), Pkg, AssetName));
416     Если ( NewCurve )
419       Цикл — for (int32 Index = 0; Index < 4; Index++)
421         Вызывает CopyCurveData(&RuntimeCurve->ColorCurves[Index], &NewCurve->FloatCurves[Index])
425       Объявляет — USelection* SelectionSet = GEditor->GetSelectedObjects();
426       Вызывает SelectionSet->DeselectAll()
427       Вызывает SelectionSet->Select( NewCurve )
430       Вызывает FAssetRegistryModule::AssetCreated(NewCurve)
433       Вызывает OutermostPkg->MarkPackageDirty()
436       Вызывает ExternalCurveHandle->SetValue(NewCurve)
440 Возвращает FReply::Handled()
```

<a id="sym-1026910"></a>

## FCurveColorCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 443 · function

```
bool FCurveColorCustomization::IsCreateButtonEnabled() const
```

AST · строки 443–446

```
445 Возвращает CurveWidget.IsValid() && RuntimeCurve != NULL && RuntimeCurve->ExternalCurve == NULL
```

<a id="sym-1026911"></a>

## FCurveColorCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 448 · function

```
FReply FCurveColorCustomization::OnConvertButtonClicked()
```

AST · строки 448–469

```
450 Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
453   Цикл — for (int32 Index = 0; Index < 4; Index++)
455     Вызывает RuntimeCurve->ColorCurves[Index].Reset()
459   Цикл — for (int32 Index = 0; Index < 4; Index++)
461     Вызывает CopyCurveData(&RuntimeCurve->ExternalCurve->FloatCurves[Index], &RuntimeCurve->ColorCurves[Index])
465   Объявляет — const UObject* NullObject = NULL;
466   Вызывает ExternalCurveHandle->SetValue(NullObject)
468 Возвращает FReply::Handled()
```

<a id="sym-1026912"></a>

## FCurveColorCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 471 · function

```
bool FCurveColorCustomization::IsConvertButtonEnabled() const
```

AST · строки 471–474

```
473 Возвращает RuntimeCurve != NULL && RuntimeCurve->ExternalCurve != NULL
```

<a id="sym-1026913"></a>

## FCurveColorCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 476 · function

```
FReply FCurveColorCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 476–522

```
478 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
480   Если (RuntimeCurve->ExternalCurve)
482     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RuntimeCurve->ExternalCurve)
484   Иначе
486     Вызывает DestroyPopOutWindow()
489     Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
490     Объявляет — FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
492     Объявляет — FVector2f AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition( Anchor, FCurveColorCustomization::DEFAULT_WINDOW_SIZE, true, FVector2f::ZeroVector, Orient_Horizontal );
494     Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title( FText::Format( LOCTEXT("WindowHeader", "{0} - Internal Color Curve Editor"), StructPropertyHandle->GetPropertyDisplayName()) ) .ClientSize( FCurveColorCustomization::DEFAULT_WINDOW_SIZE ) .ScreenPosition(AdjustedSummonLocation) .AutoCenter(EAutoCenter::None) .SupportsMaximize(true) .SupportsMinimize(false) .SizingRule( ESizingRule::UserSized );
504     Объявляет — TSharedRef<SMiniCurveEditor> MiniCurveEditor = SNew(SMiniCurveEditor) .CurveOwner(this) .OwnerObject(Owner) .ParentWindow(Window);
510     Вызывает Window->SetContent( MiniCurveEditor )
513     Объявляет — FWidgetPath WidgetPath;
514     Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked( CurveWidget.ToSharedRef(), WidgetPath )
515     Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild( Window.ToSharedRef(), WidgetPath.GetWindow() )
518     Записывает в CurveEditorWindow значение Window
521 Возвращает FReply::Handled()
```

<a id="sym-1026914"></a>

## FCurveColorCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 524 · function

```
void FCurveColorCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

AST · строки 524–535

```
526 Если ( SrcCurve && DestCurve )
528   Цикл — for (auto It(SrcCurve->GetKeyIterator()); It; ++It)
530     Объявляет — const FRichCurveKey& Key = *It;
531     Объявляет — FKeyHandle KeyHandle = DestCurve->AddKey(Key.Time, Key.Value);
532     Записывает в DestCurve->GetKey(KeyHandle) значение Key
```

<a id="sym-1026915"></a>

## FCurveColorCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.cpp, строка 537 · function

```
void FCurveColorCustomization::DestroyPopOutWindow()
```

AST · строки 537–544

```
539 Если (CurveEditorWindow.IsValid())
541   Вызывает CurveEditorWindow.Pin()->RequestDestroyWindow()
542   Вызывает CurveEditorWindow.Reset()
```

<a id="sym-1026916"></a>

## FCurveColorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 30 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCurveColorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026891)

<a id="sym-1026917"></a>

## FCurveColorCustomization::~FCurveColorCustomization

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 35 · prototype

```
FCurveColorCustomization::~FCurveColorCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026892)

Комментарий исходника

```
Destructor
```

<a id="sym-1026918"></a>

## FCurveColorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 38 · prototype

```
void FCurveColorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026894)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026919"></a>

## FCurveColorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 39 · prototype

```
void FCurveColorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026895)

<a id="sym-1026920"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 43 · prototype

```
TArray<FRichCurveEditInfoConst> FCurveColorCustomization::GetCurves() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026896)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-1026921"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 44 · prototype

```
void FCurveColorCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026897)

<a id="sym-1026922"></a>

## FCurveColorCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 45 · prototype

```
TArray<FRichCurveEditInfo> FCurveColorCustomization::GetCurves()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026898)

<a id="sym-1026923"></a>

## FCurveColorCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 46 · prototype

```
void FCurveColorCustomization::ModifyOwner()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026899)

<a id="sym-1026924"></a>

## FCurveColorCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 47 · prototype

```
TArray<const UObject * > FCurveColorCustomization::GetOwners() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026900)

<a id="sym-1026925"></a>

## FCurveColorCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 48 · prototype

```
void FCurveColorCustomization::MakeTransactional()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026901)

<a id="sym-1026926"></a>

## FCurveColorCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 49 · prototype

```
void FCurveColorCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026902)

<a id="sym-1026927"></a>

## FCurveColorCustomization::IsLinearColorCurve

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 50 · function

```
bool FCurveColorCustomization::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1026928"></a>

## FCurveColorCustomization::GetLinearColorValue

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 51 · prototype

```
FLinearColor FCurveColorCustomization::GetLinearColorValue(float InTime) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026903)

<a id="sym-1026929"></a>

## FCurveColorCustomization::HasAnyAlphaKeys

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 52 · prototype

```
bool FCurveColorCustomization::HasAnyAlphaKeys() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026904)

<a id="sym-1026930"></a>

## FCurveColorCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 53 · prototype

```
bool FCurveColorCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026905)

<a id="sym-1026931"></a>

## FCurveColorCustomization::FCurveColorCustomization

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 59 · prototype

```
FCurveColorCustomization::FCurveColorCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026893)

Комментарий исходника

```
Constructor
```

<a id="sym-1026932"></a>

## FCurveColorCustomization::GetViewMinInput

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 64 · function

```
float FCurveColorCustomization::GetViewMinInput() const
```

AST · строки 64–64

```
64 Возвращает ViewMinInput
```

<a id="sym-1026933"></a>

## FCurveColorCustomization::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 69 · function

```
float FCurveColorCustomization::GetViewMaxInput() const
```

AST · строки 69–69

```
69 Возвращает ViewMaxInput
```

<a id="sym-1026934"></a>

## FCurveColorCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 74 · prototype

```
float FCurveColorCustomization::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026906)

Комментарий исходника

```
Get Timeline Length for the Curve Editor
```

<a id="sym-1026935"></a>

## FCurveColorCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 79 · prototype

```
void FCurveColorCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026907)

Комментарий исходника

```
Set View Min and Max Inputs for the Curve Editor
```

<a id="sym-1026936"></a>

## FCurveColorCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 84 · prototype

```
void FCurveColorCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026908)

Комментарий исходника

```
Called when RuntimeCurveLinearColor's External Curve is changed
```

<a id="sym-1026937"></a>

## FCurveColorCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 89 · prototype

```
FReply FCurveColorCustomization::OnCreateButtonClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026909)

Комментарий исходника

```
Called when button clicked to create an External Colour Curve
```

<a id="sym-1026938"></a>

## FCurveColorCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 94 · prototype

```
bool FCurveColorCustomization::IsCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026910)

Комментарий исходника

```
Whether Create button is enabled
```

<a id="sym-1026939"></a>

## FCurveColorCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 99 · prototype

```
FReply FCurveColorCustomization::OnConvertButtonClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026911)

Комментарий исходника

```
Called when button clicked to convert External Curve to internal curve
```

<a id="sym-1026940"></a>

## FCurveColorCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 104 · prototype

```
bool FCurveColorCustomization::IsConvertButtonEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026912)

Комментарий исходника

```
Whether Convert button is enabled
```

<a id="sym-1026941"></a>

## FCurveColorCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 109 · prototype

```
FReply FCurveColorCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026913)

Комментарий исходника

```
Called when user double clicks on the curve preview to open a full size editor
```

<a id="sym-1026942"></a>

## FCurveColorCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 114 · prototype

```
void FCurveColorCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026914)

Комментарий исходника

```
Copies data from one Rich Curve to another
```

<a id="sym-1026943"></a>

## FCurveColorCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveColorCustomization.h, строка 119 · prototype

```
void FCurveColorCustomization::DestroyPopOutWindow()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026915)

Комментарий исходника

```
Destroys the pop out window used for editing internal curves.
```

<a id="sym-1026944"></a>

## FCurveStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 63 · function

```
TSharedRef<IPropertyTypeCustomization> FCurveStructCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FCurveStructCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeShareable( new FCurveStructCustomization )
```

<a id="sym-1026945"></a>

## FCurveStructCustomization::~FCurveStructCustomization

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 68 · function

```
FCurveStructCustomization::~FCurveStructCustomization()
```

AST · строки 68–81

```
70 Если (CurveWidget.IsValid() && CurveWidget->GetCurveOwner() == this)
72   Вызывает CurveWidget->SetCurveOwner(nullptr, false)
75 Вызывает DestroyPopOutWindow()
77 Если (GEditor)
79   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1026946"></a>

## FCurveStructCustomization::FCurveStructCustomization

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 83 · function

```
FCurveStructCustomization::FCurveStructCustomization()
```

AST · строки 83–90

```
84 Инициализирует — : RuntimeCurve(NULL) , Owner(NULL) , ViewMinInput(0.0f) , ViewMaxInput(5.0f)
89 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1026947"></a>

## FCurveStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 92 · function

```
void FCurveStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 92–193

```
94 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
95 Объявляет — TArray<UObject*> OuterObjects;
96 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
98 Объявляет — TArray<void*> StructPtrs;
99 Вызывает StructPropertyHandle->AccessRawData( StructPtrs )
101 Если (StructPtrs.Num() == 1)
103   Объявляет — static const FName XAxisName(TEXT("XAxisName"));
104   Объявляет — static const FName YAxisName(TEXT("YAxisName"));
106   Объявляет — TOptional<FString> XAxisString;
107   Если ( InStructPropertyHandle->HasMetaData(XAxisName) )
109     Записывает в XAxisString значение InStructPropertyHandle->GetMetaData(XAxisName)
112   Объявляет — TOptional<FString> YAxisString;
113   Если ( InStructPropertyHandle->HasMetaData(YAxisName) )
115     Записывает в YAxisString значение InStructPropertyHandle->GetMetaData(YAxisName)
118   Записывает в RuntimeCurve значение reinterpret_cast<FRuntimeFloatCurve*>(StructPtrs[0])
120   Если (OuterObjects.Num() == 1)
122     Записывает в Owner значение OuterObjects[0]
125   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MinDesiredWidth(200) [ SNew(SBorder) .VAlign(VAlign_Fill) .OnMouseDoubleClick(this, &FCurveStructCustomization::OnCurvePreviewDoubleClick) [ SAssignNew(CurveWidget, SCurveEditor) .ViewMinInput(this, &FCurveStructCustomization::GetViewMinInput) .ViewMaxInput(this, &FCurveStructCustomization::GetViewMaxInput) .TimelineLength(this, &FCurveStructCustomization::GetTimelineLength) .OnSetInputViewRange(this, &FCurveStructCustomization::SetInputViewRange) .XAxisName(XAxisString) .YAxisName(YAxisString) .HideUI(false) .DesiredSize(FVector2D(300, 150)) ] ]
150   Вызывает check(CurveWidget.IsValid())
152   Объявляет — FCurveOwnerInterface* CurveOwner = nullptr;
153   Объявляет — bool bCanEdit = true;
154   Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
156     Записывает в CurveOwner значение RuntimeCurve->ExternalCurve
157     Записывает в bCanEdit значение false
159   Иначе
161     Записывает в CurveOwner значение this
164   Вызывает CurveWidget->SetCurveOwner(CurveOwner, bCanEdit)
165   Вызывает CurveWidget->SetPropertyUtils(StructCustomizationUtils.GetPropertyUtilities())
168   Объявляет — TSharedPtr<IPropertyHandle> RootHandle = StructPropertyHandle;
169   Цикл с условием — while (RootHandle->GetParentHandle().IsValid())
171     Записывает в RootHandle значение RootHandle->GetParentHandle()
174   Вызывает CurveWidget->RegisterToPropertyChangedEvent(RootHandle)
176 Иначе
178   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBorder) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(StructPtrs.Num() == 0 ? LOCTEXT("NoCurves", "No Curves - unable to modify") : LOCTEXT("MultipleCurves", "Multiple Curves - unable to modify")) ] ]
```

<a id="sym-1026948"></a>

## FCurveStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 195 · function

```
void FCurveStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 195–275

```
199 Если (!StructPropertyHandle.IsValid())
201   Записывает в StructPropertyHandle значение InStructPropertyHandle
204 Объявляет — uint32 NumChildren = 0;
205 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
207 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
209   Объявляет — TSharedPtr<IPropertyHandle> Child = StructPropertyHandle->GetChildHandle( ChildIndex );
211   Если ( Child->GetProperty()->GetName() == TEXT("ExternalCurve") )
213     Записывает в ExternalCurveHandle значение Child
215     Объявляет — FSimpleDelegate OnCurveChangedDelegate = FSimpleDelegate::CreateSP( this, &FCurveStructCustomization::OnExternalCurveChanged, InStructPropertyHandle );
216     Вызывает Child->SetOnPropertyValueChanged(OnCurveChangedDelegate)
218     Операция — StructBuilder.AddCustomRow(LOCTEXT("ExternalCurveLabel", "ExternalCurve")) .NameContent() [ Child->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ Child->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(1.f) .ToolTipText(LOCTEXT("ConvertInternalCurveTooltip", "Convert to Internal Curve")) .OnClicked(this, &FCurveStructCustomization::OnConvertButtonClicked) .IsEnabled(this, &FCurveStructCustomization::IsConvertButtonEnabled) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("PropertyWindow.Button_Clear")) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .Text( LOCTEXT( "CreateAssetButton", "Create External Curve" ) ) .ToolTipText(LOCTEXT( "CreateAssetTooltip", "Create a new CurveFloat asset from this curve") ) .OnClicked(this, &FCurveStructCustomization::OnCreateButtonClicked) .IsEnabled(this, &FCurveStructCustomization::IsCreateButtonEnabled) .Visibility(Owner != nullptr ? EVisibility::Visible : EVisibility::Collapsed) ] ] ]
270   Иначе
272     Вызывает StructBuilder.AddProperty(Child.ToSharedRef())
```

<a id="sym-1026949"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 277 · function

```
TArray<FRichCurveEditInfoConst> FCurveStructCustomization::GetCurves() const
```

AST · строки 277–288

```
279 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
280 Объявляет — FRichCurveEditInfoConst CurveEditInfo = FRichCurveEditInfoConst(&RuntimeCurve->EditorCurveData);
281 Если (StructPropertyHandle.IsValid())
284   Записывает в CurveEditInfo.CurveName значение FName(StructPropertyHandle->GetPropertyDisplayName().ToString())
286 Вызывает Curves.Add(CurveEditInfo)
287 Возвращает Curves
```

<a id="sym-1026950"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 290 · function

```
void FCurveStructCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 290–299

```
292 Объявляет — FRichCurveEditInfoConst CurveEditInfo = FRichCurveEditInfoConst(&RuntimeCurve->EditorCurveData);
293 Если (StructPropertyHandle.IsValid())
296   Записывает в CurveEditInfo.CurveName значение FName(StructPropertyHandle->GetPropertyDisplayName().ToString())
298 Вызывает Curves.Add(CurveEditInfo)
```

<a id="sym-1026951"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 301 · function

```
TArray<FRichCurveEditInfo> FCurveStructCustomization::GetCurves()
```

AST · строки 301–312

```
303 Объявляет — TArray<FRichCurveEditInfo> Curves;
304 Объявляет — FRichCurveEditInfo CurveEditInfo = FRichCurveEditInfo(&RuntimeCurve->EditorCurveData);
305 Если (StructPropertyHandle.IsValid())
308   Записывает в CurveEditInfo.CurveName значение FName(StructPropertyHandle->GetPropertyDisplayName().ToString())
310 Вызывает Curves.Add(CurveEditInfo)
311 Возвращает Curves
```

<a id="sym-1026952"></a>

## FCurveStructCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 314 · function

```
void FCurveStructCustomization::ModifyOwner()
```

AST · строки 314–320

```
316 Если (Owner)
318   Вызывает Owner->Modify(true)
```

<a id="sym-1026953"></a>

## FCurveStructCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 322 · function

```
TArray<const UObject * > FCurveStructCustomization::GetOwners() const
```

AST · строки 322–331

```
324 Объявляет — TArray<const UObject*> Owners;
325 Если (Owner)
327   Вызывает Owners.Add(Owner)
330 Возвращает Owners
```

<a id="sym-1026954"></a>

## FCurveStructCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 333 · function

```
void FCurveStructCustomization::MakeTransactional()
```

AST · строки 333–339

```
335 Если (Owner)
337   Вызывает Owner->SetFlags(Owner->GetFlags() | RF_Transactional)
```

<a id="sym-1026955"></a>

## FCurveStructCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 341 · function

```
void FCurveStructCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Передаёт управление StructPropertyHandle->NotifyPostChange с аргументами EPropertyChangeType::Unspecified. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
```

<a id="sym-1026956"></a>

## FCurveStructCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 346 · function

```
bool FCurveStructCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 346–349

```
348 Возвращает CurveInfo.CurveToEdit == &RuntimeCurve->EditorCurveData
```

<a id="sym-1026957"></a>

## FCurveStructCustomization::PostUndo

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 351 · function

```
void FCurveStructCustomization::PostUndo(bool bSuccess)
```

AST · строки 351–374

```
354 Объявляет — TArray<UObject*> OuterObjects;
355 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
357 Объявляет — TArray<void*> StructPtrs;
358 Вызывает StructPropertyHandle->AccessRawData( StructPtrs )
359 Если (StructPtrs.Num() == 1)
361   Записывает в RuntimeCurve значение reinterpret_cast<FRuntimeFloatCurve*>(StructPtrs[0])
362   Если (RuntimeCurve)
364     Если (RuntimeCurve->ExternalCurve)
366       Вызывает CurveWidget->SetCurveOwner(RuntimeCurve->ExternalCurve, false)
368     Иначе
370       Вызывает CurveWidget->SetCurveOwner(this, StructPropertyHandle->IsEditable())
```

<a id="sym-1026958"></a>

## FCurveStructCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 376 · function

```
float FCurveStructCustomization::GetTimelineLength() const
```

AST · строки 376–379

```
378 Возвращает 0.f
```

<a id="sym-1026959"></a>

## FCurveStructCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 381 · function

```
void FCurveStructCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 381–385

```
383 Записывает в ViewMaxInput значение InViewMaxInput
384 Записывает в ViewMinInput значение InViewMinInput
```

<a id="sym-1026960"></a>

## FCurveStructCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 387 · function

```
void FCurveStructCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

AST · строки 387–400

```
389 Если (RuntimeCurve)
391   Если (RuntimeCurve->ExternalCurve)
393     Вызывает CurveWidget->SetCurveOwner(RuntimeCurve->ExternalCurve, false)
395   Иначе
397     Вызывает CurveWidget->SetCurveOwner(this, CurvePropertyHandle->IsEditable())
```

<a id="sym-1026961"></a>

## FCurveStructCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 402 · function

```
FReply FCurveStructCustomization::OnCreateButtonClicked()
```

AST · строки 402–463

```
404 Если (CurveWidget.IsValid())
406   Объявляет — FString DefaultAsset = FPackageName::GetLongPackagePath(Owner->GetOutermost()->GetName()) + TEXT("/") + Owner->GetName() + TEXT("_ExternalCurve");
408   Объявляет — TSharedRef<SDlgPickAssetPath> NewCurveDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("NewCurveDialogTitle", "Choose Location for External Curve Asset")) .DefaultAssetPath(FText::FromString(DefaultAsset));
413   Если (NewCurveDlg->ShowModal() != EAppReturnType::Cancel)
415     Объявляет — FString Package(NewCurveDlg->GetFullAssetPath().ToString());
416     Объявляет — FString Name(NewCurveDlg->GetAssetName().ToString());
419     Объявляет — UPackage* Pkg = CreatePackage( *Package);
420     Объявляет — UPackage* OutermostPkg = Pkg->GetOutermost();
422     Объявляет — TArray<UPackage*> TopLevelPackages;
423     Вызывает TopLevelPackages.Add( OutermostPkg )
424     Если (!UPackageTools::HandleFullyLoadingPackages(TopLevelPackages, LOCTEXT("CreateANewObject", "Create a new object")))
427       Возвращает FReply::Handled()
430     Если (!PromptUserIfExistingObject(Name, Package, Pkg))
432       Возвращает FReply::Handled()
436     Записывает в OutermostPkg значение Pkg->GetOutermost()
439     Объявляет — FName AssetName = *Name;
440     Объявляет — UCurveFloat* NewCurve = Cast<UCurveFloat>(CurveWidget->CreateCurveObject(UCurveFloat::StaticClass(), Pkg, AssetName));
441     Если ( NewCurve )
444       Вызывает CopyCurveData(&RuntimeCurve->EditorCurveData, &NewCurve->FloatCurve)
447       Объявляет — USelection* SelectionSet = GEditor->GetSelectedObjects();
448       Вызывает SelectionSet->DeselectAll()
449       Вызывает SelectionSet->Select( NewCurve )
452       Вызывает FAssetRegistryModule::AssetCreated(NewCurve)
455       Вызывает OutermostPkg->MarkPackageDirty()
458       Вызывает ExternalCurveHandle->SetValue(NewCurve)
462 Возвращает FReply::Handled()
```

<a id="sym-1026962"></a>

## FCurveStructCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 465 · function

```
bool FCurveStructCustomization::IsCreateButtonEnabled() const
```

AST · строки 465–468

```
467 Возвращает CurveWidget.IsValid() && RuntimeCurve != NULL && RuntimeCurve->ExternalCurve == NULL
```

<a id="sym-1026963"></a>

## FCurveStructCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 470 · function

```
FReply FCurveStructCustomization::OnConvertButtonClicked()
```

AST · строки 470–485

```
472 Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
475   Вызывает RuntimeCurve->EditorCurveData.Reset()
478   Вызывает CopyCurveData(&RuntimeCurve->ExternalCurve->FloatCurve, &RuntimeCurve->EditorCurveData)
481   Объявляет — const UObject* NullObject = NULL;
482   Вызывает ExternalCurveHandle->SetValue(NullObject)
484 Возвращает FReply::Handled()
```

<a id="sym-1026964"></a>

## FCurveStructCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 487 · function

```
bool FCurveStructCustomization::IsConvertButtonEnabled() const
```

AST · строки 487–490

```
489 Возвращает RuntimeCurve != NULL && RuntimeCurve->ExternalCurve != NULL
```

<a id="sym-1026965"></a>

## FCurveStructCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 492 · function

```
FReply FCurveStructCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 492–538

```
494 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
496   Если (RuntimeCurve->ExternalCurve)
498     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RuntimeCurve->ExternalCurve)
500   Иначе
502     Вызывает DestroyPopOutWindow()
505     Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
506     Объявляет — FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
508     Объявляет — FVector2f AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition( Anchor, FCurveStructCustomization::DEFAULT_WINDOW_SIZE, true, FVector2f::ZeroVector, Orient_Horizontal );
510     Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title( FText::Format( LOCTEXT("WindowHeader", "{0} - Internal Curve Editor"), StructPropertyHandle->GetPropertyDisplayName()) ) .ClientSize( FCurveStructCustomization::DEFAULT_WINDOW_SIZE ) .ScreenPosition(AdjustedSummonLocation) .AutoCenter(EAutoCenter::None) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::FixedSize );
520     Объявляет — TSharedRef<SMiniCurveEditor> MiniCurveEditor = SNew(SMiniCurveEditor) .CurveOwner(this) .OwnerObject(Owner) .ParentWindow(Window);
526     Вызывает Window->SetContent( MiniCurveEditor )
529     Объявляет — FWidgetPath WidgetPath;
530     Вызывает FSlateApplication::Get().GeneratePathToWidgetChecked( CurveWidget.ToSharedRef(), WidgetPath )
531     Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild( Window.ToSharedRef(), WidgetPath.GetWindow() )
534     Записывает в CurveEditorWindow значение Window
537 Возвращает FReply::Handled()
```

<a id="sym-1026966"></a>

## FCurveStructCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 540 · function

```
void FCurveStructCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

AST · строки 540–551

```
542 Если ( SrcCurve && DestCurve )
544   Цикл — for (auto It(SrcCurve->GetKeyIterator()); It; ++It)
546     Объявляет — const FRichCurveKey& Key = *It;
547     Объявляет — FKeyHandle KeyHandle = DestCurve->AddKey(Key.Time, Key.Value);
548     Записывает в DestCurve->GetKey(KeyHandle) значение Key
```

<a id="sym-1026967"></a>

## FCurveStructCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.cpp, строка 553 · function

```
void FCurveStructCustomization::DestroyPopOutWindow()
```

AST · строки 553–560

```
555 Если (CurveEditorWindow.IsValid())
557   Вызывает CurveEditorWindow.Pin()->RequestDestroyWindow()
558   Вызывает CurveEditorWindow.Reset()
```

<a id="sym-1026968"></a>

## FCurveStructCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 30 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCurveStructCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026944)

<a id="sym-1026969"></a>

## FCurveStructCustomization::~FCurveStructCustomization

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 35 · prototype

```
FCurveStructCustomization::~FCurveStructCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026945)

Комментарий исходника

```
Destructor
```

<a id="sym-1026970"></a>

## FCurveStructCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 38 · prototype

```
void FCurveStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026947)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1026971"></a>

## FCurveStructCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 39 · prototype

```
void FCurveStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026948)

<a id="sym-1026972"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 43 · prototype

```
TArray<FRichCurveEditInfoConst> FCurveStructCustomization::GetCurves() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026949)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-1026973"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 44 · prototype

```
void FCurveStructCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026950)

<a id="sym-1026974"></a>

## FCurveStructCustomization::GetCurves

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 45 · prototype

```
TArray<FRichCurveEditInfo> FCurveStructCustomization::GetCurves()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026951)

<a id="sym-1026975"></a>

## FCurveStructCustomization::ModifyOwner

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 46 · prototype

```
void FCurveStructCustomization::ModifyOwner()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026952)

<a id="sym-1026976"></a>

## FCurveStructCustomization::GetOwners

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 47 · prototype

```
TArray<const UObject * > FCurveStructCustomization::GetOwners() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026953)

<a id="sym-1026977"></a>

## FCurveStructCustomization::MakeTransactional

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 48 · prototype

```
void FCurveStructCustomization::MakeTransactional()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026954)

<a id="sym-1026978"></a>

## FCurveStructCustomization::OnCurveChanged

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 49 · prototype

```
void FCurveStructCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026955)

<a id="sym-1026979"></a>

## FCurveStructCustomization::IsValidCurve

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 50 · prototype

```
bool FCurveStructCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026956)

<a id="sym-1026980"></a>

## FCurveStructCustomization::PostUndo

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 53 · prototype

```
void FCurveStructCustomization::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026957)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-1026981"></a>

## FCurveStructCustomization::PostRedo

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 54 · function

```
void FCurveStructCustomization::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает PostUndo(bSuccess)
```

<a id="sym-1026982"></a>

## FCurveStructCustomization::FCurveStructCustomization

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 60 · prototype

```
FCurveStructCustomization::FCurveStructCustomization()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026946)

Комментарий исходника

```
Constructor
```

<a id="sym-1026983"></a>

## FCurveStructCustomization::GetViewMinInput

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 65 · function

```
float FCurveStructCustomization::GetViewMinInput() const
```

AST · строки 65–65

```
65 Возвращает ViewMinInput
```

<a id="sym-1026984"></a>

## FCurveStructCustomization::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 70 · function

```
float FCurveStructCustomization::GetViewMaxInput() const
```

AST · строки 70–70

```
70 Возвращает ViewMaxInput
```

<a id="sym-1026985"></a>

## FCurveStructCustomization::GetTimelineLength

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 75 · prototype

```
float FCurveStructCustomization::GetTimelineLength() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026958)

Комментарий исходника

```
Get Timeline Length for the Curve Editor
```

<a id="sym-1026986"></a>

## FCurveStructCustomization::SetInputViewRange

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 80 · prototype

```
void FCurveStructCustomization::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026959)

Комментарий исходника

```
Set View Min and Max Inputs for the Curve Editor
```

<a id="sym-1026987"></a>

## FCurveStructCustomization::OnExternalCurveChanged

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 85 · prototype

```
void FCurveStructCustomization::OnExternalCurveChanged(TSharedRef<IPropertyHandle> CurvePropertyHandle)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026960)

Комментарий исходника

```
Called when RuntimeFloatCurve's External Curve is changed
```

<a id="sym-1026988"></a>

## FCurveStructCustomization::OnCreateButtonClicked

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 90 · prototype

```
FReply FCurveStructCustomization::OnCreateButtonClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026961)

Комментарий исходника

```
Called when button clicked to create an External Curve
```

<a id="sym-1026989"></a>

## FCurveStructCustomization::IsCreateButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 95 · prototype

```
bool FCurveStructCustomization::IsCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026962)

Комментарий исходника

```
Whether Create button is enabled
```

<a id="sym-1026990"></a>

## FCurveStructCustomization::OnConvertButtonClicked

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 100 · prototype

```
FReply FCurveStructCustomization::OnConvertButtonClicked()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026963)

Комментарий исходника

```
Called when button clicked to convert External Curve to internal curve
```

<a id="sym-1026991"></a>

## FCurveStructCustomization::IsConvertButtonEnabled

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 105 · prototype

```
bool FCurveStructCustomization::IsConvertButtonEnabled() const
```

[Разбор связанной реализации](symbols-1027.md#sym-1026964)

Комментарий исходника

```
Whether Convert button is enabled
```

<a id="sym-1026992"></a>

## FCurveStructCustomization::OnCurvePreviewDoubleClick

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 110 · prototype

```
FReply FCurveStructCustomization::OnCurvePreviewDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026965)

Комментарий исходника

```
Called when user double clicks on the curve preview to open a full size editor
```

<a id="sym-1026993"></a>

## FCurveStructCustomization::CopyCurveData

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 115 · prototype

```
void FCurveStructCustomization::CopyCurveData(const FRichCurve * SrcCurve,FRichCurve * DestCurve)
```

[Разбор связанной реализации](symbols-1027.md#sym-1026966)

Комментарий исходника

```
Copies data from one Rich Curve to another
```

<a id="sym-1026994"></a>

## FCurveStructCustomization::DestroyPopOutWindow

Source/Editor/DetailCustomizations/Private/CurveStructCustomization.h, строка 120 · prototype

```
void FCurveStructCustomization::DestroyPopOutWindow()
```

[Разбор связанной реализации](symbols-1027.md#sym-1026967)

Комментарий исходника

```
Destroys the pop out window used for editing internal curves.
```

<a id="sym-1026995"></a>

## FCurveTableCustomizationLayout::GetListContent

Source/Editor/DetailCustomizations/Private/CurveTableCustomization.cpp, строка 12 · function

```
TSharedRef<SWidget> FCurveTableCustomizationLayout::GetListContent()
```

AST · строки 12–38

```
14 Вызывает SAssignNew(RowNameComboListView, SListView<TSharedPtr<FString> >) .ListItemsSource(&RowNames) .OnSelectionChanged(this, &FCurveTableCustomizationLayout::OnSelectionChanged) .OnGenerateRow(this, &FCurveTableCustomizationLayout::HandleRowNameComboBoxGenarateWidget) .SelectionMode(ESelectionMode::Single)
21 Если (CurrentSelectedItem.IsValid())
23   Вызывает RowNameComboListView->SetSelection(CurrentSelectedItem)
26 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .OnTextChanged(this, &FCurveTableCustomizationLayout::OnFilterTextChanged) ] + SVerticalBox::Slot() .FillHeight(1.f) [ RowNameComboListView.ToSharedRef() ]
```

<a id="sym-1026996"></a>

## FCurveVectorCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 63 · function

```
TSharedRef<IPropertyTypeCustomization> FCurveVectorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCurveVectorCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeShareable(new FCurveVectorCustomization)
```

<a id="sym-1026997"></a>

## FCurveVectorCustomization::~FCurveVectorCustomization

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 68 · function

```
FCurveVectorCustomization::~FCurveVectorCustomization()
```

AST · строки 68–76

```
70 Если (CurveWidget.IsValid() && CurveWidget->GetCurveOwner() == this)
72   Вызывает CurveWidget->SetCurveOwner(nullptr, false)
75 Вызывает DestroyPopOutWindow()
```

<a id="sym-1026998"></a>

## FCurveVectorCustomization::FCurveVectorCustomization

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 78 · function

```
FCurveVectorCustomization::FCurveVectorCustomization()
```

AST · строки 78–84

```
79 Инициализирует — : RuntimeCurve(NULL) , Owner(NULL) , ViewMinInput(0.0f) , ViewMaxInput(5.0f)
83 Пустое тело функции.
```

<a id="sym-1026999"></a>

## FCurveVectorCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 86 · function

```
void FCurveVectorCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 86–187

```
88 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
90 Объявляет — TArray<UObject*> OuterObjects;
91 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
93 Объявляет — TArray<void*> StructPtrs;
94 Вызывает StructPropertyHandle->AccessRawData( StructPtrs )
96 Если (StructPtrs.Num() == 1)
98   Объявляет — static const FName XAxisName(TEXT("XAxisName"));
99   Объявляет — static const FName YAxisName(TEXT("YAxisName"));
101   Объявляет — TOptional<FString> XAxisString;
102   Если ( InStructPropertyHandle->HasMetaData(XAxisName) )
104     Записывает в XAxisString значение InStructPropertyHandle->GetMetaData(XAxisName)
107   Объявляет — TOptional<FString> YAxisString;
108   Если ( InStructPropertyHandle->HasMetaData(YAxisName) )
110     Записывает в YAxisString значение InStructPropertyHandle->GetMetaData(YAxisName)
113   Записывает в RuntimeCurve значение reinterpret_cast<FRuntimeVectorCurve*>(StructPtrs[0])
115   Если (OuterObjects.Num() == 1)
117     Записывает в Owner значение OuterObjects[0]
120   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MinDesiredWidth(200) [ SNew(SBorder) .VAlign(VAlign_Fill) .OnMouseDoubleClick(this, &FCurveVectorCustomization::OnCurvePreviewDoubleClick) [ SAssignNew(CurveWidget, SCurveEditor) .ViewMinInput(this, &FCurveVectorCustomization::GetViewMinInput) .ViewMaxInput(this, &FCurveVectorCustomization::GetViewMaxInput) .TimelineLength(this, &FCurveVectorCustomization::GetTimelineLength) .OnSetInputViewRange(this, &FCurveVectorCustomization::SetInputViewRange) .XAxisName(XAxisString) .YAxisName(YAxisString) .HideUI(false) .DesiredSize(FVector2D(300, 150)) ] ]
145   Вызывает check(CurveWidget.IsValid())
146   Объявляет — FCurveOwnerInterface* CurveOwner = nullptr;
147   Объявляет — bool bCanEdit = true;
148   Если (RuntimeCurve && RuntimeCurve->ExternalCurve)
150     Записывает в CurveOwner значение RuntimeCurve->ExternalCurve
151     Записывает в bCanEdit значение false
153   Иначе
155     Записывает в CurveOwner значение this
158   Вызывает CurveWidget->SetCurveOwner(CurveOwner, bCanEdit)
159   Вызывает CurveWidget->SetPropertyUtils(StructCustomizationUtils.GetPropertyUtilities())
162   Объявляет — TSharedPtr<IPropertyHandle> RootHandle = StructPropertyHandle;
163   Цикл с условием — while (RootHandle->GetParentHandle().IsValid())
165     Записывает в RootHandle значение RootHandle->GetParentHandle()
168   Вызывает CurveWidget->RegisterToPropertyChangedEvent(RootHandle)
170 Иначе
172   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SBorder) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(StructPtrs.Num() == 0 ? LOCTEXT("NoCurves", "No Curves - unable to modify") : LOCTEXT("MultipleCurves", "Multiple Curves - unable to modify")) ] ]
```

<a id="sym-1027000"></a>

## FCurveVectorCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/CurveVectorCustomization.cpp, строка 189 · function

```
void FCurveVectorCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 189–262

```
191 Объявляет — uint32 NumChildren = 0;
192 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
194 Цикл — for( uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex )
196   Объявляет — TSharedPtr<IPropertyHandle> Child = StructPropertyHandle->GetChildHandle( ChildIndex );
198   Если ( Child->GetProperty()->GetName() == TEXT("ExternalCurve") )
200     Записывает в ExternalCurveHandle значение Child
202     Объявляет — FSimpleDelegate OnCurveChangedDelegate = FSimpleDelegate::CreateSP(this, &FCurveVectorCustomization::OnExternalCurveChanged, InStructPropertyHandle);
203     Вызывает Child->SetOnPropertyValueChanged(OnCurveChangedDelegate)
205     Операция — StructBuilder.AddCustomRow(LOCTEXT("ExternalCurveLabel", "ExternalCurve")) .NameContent() [ Child->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ Child->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(1.f) .ToolTipText(LOCTEXT("ConvertInternalCurveTooltip", "Convert to Internal Curve")) .OnClicked(this, &FCurveVectorCustomization::OnConvertButtonClicked) .IsEnabled(this, &FCurveVectorCustomization::IsConvertButtonEnabled) [ SNew(SImage) .Image( FAppStyle::GetBrush(TEXT("PropertyWindow.Button_Clear")) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .Text( LOCTEXT( "CreateAssetButton", "Create External Curve" ) ) .ToolTipText(LOCTEXT( "CreateAssetTooltip", "Create a new CurveVector asset from this curve") ) .OnClicked(this, &FCurveVectorCustomization::OnCreateButtonClicked) .IsEnabled(this, &FCurveVectorCustomization::IsCreateButtonEnabled) .Visibility(Owner != nullptr ? EVisibility::Visible : EVisibility::Collapsed) ] ] ]
257   Иначе
259     Вызывает StructBuilder.AddProperty(Child.ToSharedRef())
```

