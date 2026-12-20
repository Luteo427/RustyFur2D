# Записи 1101001–1102000

[По модулям](README.md) · [Предыдущий том](symbols-1101.md) · [Следующий том](symbols-1103.md)

<a id="sym-1101001"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60202

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 174 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60202(TWeakObjectPtr<UObject> InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1101001)

<a id="sym-1101002"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60302

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 174 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60302(TWeakObjectPtr<UObject> InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1101002)

<a id="sym-1101003"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60402

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 267 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60402(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 267–278

```
266 Захват лямбды — [BoneProxiesView]
268 Выбор ветви — switch(InComponent)
270   Ветка ESlateTransformComponent::Location
271     Возвращает BoneProxiesView[0]->bLocalLocation
272   Ветка ESlateTransformComponent::Rotation
273     Возвращает BoneProxiesView[0]->bLocalRotation
274   Ветка ESlateTransformComponent::Scale
275     Возвращает BoneProxiesView[0]->bLocalScale
277 Возвращает true
```

<a id="sym-1101004"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60502

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 281 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60502(ESlateTransformComponent::Type InComponent, bool bIsRelative)
```

Лямбда AST · строки 281–303

```
280 Захват лямбды — [BoneProxiesView]
282 Перебор — for(UBoneProxy* BoneProxy : BoneProxiesView)
284   Выбор ветви — switch(InComponent)
286     Ветка ESlateTransformComponent::Location
288       Записывает в BoneProxy->bLocalLocation значение bIsRelative
289       Выходит из ближайшего цикла или switch — break;
291     Ветка ESlateTransformComponent::Rotation
293       Записывает в BoneProxy->bLocalRotation значение bIsRelative
294       Выходит из ближайшего цикла или switch — break;
296     Ветка ESlateTransformComponent::Scale
298       Записывает в BoneProxy->bLocalScale значение bIsRelative
299       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1101005"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60602

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 329 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60602(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 329–374

```
328 Захват лямбды — [TransformType, BoneProxiesView]
330 Если (BoneProxiesView.Num() == 0)
332   Завершает вызов без значения
335 Если (TransformType == UBoneProxy::TransformType_Bone)
337   Объявляет — FString Content;
338   Объявляет — UBoneProxy* BoneProxy = BoneProxiesView[0];
340   Выбор ветви — switch(InComponent)
342     Ветка ESlateTransformComponent::Location
344       Объявляет — const FVector Data = BoneProxy->Location;
345       Вызывает TBaseStructure<FVector>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr)
346       Выходит из ближайшего цикла или switch — break;
348     Ветка ESlateTransformComponent::Rotation
350       Объявляет — const FRotator Data = BoneProxy->Rotation;
351       Вызывает TBaseStructure<FRotator>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr)
352       Выходит из ближайшего цикла или switch — break;
354     Ветка ESlateTransformComponent::Scale
356       Объявляет — const FVector Data = BoneProxy->Scale;
357       Вызывает TBaseStructure<FVector>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr)
358       Выходит из ближайшего цикла или switch — break;
360     Ветка ESlateTransformComponent::Max
361     Ветка default
363       Объявляет — const FEulerTransform Data(BoneProxy->Location, BoneProxy->Rotation, BoneProxy->Scale);
364       Вызывает TBaseStructure<FEulerTransform>::Get()->ExportText(Content, &Data, &Data, nullptr, PPF_None, nullptr)
365       Выходит из ближайшего цикла или switch — break;
369   Если (!Content.IsEmpty())
371     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Content)
```

<a id="sym-1101006"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60702

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 376 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60702(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 376–460

```
375 Захват лямбды — [TransformType, BoneProxiesView]
377 Объявляет — FString Content;
378 Вызывает FPlatformApplicationMisc::ClipboardPaste(Content)
380 Если (Content.IsEmpty() || TransformType != UBoneProxy::TransformType_Bone)
382   Завершает вызов без значения
385 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteTransform", "Paste Transform"));
387 Объявляет — static const FName LocationPropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Location);
388 Объявляет — static const FName RotationPropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Rotation);
389 Объявляет — static const FName ScalePropertyName = GET_MEMBER_NAME_CHECKED(UBoneProxy, Scale);
391 Перебор — for (UBoneProxy* BoneProxy : BoneProxiesView)
393   Если (!BoneProxy->bIsTransformEditable)
395     Переходит к следующей итерации — continue;
397   Если (const UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
399     Вызывает Component->PreviewInstance->SetFlags(RF_Transactional)
400     Вызывает Component->PreviewInstance->Modify()
402     Выбор ветви — switch(InComponent)
404       Ветка ESlateTransformComponent::Location
406         Объявляет — FVector Data = BoneProxy->Location;
407         Если (GetDataFromContent(Content, Data))
409           Вызывает BoneProxy->OnPreEditChange(LocationPropertyName)
410           Записывает в BoneProxy->Location значение Data
411           Вызывает BoneProxy->OnPostEditChangeProperty(LocationPropertyName)
413         Выходит из ближайшего цикла или switch — break;
415       Ветка ESlateTransformComponent::Rotation
417         Объявляет — FRotator Data = BoneProxy->Rotation;
418         Если (GetDataFromContent(Content, Data))
420           Вызывает BoneProxy->OnPreEditChange(RotationPropertyName)
421           Записывает в BoneProxy->Rotation значение Data
422           Вызывает BoneProxy->OnPostEditChangeProperty(RotationPropertyName)
424         Выходит из ближайшего цикла или switch — break;
426       Ветка ESlateTransformComponent::Scale
428         Объявляет — FVector Data = BoneProxy->Scale;
429         Если (GetDataFromContent(Content, Data))
431           Вызывает BoneProxy->OnPreEditChange(ScalePropertyName)
432           Записывает в BoneProxy->Scale значение Data
433           Вызывает BoneProxy->OnPostEditChangeProperty(ScalePropertyName)
435         Выходит из ближайшего цикла или switch — break;
437       Ветка ESlateTransformComponent::Max
438       Ветка default
440         Объявляет — FEulerTransform Data = FEulerTransform::Identity;
441         Если (GetDataFromContent(Content, Data))
443           Вызывает BoneProxy->OnPreEditChange(LocationPropertyName)
444           Записывает в BoneProxy->Location значение Data.GetLocation()
445           Вызывает BoneProxy->OnPostEditChangeProperty(LocationPropertyName)
447           Вызывает BoneProxy->OnPreEditChange(RotationPropertyName)
448           Записывает в BoneProxy->Rotation значение Data.Rotator()
449           Вызывает BoneProxy->OnPostEditChangeProperty(RotationPropertyName)
451           Вызывает BoneProxy->OnPreEditChange(ScalePropertyName)
452           Записывает в BoneProxy->Scale значение Data.GetScale3D()
453           Вызывает BoneProxy->OnPostEditChangeProperty(ScalePropertyName)
455         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1101007"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60802

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 462 · function

```
bool FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60802(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 462–471

```
461 Захват лямбды — [TransformType, BoneProxiesView]
463 Перебор — for(UBoneProxy* BoneProxy : BoneProxiesView)
465   Если (BoneProxy->DiffersFromDefault(InComponent, TransformType))
467     Возвращает true
470 Возвращает false
```

<a id="sym-1101008"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60902

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 473 · function

```
FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60902(ESlateTransformComponent::Type InComponent)
```

Лямбда AST · строки 473–480

```
472 Захват лямбды — [TransformType, BoneProxiesView]
474 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetToDefault", "Reset to Default"));
476 Перебор — for(UBoneProxy* BoneProxy : BoneProxiesView)
478   Вызывает BoneProxy->ResetToDefault(InComponent, TransformType)
```

<a id="sym-1101009"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60a02

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 483 · function

```
EVisibility FBoneProxyDetailsCustomization::CustomizeDetails::__anondeb0a0b60a02()
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — [TransformChoiceWidget, TransformType]
484 Возвращает TransformChoiceWidget->HasValue(TransformType) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101010"></a>

## FBoneProxyDetailsCustomization::IsResetLocationVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 505 · function

```
bool FBoneProxyDetailsCustomization::IsResetLocationVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 505–522

```
507 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
509   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
511     Если (FAnimNode_ModifyBone* ModifyBone = Component->PreviewInstance->FindModifiedBone(BoneProxy->BoneName))
513       Если (ModifyBone->Translation != FVector::ZeroVector && BoneProxy->bIsTransformEditable)
515         Возвращает true
521 Возвращает false
```

<a id="sym-1101011"></a>

## FBoneProxyDetailsCustomization::IsResetRotationVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 524 · function

```
bool FBoneProxyDetailsCustomization::IsResetRotationVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 524–541

```
526 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
528   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
530     Если (FAnimNode_ModifyBone* ModifyBone = Component->PreviewInstance->FindModifiedBone(BoneProxy->BoneName))
532       Если (ModifyBone->Rotation != FRotator::ZeroRotator && BoneProxy->bIsTransformEditable)
534         Возвращает true
540 Возвращает false
```

<a id="sym-1101012"></a>

## FBoneProxyDetailsCustomization::IsResetScaleVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 543 · function

```
bool FBoneProxyDetailsCustomization::IsResetScaleVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 543–560

```
545 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
547   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
549     Если (FAnimNode_ModifyBone* ModifyBone = Component->PreviewInstance->FindModifiedBone(BoneProxy->BoneName))
551       Если (ModifyBone->Scale != FVector(1.0f) && BoneProxy->bIsTransformEditable)
553         Возвращает true
559 Возвращает false
```

<a id="sym-1101013"></a>

## FBoneProxyDetailsCustomization::HandleResetLocation

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 562 · function

```
void FBoneProxyDetailsCustomization::HandleResetLocation(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 562–579

```
564 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetLocation", "Reset Location"));
566 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
568   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
570     Вызывает BoneProxy->Modify()
571     Вызывает Component->PreviewInstance->Modify()
573     Объявляет — FAnimNode_ModifyBone& ModifyBone = Component->PreviewInstance->ModifyBone(BoneProxy->BoneName);
574     Записывает в ModifyBone.Translation значение FVector::ZeroVector
576     Вызывает RemoveUnnecessaryModifications(Component, ModifyBone)
```

<a id="sym-1101014"></a>

## FBoneProxyDetailsCustomization::HandleResetRotation

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 581 · function

```
void FBoneProxyDetailsCustomization::HandleResetRotation(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 581–598

```
583 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRotation", "Reset Rotation"));
585 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
587   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
589     Вызывает BoneProxy->Modify()
590     Вызывает Component->PreviewInstance->Modify()
592     Объявляет — FAnimNode_ModifyBone& ModifyBone = Component->PreviewInstance->ModifyBone(BoneProxy->BoneName);
593     Записывает в ModifyBone.Rotation значение FRotator::ZeroRotator
595     Вызывает RemoveUnnecessaryModifications(Component, ModifyBone)
```

<a id="sym-1101015"></a>

## FBoneProxyDetailsCustomization::HandleResetScale

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 600 · function

```
void FBoneProxyDetailsCustomization::HandleResetScale(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

AST · строки 600–617

```
602 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetScale", "Reset Scale"));
604 Перебор — for (UBoneProxy* BoneProxy : InBoneProxies)
606   Если (UDebugSkelMeshComponent* Component = BoneProxy->SkelMeshComponent.Get())
608     Вызывает BoneProxy->Modify()
609     Вызывает Component->PreviewInstance->Modify()
611     Объявляет — FAnimNode_ModifyBone& ModifyBone = Component->PreviewInstance->ModifyBone(BoneProxy->BoneName);
612     Записывает в ModifyBone.Scale значение FVector(1.0f)
614     Вызывает RemoveUnnecessaryModifications(Component, ModifyBone)
```

<a id="sym-1101016"></a>

## FBoneProxyDetailsCustomization::RemoveUnnecessaryModifications

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.cpp, строка 619 · function

```
void FBoneProxyDetailsCustomization::RemoveUnnecessaryModifications(UDebugSkelMeshComponent * Component,FAnimNode_ModifyBone & ModifyBone)
```

AST · строки 619–625

```
621 Если (ModifyBone.Translation == FVector::ZeroVector && ModifyBone.Rotation == FRotator::ZeroRotator && ModifyBone.Scale == FVector(1.0f))
623   Вызывает Component->PreviewInstance->RemoveBoneModification(ModifyBone.BoneToModify.BoneName)
```

<a id="sym-1101017"></a>

## FBoneProxyDetailsCustomization::MakeInstance

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FBoneProxyDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBoneProxyDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FBoneProxyDetailsCustomization)
```

<a id="sym-1101018"></a>

## FBoneProxyDetailsCustomization::CustomizeDetails

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 22 · prototype

```
void FBoneProxyDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1101.md#sym-1101000)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1101019"></a>

## FBoneProxyDetailsCustomization::IsResetLocationVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 26 · prototype

```
bool FBoneProxyDetailsCustomization::IsResetLocationVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101010)

Комментарий исходника

```
Handle reset to defaults visibility
```

<a id="sym-1101020"></a>

## FBoneProxyDetailsCustomization::IsResetRotationVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 29 · prototype

```
bool FBoneProxyDetailsCustomization::IsResetRotationVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101011)

Комментарий исходника

```
Handle reset to defaults visibility
```

<a id="sym-1101021"></a>

## FBoneProxyDetailsCustomization::IsResetScaleVisible

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 32 · prototype

```
bool FBoneProxyDetailsCustomization::IsResetScaleVisible(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101012)

Комментарий исходника

```
Handle reset to defaults visibility
```

<a id="sym-1101022"></a>

## FBoneProxyDetailsCustomization::HandleResetLocation

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 35 · prototype

```
void FBoneProxyDetailsCustomization::HandleResetLocation(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101013)

Комментарий исходника

```
Handle resetting defaults
```

<a id="sym-1101023"></a>

## FBoneProxyDetailsCustomization::HandleResetRotation

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 38 · prototype

```
void FBoneProxyDetailsCustomization::HandleResetRotation(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101014)

Комментарий исходника

```
Handle resetting defaults
```

<a id="sym-1101024"></a>

## FBoneProxyDetailsCustomization::HandleResetScale

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 41 · prototype

```
void FBoneProxyDetailsCustomization::HandleResetScale(TSharedPtr<IPropertyHandle> InPropertyHandle,TArrayView<UBoneProxy * > InBoneProxies)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101015)

Комментарий исходника

```
Handle resetting defaults
```

<a id="sym-1101025"></a>

## FBoneProxyDetailsCustomization::RemoveUnnecessaryModifications

Source/Editor/SkeletonEditor/Private/BoneProxyDetailsCustomization.h, строка 44 · prototype

```
void FBoneProxyDetailsCustomization::RemoveUnnecessaryModifications(UDebugSkelMeshComponent * Component,FAnimNode_ModifyBone & ModifyBone)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101016)

Комментарий исходника

```
Remove any modification node if it has no effect
```

<a id="sym-1101026"></a>

## FSocketTextObjectFactory::FSocketTextObjectFactory

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 48 · function

```
FSocketTextObjectFactory::FSocketTextObjectFactory(USkeleton * InSkeleton,USkeletalMesh * InSkeletalMesh,FName InPasteBone,FNameCorrectionFunction InNameCorrector)
```

AST · строки 48–56

```
49 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , PasteBone(InPasteBone) , Skeleton(InSkeleton) , SkeletalMesh(InSkeletalMesh) , NameCorrector(InNameCorrector)
55 Вызывает check(Skeleton)
```

<a id="sym-1101027"></a>

## FSocketTextObjectFactory::CanCreateClass

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 63 · function

```
bool FSocketTextObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-1101028"></a>

## FSocketTextObjectFactory::ProcessConstructedObject

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 65 · function

```
void FSocketTextObjectFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST с фрагментами · строки 65–102

```
67 Объявляет — USkeletalMeshSocket* NewSocket = CastChecked<USkeletalMeshSocket>(CreatedObject);
68 Вызывает CreatedSockets.Add(NewSocket)
70 Объявляет — const FReferenceSkeleton* RefSkel = nullptr;
72 Вызывает NameCorrector(NewSocket, SkeletalMesh)
74 Если (USkeletalMesh* SocketMesh = Cast<USkeletalMesh>(NewSocket->GetOuter()))
76   Вызывает SocketMesh->GetMeshOnlySocketList().Add(NewSocket)
77   Записывает в RefSkel значение &SocketMesh->GetRefSkeleton()
79 Иначе
79   Если (USkeleton* SocketSkeleton = Cast<USkeleton>(NewSocket->GetOuter()))
81     Вызывает SocketSkeleton->Sockets.Add(NewSocket)
82     Записывает в RefSkel значение &SocketSkeleton->GetReferenceSkeleton()
84   Иначе
86     Вызывает check(false)
89 Если (!PasteBone.IsNone())
92   Записывает в NewSocket->BoneName значение PasteBone
94 Иначе
97   Если (RefSkel->FindBoneIndex(NewSocket->BoneName) == INDEX_NONE)
99     Записывает в NewSocket->BoneName значение RefSkel->GetBoneName(0)
```

<a id="sym-1101029"></a>

## FSocketTextObjectFactory::ProcessUnidentifiedLine

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 104 · function

```
void FSocketTextObjectFactory::ProcessUnidentifiedLine(const FString & StrLine)
```

AST · строки 104–109

```
106 Объявляет — bool bIsOnSkeleton;
107 Вызывает FParse::Bool(*StrLine, TEXT("IsOnSkeleton="), bIsOnSkeleton)
108 Записывает в bExpectingMeshSocket значение !bIsOnSkeleton
```

<a id="sym-1101030"></a>

## FSocketTextObjectFactory::GetParentForNewObject

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 111 · function

```
UObject * FSocketTextObjectFactory::GetParentForNewObject(const UClass * ObjClass)
```

AST · строки 111–116

```
113 Объявляет — UObject* Target = (bExpectingMeshSocket && SkeletalMesh) ? (UObject*)SkeletalMesh : (UObject*)Skeleton;
114 Вызывает Target->Modify()
115 Возвращает Target
```

<a id="sym-1101031"></a>

## FEditableSkeleton::FEditableSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 135 · function

```
FEditableSkeleton::FEditableSkeleton(USkeleton * InSkeleton)
```

AST · строки 135–140

```
136 Инициализирует — : Skeleton(InSkeleton)
138 Вызывает check(Skeleton)
139 Вызывает Skeleton->SetFlags(RF_Transactional)
```

<a id="sym-1101032"></a>

## FEditableSkeleton::GetSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 142 · function

```
const USkeleton & FEditableSkeleton::GetSkeleton() const
```

Границы Ctags · строки 142–146

```
144 Вызывает check(Skeleton)
145 Возвращает *Skeleton
```

<a id="sym-1101033"></a>

## FEditableSkeleton::IsSkeletonValid

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 148 · function

```
bool FEditableSkeleton::IsSkeletonValid() const
```

Результат определяет оператор != для левого операнда Skeleton и правого операнда nullptr.

AST · строки 148–151

```
150 Возвращает Skeleton != nullptr
```

<a id="sym-1101034"></a>

## FEditableSkeleton::GetBlendProfiles

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 153 · function

```
const TArray<class UBlendProfile * > & FEditableSkeleton::GetBlendProfiles() const
```

Границы Ctags · строки 153–157

```
155 Вызывает check(Skeleton)
156 Возвращает Skeleton->BlendProfiles
```

<a id="sym-1101035"></a>

## FEditableSkeleton::GetBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 159 · function

```
UBlendProfile * FEditableSkeleton::GetBlendProfile(const FName & NameToUse)
```

AST · строки 159–162

```
161 Возвращает Skeleton ? Skeleton->GetBlendProfile(NameToUse) : nullptr
```

<a id="sym-1101036"></a>

## FEditableSkeleton::CreateNewBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 164 · function

```
UBlendProfile * FEditableSkeleton::CreateNewBlendProfile(const FName & NameToUse)
```

AST · строки 164–169

```
166 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateBlendProfile", "Create Blend Profile"));
168 Возвращает Skeleton ? Skeleton->CreateNewBlendProfile(NameToUse) : nullptr
```

<a id="sym-1101037"></a>

## FEditableSkeleton::RemoveBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 171 · function

```
void FEditableSkeleton::RemoveBlendProfile(UBlendProfile * InBlendProfile)
```

AST · строки 171–181

```
173 Если (InBlendProfile && Skeleton)
175   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveBlendProfile", "Remove Blend Profile"));
177   Вызывает Skeleton->Modify()
178   Вызывает Skeleton->BlendProfiles.Remove(InBlendProfile)
179   Вызывает InBlendProfile->MarkAsGarbage()
```

<a id="sym-1101038"></a>

## FEditableSkeleton::RenameBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 183 · function

```
UBlendProfile * FEditableSkeleton::RenameBlendProfile(const FName & InBlendProfileName,const FName & InNewBlendProfileName)
```

AST · строки 183–200

```
185 Если (!Skeleton)
187   Возвращает nullptr
190 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameBlendProfile", "Rename Blend Profile"));
192 Объявляет — UBlendProfile* Profile = Skeleton->RenameBlendProfile(InBlendProfileName, InNewBlendProfileName);
194 Если (Profile == nullptr)
196   Вызывает Transaction.Cancel()
199 Возвращает Profile
```

<a id="sym-1101039"></a>

## FEditableSkeleton::SetBlendProfileScale

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 202 · function

```
void FEditableSkeleton::SetBlendProfileScale(const FName & InBlendProfileName,const FName & InBoneName,float InNewScale,bool bInRecurse)
```

AST · строки 202–218

```
204 Если (!Skeleton)
206   Завершает вызов без значения
209 Если (UBlendProfile* BlendProfile = GetBlendProfile(InBlendProfileName))
211   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendProfileScale", "Set Blend Profile Scale"));
213   Вызывает BlendProfile->SetFlags(RF_Transactional)
214   Вызывает BlendProfile->Modify()
215   Объявляет — const int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(InBoneName);
216   Вызывает BlendProfile->SetBoneBlendScale(BoneIndex, InNewScale, bInRecurse, true)
```

<a id="sym-1101040"></a>

## FEditableSkeleton::SetBlendProfileMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 220 · function

```
void FEditableSkeleton::SetBlendProfileMode(FName InBlendProfileName,EBlendProfileMode ProfileMode)
```

AST · строки 220–241

```
222 Если (UBlendProfile* BlendProfile = GetBlendProfile(InBlendProfileName))
224   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendProfileMode", "Set Blend Profile Mode"));
226   Объявляет — const bool bWasBlendMask = BlendProfile->IsBlendMask();
227   Вызывает BlendProfile->SetFlags(RF_Transactional)
228   Вызывает BlendProfile->Modify()
229   Записывает в BlendProfile->Mode значение ProfileMode
230   Объявляет — const bool bIsBlendMask = BlendProfile->IsBlendMask();
232   Если (bWasBlendMask != bIsBlendMask)
234     Цикл — for (int32 EntryIndex = BlendProfile->GetNumBlendEntries() - 1; EntryIndex >= 0; --EntryIndex)
236       Объявляет — const FBlendProfileBoneEntry& Entry = BlendProfile->ProfileEntries[EntryIndex];
237       Вызывает BlendProfile->SetBoneBlendScale(Entry.BoneReference.BoneName, Entry.BlendScale)
```

<a id="sym-1101041"></a>

## FEditableSkeleton::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 243 · function

```
void FEditableSkeleton::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Skeleton. Сам вызов записан как отдельная инструкция.

AST · строки 243–247

```
246 Вызывает Collector.AddReferencedObject(Skeleton)
```

<a id="sym-1101042"></a>

## FEditableSkeleton::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 249 · function

```
void FEditableSkeleton::SetBoneTranslationRetargetingMode(FName InBoneName,EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

AST · строки 249–261

```
251 Если (!Skeleton)
253   Завершает вызов без значения
255 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBoneTranslationRetargetingMode", "Set Bone Translation Retargeting Mode"));
256 Вызывает Skeleton->Modify()
258 Объявляет — const int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(InBoneName);
259 Вызывает Skeleton->SetBoneTranslationRetargetingMode(BoneIndex, NewRetargetingMode)
260 Вызывает FAssetNotifications::SkeletonNeedsToBeSaved(Skeleton)
```

<a id="sym-1101043"></a>

## FEditableSkeleton::GetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 263 · function

```
EBoneTranslationRetargetingMode::Type FEditableSkeleton::GetBoneTranslationRetargetingMode(FName InBoneName) const
```

AST · строки 263–271

```
265 Если (!Skeleton)
267   Возвращает EBoneTranslationRetargetingMode::Animation
269 Объявляет — const int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(InBoneName);
270 Возвращает Skeleton->GetBoneTranslationRetargetingMode(BoneIndex)
```

<a id="sym-1101044"></a>

## FEditableSkeleton::RefreshBoneTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 273 · function

```
void FEditableSkeleton::RefreshBoneTree()
```

Передаёт управление OnTreeRefresh.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101045"></a>

## FEditableSkeleton::DoesSocketAlreadyExist

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 278 · function

```
bool FEditableSkeleton::DoesSocketAlreadyExist(const USkeletalMeshSocket * InSocket,const FText & InSocketName,ESocketParentType SocketParentType,USkeletalMesh * InSkeletalMesh) const
```

AST · строки 278–309

```
280 Если (!Skeleton)
282   Возвращает false
285 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>* SocketArrayPtr = nullptr;
286 Если (SocketParentType == ESocketParentType::Mesh && InSkeletalMesh)
288   Записывает в SocketArrayPtr значение &InSkeletalMesh->GetMeshOnlySocketList()
290 Иначе
290   Если (SocketParentType == ESocketParentType::Skeleton)
292     Записывает в SocketArrayPtr значение &Skeleton->Sockets
295 Если (SocketArrayPtr != nullptr)
297   Цикл — for (auto SocketIt = SocketArrayPtr->CreateConstIterator(); SocketIt; ++SocketIt)
299     Объявляет — USkeletalMeshSocket* Socket = *(SocketIt);
301     Если (InSocket != Socket && Socket->SocketName.ToString() == InSocketName.ToString())
303       Возвращает true
308 Возвращает false
```

<a id="sym-1101046"></a>

## FEditableSkeleton::GetAssetsContainingCurves

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 311 · function

```
void FEditableSkeleton::GetAssetsContainingCurves(const FName & InContainerName,const TArray<FName> & InNames,TArray<FAssetData> & OutAssets) const
```

AST · строки 311–377

```
313 Если (!Skeleton)
315   Вызывает OutAssets.Empty()
316   Завершает вызов без значения
319 Объявляет — FAssetData SkeletonData(Skeleton);
320 Объявляет — const FString CurrentSkeletonName = SkeletonData.GetExportTextName();
322 Объявляет — FAssetRegistryModule& AssetModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
323 Вызывает AssetModule.Get().GetAssetsByClass(UAnimationAsset::StaticClass()->GetClassPathName(), OutAssets, true)
325 Вызывает GWarn->BeginSlowTask(LOCTEXT("CollectAnimationsTaskDesc", "Collecting assets..."), true)
327 Цикл — for (int32 Idx = OutAssets.Num() - 1; Idx >= 0; --Idx)
329   Объявляет — FAssetData& Data = OutAssets[Idx];
330   Объявляет — bool bAssetContainsRemovableCurves = false;
332   Объявляет — const FString SkeletonDataTag = Data.GetTagValueRef<FString>("Skeleton");
333   Если (!SkeletonDataTag.IsEmpty() && SkeletonDataTag == CurrentSkeletonName)
335     Объявляет — FString CurveData;
336     Если (!Data.GetTagValue(USkeleton::CurveNameTag, CurveData))
341       Объявляет — UObject* Asset = Data.GetAsset();
342       Вызывает check(Asset)
343       Объявляет — FAssetRegistryTagsContextData TagsContext(Asset, EAssetRegistryTagsCaller::Uncategorized);
344       Вызывает Asset->GetAssetRegistryTags(TagsContext)
346       Объявляет — UObject::FAssetRegistryTag* CurveTag = TagsContext.Tags.Find(USkeleton::CurveNameTag);
347       Если (CurveTag)
349         Записывает в CurveData значение CurveTag->Value
353     Если (!CurveData.IsEmpty())
355       Объявляет — TArray<FString> ParsedCurveNames;
356       Вызывает CurveData.ParseIntoArray(ParsedCurveNames, *USkeleton::CurveTagDelimiter, true)
358       Перебор — for (const FString& CurveString : ParsedCurveNames)
360         Объявляет — FName CurveName(*CurveString);
361         Если (InNames.Contains(CurveName))
363           Записывает в bAssetContainsRemovableCurves значение true
364           Выходит из ближайшего цикла или switch — break;
370   Если (!bAssetContainsRemovableCurves)
372     Вызывает OutAssets.RemoveAtSwap(Idx,EAllowShrinking::No)
376 Вызывает GWarn->EndSlowTask()
```

<a id="sym-1101047"></a>

## FEditableSkeleton::GenerateUniqueSocketName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 379 · function

```
FName FEditableSkeleton::GenerateUniqueSocketName(FName InName,USkeletalMesh * InSkeletalMesh)
```

AST · строки 379–395

```
381 Если (DoesSocketAlreadyExist(nullptr, FText::FromName(InName), ESocketParentType::Skeleton, InSkeletalMesh ) || DoesSocketAlreadyExist(nullptr, FText::FromName(InName), ESocketParentType::Mesh, InSkeletalMesh))
383   Объявляет — int32 NewNumber = InName.GetNumber();
386   Цикл с условием — while (DoesSocketAlreadyExist(NULL, FText::FromName(FName(InName, NewNumber)), ESocketParentType::Skeleton, InSkeletalMesh) || (InSkeletalMesh ? DoesSocketAlreadyExist(NULL, FText::FromName(FName(InName, NewNumber)), ESocketParentType::Mesh, InSkeletalMesh) : false))
389     Операция — ++NewNumber
392   Возвращает FName(InName, NewNumber)
394 Возвращает InName
```

<a id="sym-1101048"></a>

## FindSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 397 · function

```
USkeletalMeshSocket * FindSocket(const FName & InSocketName,USkeletalMesh * InSkeletalMesh,USkeleton * InSkeleton)
```

AST · строки 397–413

```
399 Объявляет — USkeletalMeshSocket* Socket = nullptr;
402 Если (InSkeletalMesh != nullptr)
404   Записывает в Socket значение InSkeletalMesh->FindSocket(InSocketName)
407 Если (Socket == nullptr && InSkeleton != nullptr)
409   Записывает в Socket значение InSkeleton->FindSocket(InSocketName)
412 Возвращает Socket
```

<a id="sym-1101049"></a>

## FEditableSkeleton::RenameSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 415 · function

```
void FEditableSkeleton::RenameSocket(const FName OldSocketName,const FName NewSocketName,USkeletalMesh * InSkeletalMesh)
```

AST · строки 415–483

```
417 Объявляет — USkeletalMeshSocket* SocketData = FindSocket(OldSocketName, InSkeletalMesh, Skeleton);
419 Если (SocketData != nullptr)
421   Объявляет — const FScopedTransaction Transaction(Skeleton->PreviewAttachedAssetContainer.Num() > 0 ? LOCTEXT("RenameSocketAndMoveAttachments", "Rename Socket And Move Attachments") : LOCTEXT("RenameSocket", "Rename Socket"));
422   Вызывает SocketData->SetFlags(RF_Transactional)
423   Вызывает SocketData->Modify()
425   Записывает в SocketData->SocketName значение NewSocketName
427   Объявляет — bool bSkeletonModified = false;
428   Цикл — for (int AttachedObjectIndex = 0; AttachedObjectIndex < Skeleton->PreviewAttachedAssetContainer.Num(); ++AttachedObjectIndex)
430     Объявляет — FPreviewAttachedObjectPair& Pair = Skeleton->PreviewAttachedAssetContainer[AttachedObjectIndex];
431     Если (Pair.AttachedTo == OldSocketName)
434       Если (!bSkeletonModified)
436         Вызывает Skeleton->Modify()
437         Записывает в bSkeletonModified значение true
439       Записывает в Pair.AttachedTo значение NewSocketName
443     Перебор — for (TWeakPtr<SSkeletonTree> SkeletonTree : SkeletonTrees)
445       Если (SkeletonTree.IsValid())
447         Вызывает SkeletonTree.Pin()->PostRenameSocket(Pair.GetAttachedObject(), OldSocketName, Pair.AttachedTo)
452   Если (InSkeletalMesh != nullptr)
454     Объявляет — FPreviewAssetAttachContainer& PreviewAttachedAssetContainer = InSkeletalMesh->GetPreviewAttachedAssetContainer();
455     Объявляет — bool bMeshModified = false;
456     Цикл — for (int AttachedObjectIndex = 0; AttachedObjectIndex < PreviewAttachedAssetContainer.Num(); ++AttachedObjectIndex)
458       Объявляет — FPreviewAttachedObjectPair& Pair = PreviewAttachedAssetContainer[AttachedObjectIndex];
459       Если (Pair.AttachedTo == OldSocketName)
463         Если (!bMeshModified)
465           Вызывает InSkeletalMesh->Modify()
466           Записывает в bMeshModified значение true
468         Записывает в Pair.AttachedTo значение NewSocketName
471       Перебор — for (TWeakPtr<SSkeletonTree> SkeletonTree : SkeletonTrees)
473         Если (SkeletonTree.IsValid())
475           Вызывает SkeletonTree.Pin()->PostRenameSocket(Pair.GetAttachedObject(), OldSocketName, Pair.AttachedTo)
481   Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101050"></a>

## FEditableSkeleton::SetSocketParent

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 485 · function

```
void FEditableSkeleton::SetSocketParent(const FName & SocketName,const FName & NewParentName,USkeletalMesh * InSkeletalMesh,bool bKeepAbsoluteLocation)
```

AST · строки 485–541

```
487 Если (!Skeleton)
489   Завершает вызов без значения
492 Объявляет — USkeletalMeshSocket* Socket = nullptr;
493 Объявляет — const FReferenceSkeleton* ReferenceSkeleton = nullptr;
495 Если (InSkeletalMesh)
497   Записывает в Socket значение InSkeletalMesh->FindSocket(SocketName)
498   Записывает в ReferenceSkeleton значение &InSkeletalMesh->GetRefSkeleton()
500 Если (!Socket && Skeleton)
502   Записывает в Socket значение Skeleton->FindSocket(SocketName)
503   Записывает в ReferenceSkeleton значение &Skeleton->GetReferenceSkeleton()
505 Если (Socket)
508   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReparentSocket", "Re-parent Socket"));
510   Вызывает Socket->SetFlags(RF_Transactional)
511   Вызывает Socket->Modify()
513   Если (bKeepAbsoluteLocation)
515     Объявляет — const int32 OldBoneIndex = ReferenceSkeleton->FindBoneIndex(Socket->BoneName);
516     Объявляет — const int32 NewBoneIndex = ReferenceSkeleton->FindBoneIndex(NewParentName);
518     Если (OldBoneIndex != NewBoneIndex && OldBoneIndex != INDEX_NONE && NewBoneIndex != INDEX_NONE)
522       Объявляет — const FTransform OldRefTransform = ReferenceSkeleton->GetBoneAbsoluteTransform(OldBoneIndex);
523       Объявляет — const FTransform NewRefTransform = ReferenceSkeleton->GetBoneAbsoluteTransform(NewBoneIndex);
525       Вызывает Socket->SetSocketLocalTransform(Socket->GetSocketLocalTransform() * OldRefTransform * NewRefTransform.Inverse())
529   Записывает в Socket->BoneName значение NewParentName
531   Перебор — for (TWeakPtr<SSkeletonTree> SkeletonTree : SkeletonTrees)
533     Если (SkeletonTree.IsValid())
535       Вызывает SkeletonTree.Pin()->PostSetSocketParent()
539   Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101051"></a>

## FEditableSkeleton::HandlePasteSockets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 543 · function

```
void FEditableSkeleton::HandlePasteSockets(const FName & InBoneName,USkeletalMesh * InSkeletalMesh)
```

AST · строки 543–574

```
545 Если (!Skeleton)
547   Завершает вызов без значения
550 Объявляет — FString PasteString;
551 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
552 Объявляет — const TCHAR* PastePtr = *PasteString;
554 Объявляет — FString PasteLine;
555 Вызывает FParse::Line(&PastePtr, PasteLine)
557 Если (PasteLine == SocketCopyPasteHeader)
559   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteSockets", "Paste sockets"));
561   Объявляет — int32 NumSocketsToPaste;
562   Вызывает FParse::Line(&PastePtr, PasteLine)
563   Вызывает FParse::Value(*PasteLine, TEXT("NumSockets="), NumSocketsToPaste)
565   Объявляет — FSocketTextObjectFactory TextObjectFactory( Skeleton, InSkeletalMesh, InBoneName, [this](USkeletalMeshSocket* NewSocket, USkeletalMesh* InLocalSkeletalMesh) { NewSocket->SocketName = GenerateUniqueSocketName(NewSocket->SocketName, InLocalSkeletalMesh); } );
572   Вызывает TextObjectFactory.ProcessBuffer(nullptr, RF_Transactional, PastePtr)
```

<a id="sym-1101052"></a>

## FEditableSkeleton::HandlePasteSockets::__anon554c75f00102

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 569 · function

```
FEditableSkeleton::HandlePasteSockets::__anon554c75f00102(USkeletalMeshSocket* NewSocket, USkeletalMesh* InLocalSkeletalMesh)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [this]
570 Записывает в NewSocket->SocketName значение GenerateUniqueSocketName(NewSocket->SocketName, InLocalSkeletalMesh)
```

<a id="sym-1101053"></a>

## FEditableSkeleton::AddSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 576 · function

```
USkeletalMeshSocket * FEditableSkeleton::AddSocket(const FName & InBoneName)
```

AST · строки 576–581

```
578 Объявляет — USkeletalMeshSocket* NewSocket = HandleAddSocket(InBoneName);
579 Вызывает OnTreeRefresh.Broadcast()
580 Возвращает NewSocket
```

<a id="sym-1101054"></a>

## FEditableSkeleton::HandleAddSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 583 · function

```
USkeletalMeshSocket * FEditableSkeleton::HandleAddSocket(const FName & InBoneName)
```

AST · строки 583–601

```
585 Если (!Skeleton)
587   Возвращает nullptr
589 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSocket", "Add Socket to Skeleton"));
590 Вызывает Skeleton->Modify()
592 Объявляет — USkeletalMeshSocket* NewSocket = NewObject<USkeletalMeshSocket>(Skeleton);
593 Вызывает check(NewSocket)
595 Записывает в NewSocket->BoneName значение InBoneName
596 Объявляет — FString SocketName = NewSocket->BoneName.ToString() + LOCTEXT("SocketPostfix", "Socket").ToString();
597 Записывает в NewSocket->SocketName значение GenerateUniqueSocketName(*SocketName, nullptr)
599 Вызывает Skeleton->Sockets.Add(NewSocket)
600 Возвращает NewSocket
```

<a id="sym-1101055"></a>

## FEditableSkeleton::HandleAddVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 603 · function

```
bool FEditableSkeleton::HandleAddVirtualBone(const FName SourceBoneName,const FName TargetBoneName)
```

AST · строки 603–607

```
605 Объявляет — FName Dummy;
606 Возвращает HandleAddVirtualBone(SourceBoneName, TargetBoneName, Dummy)
```

<a id="sym-1101056"></a>

## FEditableSkeleton::HandleAddVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 609 · function

```
bool FEditableSkeleton::HandleAddVirtualBone(const FName SourceBoneName,const FName TargetBoneName,FName & NewVirtualBoneName)
```

AST · строки 609–626

```
611 Если (!Skeleton)
613   Возвращает false
615 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddVirtualBone", "Add Virtual Bone to Skeleton"));
616 Объявляет — const bool Success = Skeleton->AddNewVirtualBone(SourceBoneName, TargetBoneName, NewVirtualBoneName);
617 Если (!Success)
619   Вызывает Transaction.Cancel()
621 Иначе
623   Вызывает OnTreeRefresh.Broadcast()
625 Возвращает Success
```

<a id="sym-1101057"></a>

## FEditableSkeleton::HandleCustomizeSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 628 · function

```
void FEditableSkeleton::HandleCustomizeSocket(USkeletalMeshSocket * InSocketToCustomize,USkeletalMesh * InSkeletalMesh)
```

AST · строки 628–646

```
630 Если (InSkeletalMesh)
632   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateMeshSocket", "Create Mesh Socket"));
633   Вызывает InSkeletalMesh->Modify()
635   Объявляет — USkeletalMeshSocket* NewSocket = NewObject<USkeletalMeshSocket>(InSkeletalMesh);
636   Вызывает check(NewSocket)
638   Записывает в NewSocket->BoneName значение InSocketToCustomize->BoneName
639   Записывает в NewSocket->SocketName значение InSocketToCustomize->SocketName
640   Записывает в NewSocket->RelativeLocation значение InSocketToCustomize->RelativeLocation
641   Записывает в NewSocket->RelativeRotation значение InSocketToCustomize->RelativeRotation
642   Записывает в NewSocket->RelativeScale значение InSocketToCustomize->RelativeScale
644   Вызывает InSkeletalMesh->GetMeshOnlySocketList().Add(NewSocket)
```

<a id="sym-1101058"></a>

## FEditableSkeleton::HandlePromoteSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 648 · function

```
void FEditableSkeleton::HandlePromoteSocket(USkeletalMeshSocket * InSocketToPromote)
```

AST · строки 648–667

```
650 Если (!Skeleton)
652   Завершает вызов без значения
654 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteSocket", "Promote Socket"));
655 Вызывает Skeleton->Modify()
657 Объявляет — USkeletalMeshSocket* NewSocket = NewObject<USkeletalMeshSocket>(Skeleton);
658 Вызывает check(NewSocket)
660 Записывает в NewSocket->BoneName значение InSocketToPromote->BoneName
661 Записывает в NewSocket->SocketName значение InSocketToPromote->SocketName
662 Записывает в NewSocket->RelativeLocation значение InSocketToPromote->RelativeLocation
663 Записывает в NewSocket->RelativeRotation значение InSocketToPromote->RelativeRotation
664 Записывает в NewSocket->RelativeScale значение InSocketToPromote->RelativeScale
666 Вызывает Skeleton->Sockets.Add(NewSocket)
```

<a id="sym-1101059"></a>

## FEditableSkeleton::HandleRemoveAllAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 669 · function

```
void FEditableSkeleton::HandleRemoveAllAssets(TSharedPtr<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 669–686

```
671 Если (!Skeleton)
673   Завершает вызов без значения
675 Объявляет — FScopedTransaction Transaction(LOCTEXT("AttachedAssetRemoveUndo", "Remove All Attached Assets"));
676 Вызывает Skeleton->Modify()
678 Вызывает DeleteAttachedObjects(Skeleton->PreviewAttachedAssetContainer, InPreviewScene)
680 Объявляет — USkeletalMesh* SkeletalMesh = InPreviewScene->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
681 Если (SkeletalMesh)
683   Вызывает SkeletalMesh->Modify()
684   Вызывает DeleteAttachedObjects(SkeletalMesh->GetPreviewAttachedAssetContainer(), InPreviewScene)
```

<a id="sym-1101060"></a>

## FEditableSkeleton::DeleteAttachedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 688 · function

```
void FEditableSkeleton::DeleteAttachedObjects(FPreviewAssetAttachContainer & AttachedAssets,TSharedPtr<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 688–700

```
690 Если (InPreviewScene.IsValid())
692   Цикл — for (auto Iter = AttachedAssets.CreateIterator(); Iter; ++Iter)
694     Объявляет — FPreviewAttachedObjectPair& Pair = (*Iter);
695     Вызывает InPreviewScene->RemoveAttachedObjectFromPreviewComponent(Pair.GetAttachedObject(), Pair.AttachedTo)
699 Вызывает AttachedAssets.ClearAllAttachedObjects()
```

<a id="sym-1101061"></a>

## FEditableSkeleton::DuplicateSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 702 · function

```
USkeletalMeshSocket * FEditableSkeleton::DuplicateSocket(const FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName,USkeletalMesh * InSkeletalMesh)
```

AST · строки 702–778

```
704 Если (!Skeleton)
706   Возвращает nullptr
708 Вызывает check(SocketInfoToDuplicate.Socket)
710 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CopySocket", "Copy Socket"));
712 Объявляет — USkeletalMeshSocket* NewSocket;
714 Объявляет — bool bModifiedSkeleton = false;
716 Если (SocketInfoToDuplicate.bSocketIsOnSkeleton)
718   Вызывает Skeleton->Modify()
719   Записывает в bModifiedSkeleton значение true
720   Записывает в NewSocket значение NewObject<USkeletalMeshSocket>(Skeleton)
722 Иначе
722   Если (InSkeletalMesh)
724     Вызывает InSkeletalMesh->Modify()
725     Записывает в NewSocket значение NewObject<USkeletalMeshSocket>(InSkeletalMesh)
727   Иначе
730     Вызывает check(0)
731     Возвращает nullptr
734 Записывает в NewSocket->SocketName значение GenerateUniqueSocketName(SocketInfoToDuplicate.Socket->SocketName, InSkeletalMesh)
735 Записывает в NewSocket->BoneName значение NewParentBoneName != "" ? NewParentBoneName : SocketInfoToDuplicate.Socket->BoneName
736 Записывает в NewSocket->RelativeLocation значение SocketInfoToDuplicate.Socket->RelativeLocation
737 Записывает в NewSocket->RelativeRotation значение SocketInfoToDuplicate.Socket->RelativeRotation
738 Записывает в NewSocket->RelativeScale значение SocketInfoToDuplicate.Socket->RelativeScale
740 Если (SocketInfoToDuplicate.bSocketIsOnSkeleton)
742   Вызывает Skeleton->Sockets.Add(NewSocket)
744 Иначе
744   Если (InSkeletalMesh)
746     Вызывает InSkeletalMesh->GetMeshOnlySocketList().Add(NewSocket)
750 Объявляет — int32 NumExistingAttachedObjects = Skeleton->PreviewAttachedAssetContainer.Num();
751 Цикл — for (int AttachedObjectIndex = 0; AttachedObjectIndex < NumExistingAttachedObjects; ++AttachedObjectIndex)
753   Объявляет — FPreviewAttachedObjectPair& Pair = Skeleton->PreviewAttachedAssetContainer[AttachedObjectIndex];
754   Если (Pair.AttachedTo == SocketInfoToDuplicate.Socket->SocketName)
756     Если (!bModifiedSkeleton)
758       Записывает в bModifiedSkeleton значение true
759       Вызывает Skeleton->Modify()
762     Перебор — for (TWeakPtr<SSkeletonTree> SkeletonTree : SkeletonTrees)
764       Если (SkeletonTree.IsValid())
766         Вызывает SkeletonTree.Pin()->PostDuplicateSocket(Pair.GetAttachedObject(), NewSocket->SocketName)
771     Вызывает Skeleton->PreviewAttachedAssetContainer.AddUniqueAttachedObject(Pair.GetAttachedObject(), NewSocket->SocketName)
775 Вызывает OnTreeRefresh.Broadcast()
777 Возвращает NewSocket
```

<a id="sym-1101062"></a>

## FEditableSkeleton::ValidatePreviewAttachedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 780 · function

```
int32 FEditableSkeleton::ValidatePreviewAttachedObjects()
```

AST · строки 780–787

```
782 Если (!Skeleton)
784   Возвращает 0
786 Возвращает Skeleton->ValidatePreviewAttachedObjects()
```

<a id="sym-1101063"></a>

## FEditableSkeleton::RecreateBoneTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 789 · function

```
void FEditableSkeleton::RecreateBoneTree(USkeletalMesh * NewPreviewMesh)
```

AST · строки 789–796

```
791 Если (!Skeleton)
793   Завершает вызов без значения
795 Вызывает Skeleton->RecreateBoneTree(NewPreviewMesh)
```

<a id="sym-1101064"></a>

## FEditableSkeleton::HandleAttachAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 798 · function

```
void FEditableSkeleton::HandleAttachAssets(const TArray<UObject * > & InObjects,const FName & InAttachToName,bool bAttachToMesh,TSharedPtr<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 798–829

```
800 Цикл — for (auto Iter = InObjects.CreateConstIterator(); Iter; ++Iter)
802   Объявляет — UObject* Object = (*Iter);
804   Если (bAttachToMesh)
806     Объявляет — USkeletalMesh* SkeletalMesh = InPreviewScene->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
807     Если (SkeletalMesh != nullptr)
809       Объявляет — FScopedTransaction Transaction(LOCTEXT("DragDropAttachMeshUndo", "Attach Assets to Mesh"));
810       Вызывает SkeletalMesh->Modify()
811       Если (InPreviewScene.IsValid())
813         Вызывает InPreviewScene->AttachObjectToPreviewComponent(Object, InAttachToName)
815       Вызывает SkeletalMesh->GetPreviewAttachedAssetContainer().AddAttachedObject(Object, InAttachToName)
818   Иначе
818     Если (Skeleton)
820       Объявляет — FScopedTransaction Transaction(LOCTEXT("DragDropAttachSkeletonUndo", "Attach Assets to Skeleton"));
821       Вызывает Skeleton->Modify()
822       Если (InPreviewScene.IsValid())
824         Вызывает InPreviewScene->AttachObjectToPreviewComponent(Object, InAttachToName)
826       Вызывает Skeleton->PreviewAttachedAssetContainer.AddAttachedObject(Object, InAttachToName)
```

<a id="sym-1101065"></a>

## FEditableSkeleton::SetBoneTranslationRetargetingModeRecursive

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 831 · function

```
void FEditableSkeleton::SetBoneTranslationRetargetingModeRecursive(const TArray<FName> & InBoneNames,EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

AST · строки 831–846

```
833 Если (Skeleton && InBoneNames.Num())
835   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBoneTranslationRetargetingModeRecursive", "Set Bone Translation Retargeting Mode Recursive"));
836   Вызывает Skeleton->Modify()
838   Перебор — for (const FName& BoneName : InBoneNames)
840     Объявляет — int32 BoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(BoneName);
841     Вызывает Skeleton->SetBoneTranslationRetargetingMode(BoneIndex, NewRetargetingMode, true)
844   Вызывает FAssetNotifications::SkeletonNeedsToBeSaved(Skeleton)
```

<a id="sym-1101066"></a>

## FEditableSkeleton::HandleDeleteAttachedAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 848 · function

```
void FEditableSkeleton::HandleDeleteAttachedAssets(const TArray<FPreviewAttachedObjectPair> & InAttachedObjects,TSharedPtr<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 848–874

```
850 Если (Skeleton && InAttachedObjects.Num() > 0)
852   Вызывает Skeleton->Modify()
853   Объявляет — USkeletalMesh* SkeletalMesh = InPreviewScene->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
854   Если (SkeletalMesh != nullptr)
856     Вызывает SkeletalMesh->Modify()
859   Перебор — for (const FPreviewAttachedObjectPair& AttachedObject : InAttachedObjects)
861     Вызывает Skeleton->PreviewAttachedAssetContainer.RemoveAttachedObject(AttachedObject.GetAttachedObject(), AttachedObject.AttachedTo)
863     Если (SkeletalMesh != nullptr)
865       Вызывает SkeletalMesh->GetPreviewAttachedAssetContainer().RemoveAttachedObject(AttachedObject.GetAttachedObject(), AttachedObject.AttachedTo)
867       Если (InPreviewScene.IsValid())
869         Вызывает InPreviewScene->RemoveAttachedObjectFromPreviewComponent(AttachedObject.GetAttachedObject(), AttachedObject.AttachedTo)
```

<a id="sym-1101067"></a>

## FEditableSkeleton::HandleDeleteSockets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 876 · function

```
void FEditableSkeleton::HandleDeleteSockets(const TArray<FSelectedSocketInfo> & InSocketInfo,TSharedPtr<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 876–925

```
878 Если (!Skeleton)
880   Завершает вызов без значения
882 Перебор — for (const FSelectedSocketInfo& SocketInfo : InSocketInfo)
884   Объявляет — FName SocketName = SocketInfo.Socket->SocketName;
886   Если (SocketInfo.bSocketIsOnSkeleton)
888     Вызывает Skeleton->Modify()
889     Вызывает Skeleton->Sockets.Remove(SocketInfo.Socket)
891   Иначе
893     Объявляет — USkeletalMesh* SkeletalMesh = InPreviewScene->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
894     Если (SkeletalMesh != nullptr)
896       Объявляет — UObject* Object = SkeletalMesh->GetPreviewAttachedAssetContainer().GetAttachedObjectByAttachName(SocketName);
897       Если (Object)
899         Вызывает SkeletalMesh->Modify()
900         Вызывает SkeletalMesh->GetPreviewAttachedAssetContainer().RemoveAttachedObject(Object, SocketName)
901         Если (InPreviewScene.IsValid())
903           Вызывает InPreviewScene->RemoveAttachedObjectFromPreviewComponent(Object, SocketName)
907       Вызывает SkeletalMesh->Modify()
908       Вызывает SkeletalMesh->GetMeshOnlySocketList().Remove(SocketInfo.Socket)
913   Цикл с условием — while (UObject* Object = Skeleton->PreviewAttachedAssetContainer.GetAttachedObjectByAttachName(SocketName))
915     Вызывает Skeleton->Modify()
916     Вызывает Skeleton->PreviewAttachedAssetContainer.RemoveAttachedObject(Object, SocketName)
917     Если (InPreviewScene.IsValid())
919       Вызывает InPreviewScene->RemoveAttachedObjectFromPreviewComponent(Object, SocketName)
924 Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101068"></a>

## FEditableSkeleton::HandleDeleteVirtualBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 927 · function

```
void FEditableSkeleton::HandleDeleteVirtualBones(const TArray<FName> & InVirtualBoneInfo,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

AST · строки 927–937

```
929 Если (!Skeleton)
931   Завершает вызов без значения
933 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveVirtualBone", "Remove Virtual Bone from Skeleton"));
934 Вызывает Skeleton->RemoveVirtualBones(InVirtualBoneInfo)
936 Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101069"></a>

## FEditableSkeleton::DoesVirtualBoneAlreadyExist

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 939 · function

```
bool FEditableSkeleton::DoesVirtualBoneAlreadyExist(const FString & InVBName) const
```

AST · строки 939–950

```
941 Объявляет — FName NewVBName = FName(*InVBName);
942 Перебор — for (const FVirtualBone& VB : Skeleton->GetVirtualBones())
944   Если (VB.VirtualBoneName == NewVBName)
946     Возвращает true
949 Возвращает false
```

<a id="sym-1101070"></a>

## FEditableSkeleton::RenameVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 952 · function

```
void FEditableSkeleton::RenameVirtualBone(const FName OriginalName,const FName InVBName)
```

AST · строки 952–962

```
954 Если (!Skeleton)
956   Завершает вызов без значения
958 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameVirtualBone", "Rename Virtual Bone in Skeleton"));
959 Вызывает Skeleton->RenameVirtualBone(OriginalName, InVBName)
961 Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101071"></a>

## FEditableSkeleton::RecursiveSetBlendProfileScales

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 964 · function

```
void FEditableSkeleton::RecursiveSetBlendProfileScales(const FName & InBlendProfileName,const TArray<FName> & InBoneNames,float InScaleToSet)
```

AST · строки 964–979

```
966 Если (!Skeleton)
968   Завершает вызов без значения
970 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBlendScalesRecursive", "Recursively Set Blend Profile Scales"));
971 Вызывает Skeleton->Modify()
973 Перебор — for (const FName& BoneName : InBoneNames)
975   Вызывает SetBlendProfileScale(InBlendProfileName, BoneName, InScaleToSet, true)
978 Вызывает FAssetNotifications::SkeletonNeedsToBeSaved(Skeleton)
```

<a id="sym-1101072"></a>

## FEditableSkeleton::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 981 · function

```
TSharedRef<ISkeletonTree> FEditableSkeleton::CreateSkeletonTree(const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 981–993

```
984 Вызывает SkeletonTrees.RemoveAll([](TWeakPtr<SSkeletonTree> InSkeletonTree) { return !InSkeletonTree.IsValid(); })
987 Объявляет — TSharedRef<SSkeletonTree> SkeletonTree = SNew(SSkeletonTree, AsShared(), InSkeletonTreeArgs);
989 Вызывает OnTreeRefresh.AddSP(&SkeletonTree.Get(), &SSkeletonTree::HandleTreeRefresh)
991 Вызывает SkeletonTrees.Add(SkeletonTree)
992 Возвращает SkeletonTree
```

<a id="sym-1101073"></a>

## FEditableSkeleton::CreateSkeletonTree::__anon554c75f00202

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 984 · function

```
FEditableSkeleton::CreateSkeletonTree::__anon554c75f00202(TWeakPtr<SSkeletonTree> InSkeletonTree)
```

Лямбда AST · строки 984–984

```
984 Захват лямбды — []
984 Возвращает !InSkeletonTree.IsValid()
```

<a id="sym-1101074"></a>

## FEditableSkeleton::CreateBlendProfilePicker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 995 · function

```
TSharedRef<SWidget> FEditableSkeleton::CreateBlendProfilePicker(const FBlendProfilePickerArgs & InArgs)
```

AST · строки 995–1012

```
998 Вызывает BlendProfilePickers.RemoveAll([](TWeakPtr<SBlendProfilePicker> InBlendProfilePicker) { return !InBlendProfilePicker.IsValid(); })
1001 Объявляет — TSharedRef<SBlendProfilePicker> BlendProfilePicker = SNew(SBlendProfilePicker, AsShared()) .InitialProfile(InArgs.InitialProfile) .OnBlendProfileSelected(InArgs.OnBlendProfileSelected) .AllowNew(InArgs.bAllowNew) .AllowClear(InArgs.bAllowClear) .AllowModify(InArgs.bAllowModify) .SupportedBlendProfileModes(InArgs.SupportedBlendProfileModes) .PropertyHandle(InArgs.PropertyHandle);
1010 Вызывает BlendProfilePickers.Add(BlendProfilePicker)
1011 Возвращает BlendProfilePicker
```

<a id="sym-1101075"></a>

## FEditableSkeleton::CreateBlendProfilePicker::__anon554c75f00302

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 998 · function

```
FEditableSkeleton::CreateBlendProfilePicker::__anon554c75f00302(TWeakPtr<SBlendProfilePicker> InBlendProfilePicker)
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — []
998 Возвращает !InBlendProfilePicker.IsValid()
```

<a id="sym-1101076"></a>

## FEditableSkeleton::DeleteAnimNotifies

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1014 · function

```
int32 FEditableSkeleton::DeleteAnimNotifies(const TArray<FName> & InNotifyNames,bool bDeleteFromAnimations)
```

AST · строки 1014–1055

```
1016 Если (!Skeleton)
1018   Возвращает 0
1020 Объявляет — int32 NumAnimationsModified = 0;
1021 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteAnimNotify", "Delete Anim Notify"));
1022 Вызывает Skeleton->Modify()
1024 Перебор — for (FName Notify : InNotifyNames)
1026   Вызывает Skeleton->AnimationNotifies.Remove(Notify)
1029 Если (bDeleteFromAnimations)
1031   Объявляет — TArray<FAssetData> CompatibleAnimSequences;
1032   Вызывает GetCompatibleAnimSequences(CompatibleAnimSequences)
1034   Цикл — for (int32 AssetIndex = 0; AssetIndex < CompatibleAnimSequences.Num(); ++AssetIndex)
1036     Объявляет — const FAssetData& PossibleAnimSequence = CompatibleAnimSequences[AssetIndex];
1037     Если (UObject* LoadedAsset = PossibleAnimSequence.GetAsset())
1039       Объявляет — UAnimSequenceBase* Sequence = CastChecked<UAnimSequenceBase>(LoadedAsset);
1041       Если (Sequence->RemoveNotifies(InNotifyNames))
1043         Операция — ++NumAnimationsModified
1049 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1050 Вызывает ActionDatabase.ClearAssetActions(UAnimBlueprint::StaticClass())
1051 Вызывает ActionDatabase.RefreshClassActions(UAnimBlueprint::StaticClass())
1052 Вызывает OnNotifiesChanged.Broadcast()
1054 Возвращает NumAnimationsModified
```

<a id="sym-1101077"></a>

## FEditableSkeleton::DeleteSyncMarkers

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1057 · function

```
int32 FEditableSkeleton::DeleteSyncMarkers(const TArray<FName> & InSyncMarkerNames,bool bDeleteFromAnimations)
```

AST · строки 1057–1096

```
1059 Если (!Skeleton)
1061   Возвращает 0
1063 Объявляет — int32 NumAnimationsModified = 0;
1064 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSyncMarkers", "Delete Sync Markers"));
1065 Вызывает Skeleton->Modify()
1067 Перебор — for (FName Marker : InSyncMarkerNames)
1069   Вызывает Skeleton->RemoveMarkerName(Marker)
1072 Если (bDeleteFromAnimations)
1074   Объявляет — TArray<FAssetData> CompatibleAnimSequences;
1075   Вызывает GetCompatibleAnimSequences(CompatibleAnimSequences)
1077   Цикл — for (int32 AssetIndex = 0; AssetIndex < CompatibleAnimSequences.Num(); ++AssetIndex)
1079     Объявляет — const FAssetData& PossibleAnimSequence = CompatibleAnimSequences[AssetIndex];
1080     Если (UObject* LoadedAsset = PossibleAnimSequence.GetAsset())
1082       Если (UAnimSequence* Sequence = Cast<UAnimSequence>(LoadedAsset))
1084         Если (Sequence->RemoveSyncMarkers(InSyncMarkerNames))
1086           Операция — ++NumAnimationsModified
1093 Вызывает OnNotifiesChanged.Broadcast()
1095 Возвращает NumAnimationsModified
```

<a id="sym-1101078"></a>

## FEditableSkeleton::AddNotify

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1098 · function

```
void FEditableSkeleton::AddNotify(FName NewName)
```

AST · строки 1098–1112

```
1100 Если (!Skeleton)
1102   Завершает вызов без значения
1104 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewNotifyToSkeleton", "Add New Anim Notify To Skeleton"));
1105 Вызывает Skeleton->Modify()
1106 Вызывает Skeleton->AddNewAnimationNotify(NewName)
1108 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1109 Вызывает ActionDatabase.ClearAssetActions(UAnimBlueprint::StaticClass())
1110 Вызывает ActionDatabase.RefreshClassActions(UAnimBlueprint::StaticClass())
1111 Вызывает OnNotifiesChanged.Broadcast()
```

<a id="sym-1101079"></a>

## FEditableSkeleton::AddSyncMarker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1114 · function

```
void FEditableSkeleton::AddSyncMarker(FName NewName)
```

AST · строки 1114–1125

```
1116 Если (!Skeleton)
1118   Завершает вызов без значения
1120 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewSyncMarkerToSkeleton", "Add New Sync Marker To Skeleton"));
1121 Вызывает Skeleton->Modify()
1122 Вызывает Skeleton->RegisterMarkerName(NewName)
1124 Вызывает OnNotifiesChanged.Broadcast()
```

<a id="sym-1101080"></a>

## FEditableSkeleton::RenameNotify

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1127 · function

```
int32 FEditableSkeleton::RenameNotify(const FName NewName,const FName OldName,bool bRenameInAnimations)
```

AST · строки 1127–1185

```
1129 Если (!Skeleton)
1131   Возвращает 0
1133 Объявляет — int32 NumAnimationsModified = 0;
1134 Объявляет — int32 Index = Skeleton->AnimationNotifies.IndexOfByKey(OldName);
1135 Если (Index != INDEX_NONE)
1137   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameAnimNotify", "Rename Anim Notify"));
1138   Вызывает Skeleton->Modify()
1140   Записывает в Skeleton->AnimationNotifies[Index] значение NewName
1142   Если (bRenameInAnimations)
1144     Объявляет — TArray<FAssetData> CompatibleAnimSequences;
1145     Вызывает GetCompatibleAnimSequences(CompatibleAnimSequences)
1147     Цикл — for (int32 AssetIndex = 0; AssetIndex < CompatibleAnimSequences.Num(); ++AssetIndex)
1149       Объявляет — const FAssetData& PossibleAnimSequence = CompatibleAnimSequences[AssetIndex];
1150       Если (UObject* Asset = PossibleAnimSequence.GetAsset())
1152         Объявляет — UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(Asset);
1154         Объявляет — bool SequenceModified = false;
1155         Цикл — for (int32 NotifyIndex = Sequence->Notifies.Num() - 1; NotifyIndex >= 0; --NotifyIndex)
1157           Объявляет — FAnimNotifyEvent& AnimNotify = Sequence->Notifies[NotifyIndex];
1158           Если (OldName == AnimNotify.NotifyName)
1160             Если (!SequenceModified)
1162               Вызывает Sequence->Modify()
1163               Операция — ++NumAnimationsModified
1164               Записывает в SequenceModified значение true
1166             Записывает в AnimNotify.NotifyName значение NewName
1170         Если (SequenceModified)
1172           Вызывает Sequence->MarkPackageDirty()
1178   Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
1179   Вызывает ActionDatabase.ClearAssetActions(UAnimBlueprint::StaticClass())
1180   Вызывает ActionDatabase.RefreshClassActions(UAnimBlueprint::StaticClass())
1181   Вызывает OnNotifiesChanged.Broadcast()
1184 Возвращает NumAnimationsModified
```

<a id="sym-1101081"></a>

## FEditableSkeleton::RenameSyncMarker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1187 · function

```
int32 FEditableSkeleton::RenameSyncMarker(const FName NewName,const FName OldName,bool bRenameInAnimations)
```

AST · строки 1187–1242

```
1189 Если (!Skeleton)
1191   Возвращает 0
1193 Объявляет — int32 NumAnimationsModified = 0;
1194 Объявляет — int32 Index = Skeleton->ExistingMarkerNames.IndexOfByKey(OldName);
1195 Если (Index != INDEX_NONE)
1197   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameSyncMarker", "Rename Sync Marker"));
1198   Вызывает Skeleton->Modify()
1199   Записывает в Skeleton->ExistingMarkerNames[Index] значение NewName
1201   Если (bRenameInAnimations)
1203     Объявляет — TArray<FAssetData> CompatibleAnimSequences;
1204     Вызывает GetCompatibleAnimSequences(CompatibleAnimSequences)
1206     Цикл — for (int32 AssetIndex = 0; AssetIndex < CompatibleAnimSequences.Num(); ++AssetIndex)
1208       Объявляет — const FAssetData& PossibleAnimSequence = CompatibleAnimSequences[AssetIndex];
1209       Если (UObject* Asset = PossibleAnimSequence.GetAsset())
1211         Если (UAnimSequence* Sequence = Cast<UAnimSequence>(Asset))
1213           Объявляет — bool SequenceModified = false;
1214           Цикл — for (int32 MarkerIndex = Sequence->AuthoredSyncMarkers.Num() - 1; MarkerIndex >= 0; --MarkerIndex)
1216             Объявляет — FAnimSyncMarker& AnimSyncMarker = Sequence->AuthoredSyncMarkers[MarkerIndex];
1217             Если (OldName == AnimSyncMarker.MarkerName)
1219               Если (!SequenceModified)
1221                 Вызывает Sequence->Modify()
1222                 Операция — ++NumAnimationsModified
1223                 Записывает в SequenceModified значение true
1225               Записывает в AnimSyncMarker.MarkerName значение NewName
1229           Если (SequenceModified)
1231             Вызывает Sequence->MarkPackageDirty()
1238   Вызывает OnNotifiesChanged.Broadcast()
1241 Возвращает NumAnimationsModified
```

<a id="sym-1101082"></a>

## FEditableSkeleton::BroadcastNotifyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1244 · function

```
void FEditableSkeleton::BroadcastNotifyChanged()
```

Передаёт управление OnNotifiesChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1244–1247

```
1246 Вызывает OnNotifiesChanged.Broadcast()
```

<a id="sym-1101083"></a>

## FEditableSkeleton::GetCompatibleAnimSequences

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1249 · function

```
void FEditableSkeleton::GetCompatibleAnimSequences(TArray<struct FAssetData> & OutAssets)
```

AST · строки 1249–1275

```
1251 Если (!Skeleton)
1253   Вызывает OutAssets.Empty()
1254   Завершает вызов без значения
1257 Объявляет — FString SkeletonExportName = FAssetData(Skeleton).GetExportTextName();
1260 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1262 Объявляет — TArray<FAssetData> AssetDataList;
1263 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UAnimSequenceBase::StaticClass()->GetClassPathName(), AssetDataList, true)
1265 Вызывает OutAssets.Empty(AssetDataList.Num())
1267 Цикл — for (int32 AssetIndex = 0; AssetIndex < AssetDataList.Num(); ++AssetIndex)
1269   Объявляет — const FAssetData& PossibleAnimSequence = AssetDataList[AssetIndex];
1270   Если (SkeletonExportName == PossibleAnimSequence.GetTagValueRef<FString>("Skeleton"))
1272     Вызывает OutAssets.Add(PossibleAnimSequence)
```

<a id="sym-1101084"></a>

## FEditableSkeleton::RegisterOnSkeletonHierarchyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1277 · function

```
void FEditableSkeleton::RegisterOnSkeletonHierarchyChanged(const USkeleton::FOnSkeletonHierarchyChanged & InDelegate)
```

AST · строки 1277–1284

```
1279 Если (!Skeleton)
1281   Завершает вызов без значения
1283 Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged(InDelegate)
```

<a id="sym-1101085"></a>

## FEditableSkeleton::UnregisterOnSkeletonHierarchyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1286 · function

```
void FEditableSkeleton::UnregisterOnSkeletonHierarchyChanged(FDelegateUserObject Thing)
```

AST · строки 1286–1293

```
1288 Если (!Skeleton)
1290   Завершает вызов без значения
1292 Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(Thing)
```

<a id="sym-1101086"></a>

## FEditableSkeleton::RegisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1295 · function

```
void FEditableSkeleton::RegisterOnNotifiesChanged(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

Передаёт управление OnNotifiesChanged.Add с аргументами InDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1298

```
1297 Вызывает OnNotifiesChanged.Add(InDelegate)
```

<a id="sym-1101087"></a>

## FEditableSkeleton::UnregisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1300 · function

```
void FEditableSkeleton::UnregisterOnNotifiesChanged(FDelegateUserObject Thing)
```

Передаёт управление OnNotifiesChanged.RemoveAll с аргументами Thing. Сам вызов записан как отдельная инструкция.

AST · строки 1300–1303

```
1302 Вызывает OnNotifiesChanged.RemoveAll(Thing)
```

<a id="sym-1101088"></a>

## FEditableSkeleton::SetPreviewMesh

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1305 · function

```
void FEditableSkeleton::SetPreviewMesh(class USkeletalMesh * InSkeletalMesh)
```

AST · строки 1305–1316

```
1307 Если (!Skeleton)
1309   Завершает вызов без значения
1311 Если (InSkeletalMesh != Skeleton->GetPreviewMesh())
1313   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeSkeletonPreviewMesh", "Change Skeleton Preview Mesh"));
1314   Вызывает Skeleton->SetPreviewMesh(InSkeletalMesh)
```

<a id="sym-1101089"></a>

## FEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1318 · function

```
void FEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes()
```

AST · строки 1318–1325

```
1320 Если (!Skeleton)
1322   Завершает вызов без значения
1324 Вызывает Skeleton->LoadAdditionalPreviewSkeletalMeshes()
```

<a id="sym-1101090"></a>

## FEditableSkeleton::SetAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1327 · function

```
void FEditableSkeleton::SetAdditionalPreviewSkeletalMeshes(class UDataAsset * InPreviewCollectionAsset)
```

AST · строки 1327–1338

```
1329 Если (!Skeleton)
1331   Завершает вызов без значения
1333 Если (!InPreviewCollectionAsset || InPreviewCollectionAsset->GetClass()->ImplementsInterface(UPreviewCollectionInterface::StaticClass()))
1335   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeSkeletonAdditionalMeshes", "Change Skeleton Additional Meshes"));
1336   Вызывает Skeleton->SetAdditionalPreviewSkeletalMeshes(InPreviewCollectionAsset)
```

<a id="sym-1101091"></a>

## FEditableSkeleton::RenameRetargetSource

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1340 · function

```
void FEditableSkeleton::RenameRetargetSource(const FName InOldName,const FName InNewName)
```

AST · строки 1340–1415

```
1342 Если (!Skeleton)
1344   Завершает вызов без значения
1346 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RetargetSourceWindow_Rename", "Rename Retarget Source"));
1348 Объявляет — FReferencePose* Pose = Skeleton->AnimRetargetSources.Find(InOldName);
1349 Если (Pose)
1351   Объявляет — FReferencePose NewPose = *Pose;
1352   Записывает в NewPose.PoseName значение InNewName
1354   Вызывает Skeleton->Modify()
1356   Вызывает Skeleton->AnimRetargetSources.Remove(InOldName)
1357   Вызывает Skeleton->AnimRetargetSources.Add(InNewName, NewPose)
1360   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1362   Объявляет — TArray<FAssetData> AssetList;
1363   Объявляет — TMultiMap<FName, FString> TagsAndValues;
1364   Вызывает TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UAnimSequence, RetargetSource), InOldName.ToString())
1365   Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagsAndValues, AssetList)
1368   Объявляет — const FString SkeletonName = FAssetData(Skeleton).GetExportTextName();
1369   Вызывает AssetList.RemoveAll([&SkeletonName](const FAssetData& InAssetData) { FString AssetSkeletonName = InAssetData.GetTagValueRef<FString>(TEXT("Skeleton")); return AssetSkeletonName != SkeletonName; })
1376   Если (AssetList.Num() > 0)
1378     Объявляет — FString ListOfAssets;
1380     Цикл — for (auto Iter = AssetList.CreateConstIterator(); Iter; ++Iter)
1382       Обновляет ListOfAssets операцией += с Iter->AssetName.ToString()
1383       Обновляет ListOfAssets операцией += с TEXT("\n")
1388     Объявляет — FString Message = NSLOCTEXT("RetargetSourceEditor", "RetargetSourceRename_FixUpAnimation_Message", "Would you like to fix up the following animation(s)? You'll have to save all the assets in the list.").ToString();
1389     Обновляет Message операцией += с TEXT("\n")
1390     Обновляет Message операцией += с ListOfAssets
1392     Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(Message));
1394     Если (Result == EAppReturnType::Yes)
1397       Объявляет — TArray<UObject*> ObjectsToUpdate;
1398       Цикл — for (auto Iter = AssetList.CreateConstIterator(); Iter; ++Iter)
1400         Объявляет — UAnimSequence * AnimSequence = Cast<UAnimSequence>(Iter->GetAsset());
1401         Если (AnimSequence)
1403           Вызывает ObjectsToUpdate.Add(AnimSequence)
1405           Вызывает AnimSequence->Modify()
1407           Записывает в AnimSequence->RetargetSource значение InNewName
1413   Вызывает Skeleton->CallbackRetargetSourceChanged()
```

<a id="sym-1101092"></a>

## FEditableSkeleton::RenameRetargetSource::__anon554c75f00402

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1370 · function

```
FEditableSkeleton::RenameRetargetSource::__anon554c75f00402(const FAssetData& InAssetData)
```

Лямбда AST · строки 1370–1373

```
1369 Захват лямбды — [&SkeletonName]
1371 Объявляет — FString AssetSkeletonName = InAssetData.GetTagValueRef<FString>(TEXT("Skeleton"));
1372 Возвращает AssetSkeletonName != SkeletonName
```

<a id="sym-1101093"></a>

## FEditableSkeleton::AddRetargetSource

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1417 · function

```
void FEditableSkeleton::AddRetargetSource(const FName & InName,USkeletalMesh * InReferenceMesh)
```

AST · строки 1417–1457

```
1419 Если (!Skeleton)
1421   Завершает вызов без значения
1424 Объявляет — int32 IntSuffix = 1;
1425 Объявляет — FReferencePose * ExistingPose = NULL;
1426 Объявляет — FString NewSourceName = TEXT("");
1427 Тело цикла — do
1429   Если (IntSuffix <= 1)
1431     Записывает в NewSourceName значение FString::Printf(TEXT("%s"), *InName.ToString())
1433   Иначе
1435     Записывает в NewSourceName значение FString::Printf(TEXT("%s%d"), *InName.ToString(), IntSuffix)
1438   Записывает в ExistingPose значение Skeleton->AnimRetargetSources.Find(FName(*NewSourceName))
1439   Операция — IntSuffix++
1427 Условие продолжения — (ExistingPose != NULL)
1445 Объявляет — FReferencePose RefPose;
1446 Записывает в RefPose.PoseName значение FName(*NewSourceName)
1447 Записывает в RefPose.SourceReferenceMesh значение InReferenceMesh
1449 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RetargetSourceWindow_Add", "Add New Retarget Source"));
1450 Вызывает Skeleton->Modify()
1452 Вызывает Skeleton->AnimRetargetSources.Add(*NewSourceName, RefPose)
1454 Вызывает Skeleton->UpdateRetargetSource(*NewSourceName)
1456 Вызывает Skeleton->CallbackRetargetSourceChanged()
```

<a id="sym-1101094"></a>

## FEditableSkeleton::DeleteRetargetSources

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1460 · function

```
void FEditableSkeleton::DeleteRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

AST · строки 1460–1545

```
1462 Если (!Skeleton)
1464   Завершает вызов без значения
1466 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1468 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RetargetSourceWindow_Delete", "Delete Retarget Source"));
1469 Перебор — for (const FName& SourceName : InRetargetSourceNames)
1471   Объявляет — const FReferencePose* PoseFound = Skeleton->AnimRetargetSources.Find(SourceName);
1472   Если (PoseFound)
1475     Объявляет — TArray<FAssetData> AssetList;
1476     Объявляет — TMultiMap<FName, FString> TagsAndValues;
1477     Вызывает TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UAnimSequence, RetargetSource), PoseFound->PoseName.ToString())
1478     Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagsAndValues, AssetList)
1481     Объявляет — const FString SkeletonName = FAssetData(Skeleton).GetExportTextName();
1482     Вызывает AssetList.RemoveAll([&SkeletonName](const FAssetData& InAssetData) { FString AssetSkeletonName = InAssetData.GetTagValueRef<FString>(TEXT("Skeleton")); return AssetSkeletonName != SkeletonName; })
1489     Если (AssetList.Num() > 0)
1491       Объявляет — FString ListOfAssets;
1493       Цикл — for (auto Iter = AssetList.CreateConstIterator(); Iter; ++Iter)
1495         Обновляет ListOfAssets операцией += с Iter->AssetName.ToString()
1496         Обновляет ListOfAssets операцией += с TEXT("\n")
1500       Объявляет — FString Message = NSLOCTEXT("RetargetSourceEditor", "RetargetSourceDeleteMessage", "Following animation(s) is(are) referencing this pose. Are you sure if you'd like to delete this pose?").ToString();
1501       Обновляет Message операцией += с TEXT("\n\n")
1502       Обновляет Message операцией += с ListOfAssets
1504       Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(Message));
1506       Если (Result == EAppReturnType::No)
1508         Переходит к следующей итерации — continue;
1512       Записывает в Message значение NSLOCTEXT("RetargetSourceEditor", "RetargetSourceDelete_FixUpAnimation_Message", "Would you like to fix up the following animation(s)? You'll have to save all the assets in the list.").ToString()
1513       Обновляет Message операцией += с TEXT("\n")
1514       Обновляет Message операцией += с ListOfAssets
1516       Записывает в Result значение FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(Message))
1518       Если (Result == EAppReturnType::No)
1520         Переходит к следующей итерации — continue;
1524       Объявляет — TArray<UObject *> ObjectsToUpdate;
1525       Цикл — for (auto Iter = AssetList.CreateConstIterator(); Iter; ++Iter)
1527         Объявляет — UAnimSequence * AnimSequence = Cast<UAnimSequence>(Iter->GetAsset());
1528         Если (AnimSequence)
1530           Вызывает ObjectsToUpdate.Add(AnimSequence)
1532           Вызывает AnimSequence->Modify()
1534           Записывает в AnimSequence->RetargetSource значение NAME_None
1539     Вызывает Skeleton->Modify()
1541     Вызывает Skeleton->AnimRetargetSources.Remove(SourceName)
1542     Вызывает Skeleton->CallbackRetargetSourceChanged()
```

<a id="sym-1101095"></a>

## FEditableSkeleton::DeleteRetargetSources::__anon554c75f00502

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1483 · function

```
FEditableSkeleton::DeleteRetargetSources::__anon554c75f00502(const FAssetData& InAssetData)
```

Лямбда AST · строки 1483–1486

```
1482 Захват лямбды — [&SkeletonName]
1484 Объявляет — FString AssetSkeletonName = InAssetData.GetTagValueRef<FString>(TEXT("Skeleton"));
1485 Возвращает AssetSkeletonName != SkeletonName
```

<a id="sym-1101096"></a>

## FEditableSkeleton::RefreshRetargetSources

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1547 · function

```
void FEditableSkeleton::RefreshRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

AST · строки 1547–1573

```
1549 Если (!Skeleton)
1551   Завершает вызов без значения
1553 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RetargetSourceWindow_Refresh", "Refresh Retarget Source"));
1554 Перебор — for (const FName& RetargetSourceName : InRetargetSourceNames)
1556   Вызывает Skeleton->Modify()
1559   Вызывает Skeleton->UpdateRetargetSource(RetargetSourceName)
1562   Объявляет — FFormatNamedArguments Args;
1563   Вызывает Args.Add(TEXT("RetargetSourceName"), FText::FromString(RetargetSourceName.ToString()))
1564   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("RetargetSourceWindow_RefreshPose", "Retarget Source {RetargetSourceName} is refreshed"), Args));
1565   Записывает в Info.ExpireDuration значение 5.0f
1566   Записывает в Info.bUseLargeFont значение false
1567   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1568   Если (Notification.IsValid())
1570     Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
```

<a id="sym-1101097"></a>

## FEditableSkeleton::AddCompatibleSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1575 · function

```
void FEditableSkeleton::AddCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

AST · строки 1575–1589

```
1577 Если (!Skeleton)
1579   Завершает вызов без значения
1581 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddedCompatibleSkeletons", "Add Compatible Skeleton"));
1582 Вызывает Skeleton->Modify()
1584 Вызывает Skeleton->AddCompatibleSkeleton(InCompatibleSkeleton)
1587 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
1588 Вызывает PersonaModule.BroadcastAssetFamilyChange()
```

<a id="sym-1101098"></a>

## FEditableSkeleton::RemoveCompatibleSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1591 · function

```
void FEditableSkeleton::RemoveCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

AST · строки 1591–1605

```
1593 Если (!Skeleton)
1595   Завершает вызов без значения
1597 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveCompatibleSkeletons", "Remove Compatible Skeleton"));
1598 Вызывает Skeleton->Modify()
1600 Вызывает Skeleton->RemoveCompatibleSkeleton(InCompatibleSkeleton)
1603 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
1604 Вызывает PersonaModule.BroadcastAssetFamilyChange()
```

<a id="sym-1101099"></a>

## FEditableSkeleton::RemoveUnusedBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1607 · function

```
void FEditableSkeleton::RemoveUnusedBones()
```

AST · строки 1607–1633

```
1609 Если (!Skeleton)
1611   Завершает вызов без значения
1613 Объявляет — TArray<FName> SkeletonBones;
1614 Вызывает FindUnusedBones(SkeletonBones)
1616 Если (SkeletonBones.Num() > 0)
1618   Объявляет — const FText RemoveBoneMessage = FText::Format(LOCTEXT("RemoveBoneWarning", "Continuing will remove the following bones from the skeleton '{0}'. These bones are not being used by any of the SkeletalMeshes assigned to this skeleton.\n\nOnce the bones have been removed, all loaded animations for this skeleton will be recompressed (any that aren't loaded will be recompressed the next time they are loaded)."), FText::FromString(Skeleton->GetName()));
1621   Если (SSkeletonBoneRemoval::ShowModal(SkeletonBones, RemoveBoneMessage))
1624     Вызывает Skeleton->RemoveBonesFromSkeleton(SkeletonBones, true)
1627 Иначе
1629   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoBonesToRemove", "No unused bones were found."))
1632 Вызывает OnTreeRefresh.Broadcast()
```

<a id="sym-1101100"></a>

## FEditableSkeleton::FindUnusedBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1635 · function

```
void FEditableSkeleton::FindUnusedBones(TArray<FName> & OutSkeletonBones,bool bSilent)
```

AST · строки 1635–1735

```
1637 Если (!Skeleton)
1639   Вызывает OutSkeletonBones.Empty()
1640   Завершает вызов без значения
1643 Если (!bSilent)
1645   Объявляет — FARFilter Filter;
1646   Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1648   Объявляет — FString SkeletonString = FAssetData(Skeleton).GetExportTextName();
1649   Вызывает Filter.TagsAndValues.Add(USkeletalMesh::GetSkeletonMemberName(), SkeletonString)
1651   Объявляет — TArray<FAssetData> SkeletalMeshes;
1652   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1653   Вызывает AssetRegistryModule.Get().GetAssets(Filter, SkeletalMeshes)
1655   Объявляет — FText TimeTakenMessage = FText::Format(LOCTEXT("TimeTakenWarning", "In order to verify bone use, all Skeletal Meshes that use this skeleton will be loaded.  This may take some time.\n\nProceed?\n\nNumber of Meshes: {0}"), FText::AsNumber(SkeletalMeshes.Num()));
1657   Если (FMessageDialog::Open(EAppMsgType::YesNo, TimeTakenMessage) != EAppReturnType::Yes)
1659     Завершает вызов без значения
1663 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
1665 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
1667   Вызывает OutSkeletonBones.Add(RefSkeleton.GetBoneName(BoneIndex))
1670 Объявляет — FARFilter Filter;
1671 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
1673 Объявляет — FString SkeletonString = FAssetData(Skeleton).GetExportTextName();
1674 Вызывает Filter.TagsAndValues.Add(USkeletalMesh::GetSkeletonMemberName(), SkeletonString)
1676 Объявляет — TArray<FAssetData> SkeletalMeshes;
1677 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1678 Вызывает AssetRegistryModule.Get().GetAssets(Filter, SkeletalMeshes)
1680 Объявляет — const FText StatusUpdate = FText::Format(LOCTEXT("RemoveUnusedBones_ProcessingAssetsFor", "Processing Skeletal Meshes for {0}"), FText::FromString(Skeleton->GetName()));
1681 Вызывает GWarn->BeginSlowTask(StatusUpdate, true)
1684 Перебор — for (const FVirtualBone& VB : Skeleton->GetVirtualBones())
1686   Вызывает OutSkeletonBones.Remove(VB.SourceBoneName)
1687   Вызывает OutSkeletonBones.Remove(VB.TargetBoneName)
1688   Если (OutSkeletonBones.Num() == 0)
1690     Выходит из ближайшего цикла или switch — break;
1694 Если (OutSkeletonBones.Num() != 0)
1697   Цикл — for (int32 MeshIdx = 0; MeshIdx < SkeletalMeshes.Num(); ++MeshIdx)
1699     Вызывает GWarn->StatusUpdate(MeshIdx, SkeletalMeshes.Num(), StatusUpdate)
1701     Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(SkeletalMeshes[MeshIdx].GetAsset());
1702     Объявляет — const FReferenceSkeleton& MeshRefSkeleton = Mesh->GetRefSkeleton();
1704     Цикл — for (int32 BoneIndex = 0; BoneIndex < MeshRefSkeleton.GetRawBoneNum(); ++BoneIndex)
1706       Вызывает OutSkeletonBones.Remove(MeshRefSkeleton.GetBoneName(BoneIndex))
1707       Если (OutSkeletonBones.Num() == 0)
1709         Выходит из ближайшего цикла или switch — break;
1712     Если (OutSkeletonBones.Num() == 0)
1714       Выходит из ближайшего цикла или switch — break;
1719 Вызывает GWarn->EndSlowTask()
1722 Цикл — for (int32 BoneIndex = RefSkeleton.GetRawBoneNum() - 1; BoneIndex >= 0; --BoneIndex)
1724   Объявляет — FName CurrBoneName = RefSkeleton.GetBoneName(BoneIndex);
1725   Если (!OutSkeletonBones.Contains(CurrBoneName))
1728     Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
1729     Если (ParentIndex != INDEX_NONE)
1731       Вызывает OutSkeletonBones.Remove(RefSkeleton.GetBoneName(ParentIndex))
```

<a id="sym-1101101"></a>

## FEditableSkeleton::UpdateSkeletonReferencePose

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1737 · function

```
void FEditableSkeleton::UpdateSkeletonReferencePose(USkeletalMesh * InSkeletalMesh)
```

AST · строки 1737–1744

```
1739 Если (!Skeleton)
1741   Завершает вызов без значения
1743 Вызывает Skeleton->UpdateReferencePoseFromMesh(InSkeletalMesh)
```

<a id="sym-1101102"></a>

## FEditableSkeleton::RegisterSlotNode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1746 · function

```
void FEditableSkeleton::RegisterSlotNode(const FName & InSlotName)
```

AST · строки 1746–1762

```
1748 Если (!Skeleton)
1750   Завершает вызов без значения
1752 Если (!Skeleton->ContainsSlotName(InSlotName))
1754   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RegisterSlotNode", "Register Slot Node"));
1755   Вызывает Skeleton->Modify()
1757   Если (Skeleton->RegisterSlotNode(InSlotName))
1759     Вызывает OnSlotsChanged.Broadcast()
```

<a id="sym-1101103"></a>

## FEditableSkeleton::AddSlotGroupName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1764 · function

```
bool FEditableSkeleton::AddSlotGroupName(const FName & InSlotName)
```

AST · строки 1764–1775

```
1766 Если (!Skeleton)
1768   Возвращает false
1770 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSlotGroupName", "Add Slot Group Name"));
1771 Вызывает Skeleton->Modify()
1772 Объявляет — bool bResult = Skeleton->AddSlotGroupName(InSlotName);
1773 Вызывает OnSlotsChanged.Broadcast()
1774 Возвращает bResult
```

<a id="sym-1101104"></a>

## FEditableSkeleton::SetSlotGroupName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1777 · function

```
void FEditableSkeleton::SetSlotGroupName(const FName & InSlotName,const FName & InGroupName)
```

AST · строки 1777–1788

```
1779 Если (!Skeleton)
1781   Завершает вызов без значения
1783 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSlotGroupName", "Set Slot Group Name"));
1784 Вызывает Skeleton->Modify()
1785 Вызывает Skeleton->SetSlotGroupName(InSlotName, InGroupName)
1787 Вызывает OnSlotsChanged.Broadcast()
```

<a id="sym-1101105"></a>

## FEditableSkeleton::DeleteSlotName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1790 · function

```
void FEditableSkeleton::DeleteSlotName(const FName & InSlotName)
```

AST · строки 1790–1801

```
1792 Если (!Skeleton)
1794   Завершает вызов без значения
1796 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSlotName", "Delete Slot Name"));
1797 Вызывает Skeleton->Modify()
1798 Вызывает Skeleton->RemoveSlotName(InSlotName)
1800 Вызывает OnSlotsChanged.Broadcast()
```

<a id="sym-1101106"></a>

## FEditableSkeleton::DeleteSlotGroup

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1803 · function

```
void FEditableSkeleton::DeleteSlotGroup(const FName & InGroupName)
```

AST · строки 1803–1814

```
1805 Если (!Skeleton)
1807   Завершает вызов без значения
1809 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSlotGroup", "Delete Slot Group"));
1810 Вызывает Skeleton->Modify()
1811 Вызывает Skeleton->RemoveSlotGroup(InGroupName)
1813 Вызывает OnSlotsChanged.Broadcast()
```

<a id="sym-1101107"></a>

## FEditableSkeleton::RenameSlotName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1816 · function

```
void FEditableSkeleton::RenameSlotName(const FName InOldSlotName,const FName InNewSlotName)
```

AST · строки 1816–1827

```
1818 Если (!Skeleton)
1820   Завершает вызов без значения
1822 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameSlotName", "Rename Slot Name"));
1823 Вызывает Skeleton->Modify()
1824 Вызывает Skeleton->RenameSlotName(InOldSlotName, InNewSlotName)
1826 Вызывает OnSlotsChanged.Broadcast()
```

<a id="sym-1101108"></a>

## FEditableSkeleton::RegisterOnSlotsChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1830 · function

```
FDelegateHandle FEditableSkeleton::RegisterOnSlotsChanged(const FSimpleMulticastDelegate::FDelegate & InOnSlotsChanged)
```

Возвращает результат OnSlotsChanged.Add с аргументами InOnSlotsChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1830–1833

```
1832 Возвращает OnSlotsChanged.Add(InOnSlotsChanged)
```

<a id="sym-1101109"></a>

## FEditableSkeleton::UnregisterOnSlotsChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.cpp, строка 1835 · function

```
void FEditableSkeleton::UnregisterOnSlotsChanged(FDelegateHandle InHandle)
```

Передаёт управление OnSlotsChanged.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1835–1838

```
1837 Вызывает OnSlotsChanged.Remove(InHandle)
```

<a id="sym-1101110"></a>

## FEditableSkeleton::FEditableSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 28 · prototype

```
FEditableSkeleton::FEditableSkeleton(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101031)

<a id="sym-1101111"></a>

## FEditableSkeleton::GetSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 31 · prototype

```
const USkeleton & FEditableSkeleton::GetSkeleton() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101032)

Комментарий исходника

```
IEditableSkeleton interface
```

<a id="sym-1101112"></a>

## FEditableSkeleton::IsSkeletonValid

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 32 · prototype

```
bool FEditableSkeleton::IsSkeletonValid() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101033)

<a id="sym-1101113"></a>

## FEditableSkeleton::GetBlendProfiles

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 33 · prototype

```
const TArray<class UBlendProfile * > & FEditableSkeleton::GetBlendProfiles() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101034)

<a id="sym-1101114"></a>

## FEditableSkeleton::GetBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 34 · prototype

```
class:UBlendProfile * FEditableSkeleton::GetBlendProfile(const FName & InBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101035)

<a id="sym-1101115"></a>

## FEditableSkeleton::CreateNewBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 35 · prototype

```
class:UBlendProfile * FEditableSkeleton::CreateNewBlendProfile(const FName & InBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101036)

<a id="sym-1101116"></a>

## FEditableSkeleton::RemoveBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 36 · prototype

```
void FEditableSkeleton::RemoveBlendProfile(UBlendProfile * InBlendProfile)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101037)

<a id="sym-1101117"></a>

## FEditableSkeleton::RenameBlendProfile

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 37 · prototype

```
UBlendProfile * FEditableSkeleton::RenameBlendProfile(const FName & InBlendProfileName,const FName & InNewBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101038)

<a id="sym-1101118"></a>

## FEditableSkeleton::SetBlendProfileScale

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 38 · prototype

```
void FEditableSkeleton::SetBlendProfileScale(const FName & InBlendProfileName,const FName & InBoneName,float InNewScale,bool bInRecurse)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101039)

<a id="sym-1101119"></a>

## FEditableSkeleton::SetBlendProfileMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 39 · prototype

```
void FEditableSkeleton::SetBlendProfileMode(FName InBlendProfileName,EBlendProfileMode ProfileMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101040)

<a id="sym-1101120"></a>

## FEditableSkeleton::DuplicateSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 40 · prototype

```
USkeletalMeshSocket * FEditableSkeleton::DuplicateSocket(const FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101061)

<a id="sym-1101121"></a>

## FEditableSkeleton::ValidatePreviewAttachedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 41 · prototype

```
int32 FEditableSkeleton::ValidatePreviewAttachedObjects()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101062)

<a id="sym-1101122"></a>

## FEditableSkeleton::DeleteAnimNotifies

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 42 · prototype

```
int32 FEditableSkeleton::DeleteAnimNotifies(const TArray<FName> & InSelectedNotifyNames,bool bDeleteFromAnimations=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101076)

<a id="sym-1101123"></a>

## FEditableSkeleton::DeleteSyncMarkers

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 43 · prototype

```
int32 FEditableSkeleton::DeleteSyncMarkers(const TArray<FName> & ISyncMarkerNames,bool bDeleteFromAnimations=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101077)

<a id="sym-1101124"></a>

## FEditableSkeleton::AddNotify

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 44 · prototype

```
void FEditableSkeleton::AddNotify(FName NewName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101078)

<a id="sym-1101125"></a>

## FEditableSkeleton::AddSyncMarker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 45 · prototype

```
void FEditableSkeleton::AddSyncMarker(FName NewName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101079)

<a id="sym-1101126"></a>

## FEditableSkeleton::RenameNotify

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 46 · prototype

```
int32 FEditableSkeleton::RenameNotify(const FName NewName,const FName OldName,bool bRenameInAnimations=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101080)

<a id="sym-1101127"></a>

## FEditableSkeleton::RenameSyncMarker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 47 · prototype

```
int32 FEditableSkeleton::RenameSyncMarker(const FName NewName,const FName OldName,bool bRenameInAnimations=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101081)

<a id="sym-1101128"></a>

## FEditableSkeleton::BroadcastNotifyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 48 · prototype

```
void FEditableSkeleton::BroadcastNotifyChanged()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101082)

<a id="sym-1101129"></a>

## FEditableSkeleton::GetCompatibleAnimSequences

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 49 · prototype

```
void FEditableSkeleton::GetCompatibleAnimSequences(TArray<struct FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101083)

<a id="sym-1101130"></a>

## FEditableSkeleton::RenameSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 50 · prototype

```
void FEditableSkeleton::RenameSocket(const FName OldSocketName,const FName NewSocketName,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101049)

<a id="sym-1101131"></a>

## FEditableSkeleton::SetSocketParent

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 51 · prototype

```
void FEditableSkeleton::SetSocketParent(const FName & SocketName,const FName & NewParentName,USkeletalMesh * InSkeletalMesh,bool bKeepAbsoluteLocation)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101050)

<a id="sym-1101132"></a>

## FEditableSkeleton::DoesSocketAlreadyExist

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 52 · prototype

```
bool FEditableSkeleton::DoesSocketAlreadyExist(const class USkeletalMeshSocket * InSocket,const FText & InSocketName,ESocketParentType SocketParentType,USkeletalMesh * InSkeletalMesh) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101045)

<a id="sym-1101133"></a>

## FEditableSkeleton::DoesVirtualBoneAlreadyExist

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 53 · prototype

```
bool FEditableSkeleton::DoesVirtualBoneAlreadyExist(const FString & InVBName) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101069)

<a id="sym-1101134"></a>

## FEditableSkeleton::RenameVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 54 · prototype

```
void FEditableSkeleton::RenameVirtualBone(const FName OriginalName,const FName InVBName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101070)

<a id="sym-1101135"></a>

## FEditableSkeleton::SetPreviewMesh

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 55 · prototype

```
void FEditableSkeleton::SetPreviewMesh(class USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101088)

<a id="sym-1101136"></a>

## FEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 56 · prototype

```
void FEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101089)

<a id="sym-1101137"></a>

## FEditableSkeleton::SetAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 57 · prototype

```
void FEditableSkeleton::SetAdditionalPreviewSkeletalMeshes(class UDataAsset * InPreviewCollectionAsset)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101090)

<a id="sym-1101138"></a>

## FEditableSkeleton::RenameRetargetSource

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 58 · prototype

```
void FEditableSkeleton::RenameRetargetSource(const FName InOldName,const FName InNewName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101091)

<a id="sym-1101139"></a>

## FEditableSkeleton::AddRetargetSource

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 59 · prototype

```
void FEditableSkeleton::AddRetargetSource(const FName & InName,USkeletalMesh * InReferenceMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101093)

<a id="sym-1101140"></a>

## FEditableSkeleton::DeleteRetargetSources

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 60 · prototype

```
void FEditableSkeleton::DeleteRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101094)

<a id="sym-1101141"></a>

## FEditableSkeleton::RefreshRetargetSources

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 61 · prototype

```
void FEditableSkeleton::RefreshRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101096)

<a id="sym-1101142"></a>

## FEditableSkeleton::AddCompatibleSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 62 · prototype

```
void FEditableSkeleton::AddCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101097)

<a id="sym-1101143"></a>

## FEditableSkeleton::RemoveCompatibleSkeleton

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 63 · prototype

```
void FEditableSkeleton::RemoveCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101098)

<a id="sym-1101144"></a>

## FEditableSkeleton::RemoveUnusedBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 64 · prototype

```
void FEditableSkeleton::RemoveUnusedBones()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101099)

<a id="sym-1101145"></a>

## FEditableSkeleton::FindUnusedBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 65 · prototype

```
void FEditableSkeleton::FindUnusedBones(TArray<FName> & OutUnusedBones,bool bSilent=false)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101100)

<a id="sym-1101146"></a>

## FEditableSkeleton::UpdateSkeletonReferencePose

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 66 · prototype

```
void FEditableSkeleton::UpdateSkeletonReferencePose(USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101101)

<a id="sym-1101147"></a>

## FEditableSkeleton::RegisterSlotNode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 67 · prototype

```
void FEditableSkeleton::RegisterSlotNode(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101102)

<a id="sym-1101148"></a>

## FEditableSkeleton::AddSlotGroupName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 68 · prototype

```
bool FEditableSkeleton::AddSlotGroupName(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101103)

<a id="sym-1101149"></a>

## FEditableSkeleton::SetSlotGroupName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 69 · prototype

```
void FEditableSkeleton::SetSlotGroupName(const FName & InSlotName,const FName & InGroupName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101104)

<a id="sym-1101150"></a>

## FEditableSkeleton::DeleteSlotName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 70 · prototype

```
void FEditableSkeleton::DeleteSlotName(const FName & InSlotName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101105)

<a id="sym-1101151"></a>

## FEditableSkeleton::DeleteSlotGroup

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 71 · prototype

```
void FEditableSkeleton::DeleteSlotGroup(const FName & InGroupName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101106)

<a id="sym-1101152"></a>

## FEditableSkeleton::RenameSlotName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 72 · prototype

```
void FEditableSkeleton::RenameSlotName(const FName InOldSlotName,const FName InNewSlotName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101107)

<a id="sym-1101153"></a>

## FEditableSkeleton::RegisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 73 · prototype

```
void FEditableSkeleton::RegisterOnNotifiesChanged(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101086)

<a id="sym-1101154"></a>

## FEditableSkeleton::UnregisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 74 · prototype

```
void FEditableSkeleton::UnregisterOnNotifiesChanged(FDelegateUserObject Thing)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101087)

<a id="sym-1101155"></a>

## FEditableSkeleton::RegisterOnSlotsChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 75 · prototype

```
FDelegateHandle FEditableSkeleton::RegisterOnSlotsChanged(const FSimpleMulticastDelegate::FDelegate & InOnSlotsChanged)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101108)

<a id="sym-1101156"></a>

## FEditableSkeleton::UnregisterOnSlotsChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 76 · prototype

```
void FEditableSkeleton::UnregisterOnSlotsChanged(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101109)

<a id="sym-1101157"></a>

## FEditableSkeleton::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 77 · prototype

```
void FEditableSkeleton::SetBoneTranslationRetargetingMode(FName InBoneName,EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101042)

<a id="sym-1101158"></a>

## FEditableSkeleton::GetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 78 · prototype

```
EBoneTranslationRetargetingMode::Type FEditableSkeleton::GetBoneTranslationRetargetingMode(FName InBoneName) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101043)

<a id="sym-1101159"></a>

## FEditableSkeleton::RefreshBoneTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 79 · prototype

```
void FEditableSkeleton::RefreshBoneTree()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101044)

<a id="sym-1101160"></a>

## FEditableSkeleton::AddSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 80 · prototype

```
USkeletalMeshSocket * FEditableSkeleton::AddSocket(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101053)

<a id="sym-1101161"></a>

## FEditableSkeleton::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 83 · prototype

```
void FEditableSkeleton::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101041)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1101162"></a>

## FEditableSkeleton::GetReferencerName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 84 · function

```
FString FEditableSkeleton::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditableSkeleton". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT("FEditableSkeleton")
```

<a id="sym-1101163"></a>

## FEditableSkeleton::GenerateUniqueSocketName

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 90 · prototype

```
FName FEditableSkeleton::GenerateUniqueSocketName(FName InName,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101047)

Комментарий исходника

```
Generates a unique socket name from the input name, by changing the FName's number
```

<a id="sym-1101164"></a>

## FEditableSkeleton::HandlePasteSockets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 93 · prototype

```
void FEditableSkeleton::HandlePasteSockets(const FName & InBoneName,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101051)

Комментарий исходника

```
Handle the user pasting sockets
```

<a id="sym-1101165"></a>

## FEditableSkeleton::HandleAddSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 96 · prototype

```
USkeletalMeshSocket * FEditableSkeleton::HandleAddSocket(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101054)

Комментарий исходника

```
Handles adding a socket to the specified bone (i.e. skeleton, not mesh)
```

<a id="sym-1101166"></a>

## FEditableSkeleton::HandleAddVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 99 · prototype

```
bool FEditableSkeleton::HandleAddVirtualBone(const FName SourceBoneName,const FName TargetBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101055)

Комментарий исходника

```
Handle adding a new virtual bone to the skeleton
```

<a id="sym-1101167"></a>

## FEditableSkeleton::HandleAddVirtualBone

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 102 · prototype

```
bool FEditableSkeleton::HandleAddVirtualBone(const FName SourceBoneName,const FName TargetBoneName,FName & NewVirtualBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101056)

Комментарий исходника

```
Handle adding a new virtual bone to the skeleton
```

<a id="sym-1101168"></a>

## FEditableSkeleton::HandleCustomizeSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 105 · prototype

```
void FEditableSkeleton::HandleCustomizeSocket(USkeletalMeshSocket * InSocketToCustomize,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101057)

Комментарий исходника

```
Function to customize a socket - this essentially copies a socket from the skeleton to the mesh
```

<a id="sym-1101169"></a>

## FEditableSkeleton::HandlePromoteSocket

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 108 · prototype

```
void FEditableSkeleton::HandlePromoteSocket(USkeletalMeshSocket * InSocketToPromote)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101058)

Комментарий исходника

```
Function to promote a socket - this essentially copies a socket from the mesh to the skeleton
```

<a id="sym-1101170"></a>

## FEditableSkeleton::HandleRemoveAllAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 111 · prototype

```
void FEditableSkeleton::HandleRemoveAllAssets(TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101059)

Комментарий исходника

```
Handle removing all attached assets, optionally keeping a preview scene in sync
```

<a id="sym-1101171"></a>

## FEditableSkeleton::HandleAttachAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 114 · prototype

```
void FEditableSkeleton::HandleAttachAssets(const TArray<UObject * > & InObjects,const FName & InAttachToName,bool bAttachToMesh,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101064)

Комментарий исходника

```
Handle attaching assets to the skeleton or mesh, optionally keeping a preview scene in sync
```

<a id="sym-1101172"></a>

## FEditableSkeleton::HandleDeleteAttachedAssets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 117 · prototype

```
void FEditableSkeleton::HandleDeleteAttachedAssets(const TArray<FPreviewAttachedObjectPair> & InAttachedObjects,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101066)

Комментарий исходника

```
Handle deleting attached assets, optionally keeping a preview scene in sync
```

<a id="sym-1101173"></a>

## FEditableSkeleton::HandleDeleteSockets

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 120 · prototype

```
void FEditableSkeleton::HandleDeleteSockets(const TArray<FSelectedSocketInfo> & InSocketInfo,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101067)

Комментарий исходника

```
Handle deleting sockets, optionally keeping a preview scene in sync
```

<a id="sym-1101174"></a>

## FEditableSkeleton::HandleDeleteVirtualBones

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 123 · prototype

```
void FEditableSkeleton::HandleDeleteVirtualBones(const TArray<FName> & InVirtualBoneInfo,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101068)

Комментарий исходника

```
Handle deleting virtual bones, optionally keeping a preview scene in sync
```

<a id="sym-1101175"></a>

## FEditableSkeleton::SetBoneTranslationRetargetingModeRecursive

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 126 · prototype

```
void FEditableSkeleton::SetBoneTranslationRetargetingModeRecursive(const TArray<FName> & InBoneNames,EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101065)

Комментарий исходника

```
Set Bone Translation Retargeting Mode for the passed-in bones and their children.
```

<a id="sym-1101176"></a>

## FEditableSkeleton::RecursiveSetBlendProfileScales

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 129 · prototype

```
void FEditableSkeleton::RecursiveSetBlendProfileScales(const FName & InBlendProfileName,const TArray<FName> & InBoneNames,float InScaleToSet)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101071)

Комментарий исходника

```
Sets the blend scale for the selected bones and all of their children
```

<a id="sym-1101177"></a>

## FEditableSkeleton::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 132 · prototype

```
TSharedRef<class ISkeletonTree> FEditableSkeleton::CreateSkeletonTree(const struct FSkeletonTreeArgs & InSkeletonTreeArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101072)

Комментарий исходника

```
Create a new skeleton tree to edit this editable skeleton
```

<a id="sym-1101178"></a>

## FEditableSkeleton::CreateBlendProfilePicker

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 135 · prototype

```
TSharedRef<class SWidget> FEditableSkeleton::CreateBlendProfilePicker(const struct FBlendProfilePickerArgs & InArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101074)

Комментарий исходника

```
Create a new blend profile picker to edit this editable skeleton's blend profiles
```

<a id="sym-1101179"></a>

## FEditableSkeleton::IsEdited

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 138 · function

```
bool FEditableSkeleton::IsEdited() const
```

AST · строки 138–138

```
138 Возвращает SkeletonTrees.Num() > 0 || BlendProfilePickers.Num() > 0
```

<a id="sym-1101180"></a>

## FEditableSkeleton::RegisterOnSkeletonHierarchyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 141 · prototype

```
void FEditableSkeleton::RegisterOnSkeletonHierarchyChanged(const USkeleton::FOnSkeletonHierarchyChanged & InDelegate)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101084)

Комментарий исходника

```
Register for skeleton changes
```

<a id="sym-1101181"></a>

## FEditableSkeleton::UnregisterOnSkeletonHierarchyChanged

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 144 · prototype

```
void FEditableSkeleton::UnregisterOnSkeletonHierarchyChanged(FDelegateUserObject Thing)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101085)

Комментарий исходника

```
Unregister for skeleton changes
```

<a id="sym-1101182"></a>

## FEditableSkeleton::RecreateBoneTree

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 147 · prototype

```
void FEditableSkeleton::RecreateBoneTree(USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101063)

Комментарий исходника

```
Wrap USkeleton::RecreateBoneTree
```

<a id="sym-1101183"></a>

## FEditableSkeleton::DeleteAttachedObjects

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 151 · prototype

```
void FEditableSkeleton::DeleteAttachedObjects(FPreviewAssetAttachContainer & AttachedAssets,TSharedPtr<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101060)

Комментарий исходника

```
Helper function for deleting attached objects
```

<a id="sym-1101184"></a>

## FEditableSkeleton::GetAssetsContainingCurves

Source/Editor/SkeletonEditor/Private/EditableSkeleton.h, строка 154 · prototype

```
void FEditableSkeleton::GetAssetsContainingCurves(const FName & InContainerName,const TArray<FName> & InNames,TArray<FAssetData> & OutAssets) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101046)

Комментарий исходника

```
Helper function for finding animations that use certain curves
```

<a id="sym-1101185"></a>

## BlendProfilePickerNames::GetNameForMode

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 33 · function

```
const FText & BlendProfilePickerNames::GetNameForMode(EBlendProfileMode InMode)
```

Границы Ctags · строки 33–36

```
35 Возвращает (InMode == EBlendProfileMode::BlendMask) ? BlendProfilePickerNames::BlendMaskModeName : BlendProfilePickerNames::BlendProfileModeName
```

<a id="sym-1101186"></a>

## SBlendProfileMenuEntry::DECLARE_DELEGATE_OneParam

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 43 · prototype

```
SBlendProfileMenuEntry::DECLARE_DELEGATE_OneParam(FBlendProfileModeChanged,EBlendProfileMode)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FBlendProfileModeChanged,EBlendProfileMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1101187"></a>

## SBlendProfileMenuEntry::SLATE_BEGIN_ARGS

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 45 · function

```
SBlendProfileMenuEntry::SLATE_BEGIN_ARGS(SBlendProfileMenuEntry)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1101188"></a>

## SBlendProfileMenuEntry::SLATE_ARGUMENT

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 46 · function

```
SBlendProfileMenuEntry::SLATE_ARGUMENT(FText,LabelOverride)
```

Границы Ctags · строки 46–127

```
59 Объявляет — const FText DisplayName = InArgs._LabelOverride;
60 Записывает в OnOpenClickedDelegate значение InArgs._OnOpenClickedDelegate
61 Записывает в OnRemoveClickedDelegate значение InArgs._OnRemoveClickedDelegate
62 Записывает в OnProfileModeChangedDelegate значение InArgs._OnProfileModeChangedDelegate
63 Записывает в BlendProfile значение InArgs._BlendProfile
65 Объявляет — FSlateFontInfo MenuEntryFont = FAppStyle::GetFontStyle( "Menu.Label.Font" );
67 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
69 Объявляет — EBlendProfileMode BlendProfileMode = GetProfileMode();
71 Операция — ChildSlot [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "Menu.Button" ) .ForegroundColor( TAttribute<FSlateColor>::Create( TAttribute<FSlateColor>::FGetter::CreateRaw( this, &SBlendProfileMenuEntry::InvertOnHover ) ) ) .ToolTipText(LOCTEXT("OpenBlendProfileToolTip", "Select this profile for editing.")) .OnClicked(this, &SBlendProfileMenuEntry::OnOpen) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .ContentPadding( FMargin(4.0, 2.0) ) [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(HorizontalBox, SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 12.0, 0.0 ) ) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(MenuEntryFont) .ColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateRaw(this, &SBlendProfileMenuEntry::InvertOnHover))) .Text(DisplayName) ] ] ] ]
102 Если (InArgs._AllowModify)
104   Операция — HorizontalBox->AddSlot() .Padding(FMargin(8.0, 0.0)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ButtonColorAndOpacity(FLinearColor::Transparent) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .HasDownArrow(false) .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ContentPadding(2.0f) .ToolTipText(FText::Format(LOCTEXT("ModifyBlendProfileToolTipFmt", "Modify {0}"), DisplayName)) .MenuPlacement(MenuPlacement_MenuRight) .OnGetMenuContent(this, &SBlendProfileMenuEntry::GetMenuContent) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ]
```

<a id="sym-1101189"></a>

## SBlendProfileMenuEntry::OnProfileModeSelected

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 129 · function

```
void SBlendProfileMenuEntry::OnProfileModeSelected(EBlendProfileMode InMode)
```

Передаёт управление OnProfileModeChangedDelegate.ExecuteIfBound с аргументами InMode. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает OnProfileModeChangedDelegate.ExecuteIfBound(InMode)
```

<a id="sym-1101190"></a>

## SBlendProfileMenuEntry::GetProfileMode

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 134 · function

```
EBlendProfileMode SBlendProfileMenuEntry::GetProfileMode()
```

AST · строки 134–141

```
136 Если (BlendProfile.IsValid())
138   Возвращает BlendProfile->Mode
140 Возвращает EBlendProfileMode::WeightFactor
```

<a id="sym-1101191"></a>

## SBlendProfileMenuEntry::IsProfileModeSelected

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 143 · function

```
bool SBlendProfileMenuEntry::IsProfileModeSelected(EBlendProfileMode InMode)
```

AST · строки 143–150

```
145 Если (BlendProfile.IsValid())
147   Возвращает BlendProfile->Mode == InMode
149 Возвращает false
```

<a id="sym-1101192"></a>

## SBlendProfileMenuEntry::GetMenuContent

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 152 · function

```
TSharedRef<SWidget> SBlendProfileMenuEntry::GetMenuContent()
```

AST · строки 152–208

```
154 Объявляет — FMenuBuilder MenuBuilder(false, nullptr, TSharedPtr<FExtender>(), true);
156 Объявляет — EBlendProfileMode BlendProfileMode = GetProfileMode();
158 Если (BlendProfileMode != EBlendProfileMode::BlendMask)
160   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BlendProfileMode", "Mode"))
162   Объявляет — UEnum* ModeEnum = StaticEnum<EBlendProfileMode>();
163   Вызывает check(ModeEnum)
166   Объявляет — int32 NumEnums = ModeEnum->NumEnums() - 1;
167   Объявляет — static const TCHAR* HiddenMeta = TEXT("Hidden");
169   Цикл — for (int32 EnumIndex = 0; EnumIndex < NumEnums; ++EnumIndex)
171     Если (!ModeEnum->HasMetaData(HiddenMeta, EnumIndex))
173       Объявляет — EBlendProfileMode IndexMode = (EBlendProfileMode)ModeEnum->GetValueByIndex(EnumIndex);
174       Вызывает MenuBuilder.AddMenuEntry( ModeEnum->GetDisplayNameTextByIndex(EnumIndex), ModeEnum->GetToolTipTextByIndex(EnumIndex), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SBlendProfileMenuEntry::OnProfileModeSelected, IndexMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SBlendProfileMenuEntry::IsProfileModeSelected, IndexMode) ), NAME_None, EUserInterfaceActionType::RadioButton)
188   Вызывает MenuBuilder.EndSection()
191 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BlendProfileActions", "Actions"))
193 Объявляет — const FText& ModeName = BlendProfilePickerNames::GetNameForMode(BlendProfileMode);
194 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RemoveBlendProfile", "Remove {0}"), ModeName), FText::Format(LOCTEXT("RemoveBlendProfile_ToolTip", "Remove this {0} from the skeleton"), ModeName), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { OnRemoveClickedDelegate.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); })))
205 Вызывает MenuBuilder.EndSection()
207 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1101193"></a>

## SBlendProfileMenuEntry::GetMenuContent::__anon179de8b80102

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 199 · function

```
SBlendProfileMenuEntry::GetMenuContent::__anon179de8b80102()
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [this]
200 Вызывает OnRemoveClickedDelegate.ExecuteIfBound()
201 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1101194"></a>

## SBlendProfileMenuEntry::OnOpen

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 210 · function

```
FReply SBlendProfileMenuEntry::OnOpen()
```

AST · строки 210–215

```
212 Вызывает OnOpenClickedDelegate.ExecuteIfBound()
213 Вызывает FSlateApplication::Get().DismissAllMenus()
214 Возвращает FReply::Handled()
```

<a id="sym-1101195"></a>

## SBlendProfileMenuEntry::InvertOnHover

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 218 · function

```
FSlateColor SBlendProfileMenuEntry::InvertOnHover() const
```

AST · строки 218–228

```
220 Если ( this->IsHovered() )
222   Возвращает FLinearColor::Black
224 Иначе
226   Возвращает FSlateColor::UseForeground()
```

<a id="sym-1101196"></a>

## SBlendProfilePicker::Construct

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 239 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBlendProfilePicker::Construct(const FArguments & InArgs,TSharedRef<class IEditableSkeleton> InEditableSkeleton)
```

AST · строки 239–324

```
241 Записывает в bShowNewOption значение InArgs._AllowNew
242 Записывает в bShowClearOption значение InArgs._AllowClear
243 Записывает в bIsStandalone значение InArgs._Standalone
244 Записывает в EditableSkeleton значение InEditableSkeleton
245 Записывает в SupportedBlendProfileModes значение InArgs._SupportedBlendProfileModes
246 Записывает в bAllowModify значение InArgs._AllowModify
248 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
249 Если (Editor != nullptr)
251   Вызывает Editor->RegisterForUndo(this)
254 Записывает в PropertyHandle значение InArgs._PropertyHandle
256 Если (PropertyHandle.IsValid())
258   Объявляет — FSimpleDelegate OnModeChanged = FSimpleDelegate::CreateLambda([this] { UObject * PropertyValue = nullptr; PropertyHandle->GetValue(PropertyValue); UBlendProfile * CurrentProfile = Cast<UBlendProfile>(PropertyValue); // Avoid broadcasting to not double call FBlendProfileCustomization::OnBlendProfileChanged SetSelectedProfile(CurrentProfile, false); });
268   Вызывает PropertyHandle->SetOnPropertyValueChanged(OnModeChanged)
271 Если (InArgs._InitialProfile != nullptr && InEditableSkeleton->GetBlendProfiles().Contains(InArgs._InitialProfile))
273   Записывает в SelectedProfileName значение InArgs._InitialProfile->GetFName()
275 Иначе
277   Записывает в SelectedProfileName значение NAME_None
280 Записывает в BlendProfileSelectedDelegate значение InArgs._OnBlendProfileSelected
282 Объявляет — TSharedRef<SWidget> TextBlock = SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &SBlendProfilePicker::GetSelectedProfileName);
287 Объявляет — TSharedPtr<SWidget> ButtonContent;
289 Если (bIsStandalone)
291   Записывает в ButtonContent значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SkeletonTree.BlendProfile")) ] +SHorizontalBox::Slot() .Padding(2.0f, 0, 8.0f, 0) .VAlign(VAlign_Center) [ TextBlock ]
307 Иначе
309   Записывает в ButtonContent значение TextBlock
312 Операция — ChildSlot [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .ContentPadding(2.0f) .OnGetMenuContent(this, &SBlendProfilePicker::GetMenuContent) .ButtonContent() [ ButtonContent.ToSharedRef() ] ]
```

<a id="sym-1101197"></a>

## SBlendProfilePicker::Construct::__anon179de8b80202

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 259 · function

```
SBlendProfilePicker::Construct::__anon179de8b80202
```

Лямбда AST · строки 259–265

```
258 Захват лямбды — [this]
260 Объявляет — UObject * PropertyValue = nullptr;
261 Вызывает PropertyHandle->GetValue(PropertyValue)
262 Объявляет — UBlendProfile * CurrentProfile = Cast<UBlendProfile>(PropertyValue);
264 Вызывает SetSelectedProfile(CurrentProfile, false)
```

<a id="sym-1101198"></a>

## SBlendProfilePicker::~SBlendProfilePicker

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 327 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SBlendProfilePicker::~SBlendProfilePicker()
```

AST · строки 327–334

```
329 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
330 Если (Editor != nullptr)
332   Вызывает Editor->UnregisterForUndo(this)
```

<a id="sym-1101199"></a>

## SBlendProfilePicker::GetSelectedProfileName

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 336 · function

```
FText SBlendProfilePicker::GetSelectedProfileName() const
```

AST · строки 336–358

```
338 Объявляет — UBlendProfile* SelectedProfile = EditableSkeleton->GetBlendProfile(SelectedProfileName);
339 Если (SelectedProfile)
341   Если (bIsStandalone)
343     Возвращает FText::Format(FText(LOCTEXT("SelectedNameEntryStandalone", "{0}: {1}")), BlendProfilePickerNames::GetNameForMode(SelectedProfile->Mode), FText::FromName(SelectedProfileName))
345   Иначе
347     Возвращает FText::Format(FText(LOCTEXT("SelectedNameEntry", "{0}")), FText::FromName(SelectedProfileName))
350 Если (bIsStandalone)
352   Возвращает FText(LOCTEXT("NoSelectionEntryStandalone", "Blend Profile/Mask: None"))
354 Иначе
356   Возвращает FText(LOCTEXT("NoSelectionEntry", "None"))
```

<a id="sym-1101200"></a>

## SBlendProfilePicker::GetMenuContent

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 360 · function

```
TSharedRef<SWidget> SBlendProfilePicker::GetMenuContent()
```

AST · строки 360–454

```
362 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
364 Объявляет — const bool bHasSettingsSection = bShowNewOption || bShowClearOption;
366 Если (bHasSettingsSection)
368   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MenuSettings", "Settings"))
370   Если (bShowNewOption)
372     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewBlendProfile", "Create New Blend Profile"), LOCTEXT("CreateNewBlendProfile_ToolTip", "Creates a new blend profile inside the skeleton."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBlendProfilePicker::OnCreateNewProfile, EBlendProfileMode::TimeFactor)))
378     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewBlendMask", "Create New Blend Mask"), LOCTEXT("CreateNewBlendMask_ToolTip", "Creates a new blend mask inside the skeleton."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBlendProfilePicker::OnCreateNewProfile, EBlendProfileMode::BlendMask)))
385   Если (bShowClearOption)
387     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Clear", "Clear"), LOCTEXT("Clear_ToolTip", "Clear the selected blend profile."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SBlendProfilePicker::OnClearSelection)))
394   Вызывает MenuBuilder.EndSection()
397 Объявляет — const static FText BlendProfileHeaders[] = { LOCTEXT("BlendProfilesTimeBased", "Blend Profiles - Time"), LOCTEXT("BlendProfilesWeightBased", "Blend Profiles - Weight"), LOCTEXT("BlendMasks", "Blend Masks") };
404 Объявляет — UEnum* ModeEnum = StaticEnum<EBlendProfileMode>();
405 Вызывает check(ModeEnum)
407 Объявляет — int32 NumEnums = ModeEnum->NumEnums() - 1;
409 Объявляет — TArray<TArray<UBlendProfile*>> BlendProfilesFiltered;
410 Вызывает BlendProfilesFiltered.SetNum(NumEnums)
413 Перебор — for (UBlendProfile* Profile : EditableSkeleton->GetBlendProfiles())
415   Если (Profile)
417     Вызывает BlendProfilesFiltered[ModeEnum->GetIndexByValue((int64)Profile->GetMode())].Add(Profile)
421 Объявляет — const bool bSupportsBlendMasks = EnumHasAnyFlags(SupportedBlendProfileModes, EBlendProfilePickerMode::BlendMask);
422 Объявляет — const bool bSupportsBlendProfiles = EnumHasAnyFlags(SupportedBlendProfileModes, EBlendProfilePickerMode::BlendProfile);
423 Цикл — for (int32 ModeIndex = 0; ModeIndex < NumEnums; ++ModeIndex)
425   Объявляет — EBlendProfileMode IndexMode = (EBlendProfileMode)ModeEnum->GetValueByIndex(ModeIndex);
426   Если ((IndexMode == EBlendProfileMode::BlendMask && bSupportsBlendMasks) || (IndexMode != EBlendProfileMode::BlendMask && bSupportsBlendProfiles))
430     Вызывает MenuBuilder.BeginSection(NAME_None, BlendProfileHeaders[ModeIndex])
431     Перебор — for (UBlendProfile* Profile : BlendProfilesFiltered[ModeIndex])
433       Если (IndexMode == Profile->GetMode())
435         Вызывает MenuBuilder.AddWidget( SNew(SBlendProfileMenuEntry) .LabelOverride(FText::FromString(Profile->GetName())) .OnOpenClickedDelegate(FExecuteAction::CreateSP(this, &SBlendProfilePicker::OnProfileSelected, Profile->GetFName())) .OnRemoveClickedDelegate(FExecuteAction::CreateSP(this, &SBlendProfilePicker::OnProfileRemoved, Profile->GetFName())) .OnProfileModeChangedDelegate(SBlendProfileMenuEntry::FBlendProfileModeChanged::CreateSP(this, &SBlendProfilePicker::OnProfileModeChanged, Profile->GetFName())) .BlendProfile(MakeWeakObjectPtr(Profile)) .AllowModify(bAllowModify), FText(), true )
450   Вызывает MenuBuilder.EndSection()
453 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1101201"></a>

## SBlendProfilePicker::OnProfileSelected

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 456 · function

```
void SBlendProfilePicker::OnProfileSelected(FName InBlendProfileName)
```

AST · строки 456–460

```
458 Записывает в SelectedProfileName значение InBlendProfileName
459 Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(EditableSkeleton->GetBlendProfile(SelectedProfileName))
```

<a id="sym-1101202"></a>

## SBlendProfilePicker::OnClearSelection

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 462 · function

```
void SBlendProfilePicker::OnClearSelection()
```

AST · строки 462–466

```
464 Записывает в SelectedProfileName значение NAME_None
465 Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(nullptr)
```

<a id="sym-1101203"></a>

## SBlendProfilePicker::OnProfileRemoved

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 468 · function

```
void SBlendProfilePicker::OnProfileRemoved(FName InBlendProfileName)
```

AST · строки 468–473

```
470 Вызывает EditableSkeleton->RemoveBlendProfile(EditableSkeleton->GetBlendProfile(InBlendProfileName))
471 Записывает в SelectedProfileName значение NAME_None
472 Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(nullptr)
```

<a id="sym-1101204"></a>

## SBlendProfilePicker::OnProfileModeChanged

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 475 · function

```
void SBlendProfilePicker::OnProfileModeChanged(EBlendProfileMode ProfileMode,FName InBlendProfileName)
```

Передаёт управление EditableSkeleton->SetBlendProfileMode с аргументами InBlendProfileName, ProfileMode. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает EditableSkeleton->SetBlendProfileMode(InBlendProfileName, ProfileMode)
```

<a id="sym-1101205"></a>

## SBlendProfilePicker::OnCreateNewProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 480 · function

```
void SBlendProfilePicker::OnCreateNewProfile(EBlendProfileMode InMode)
```

AST с фрагментами · строки 480–496

```
482 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewProfileName", "Profile Name")) .OnTextCommitted(this, &SBlendProfilePicker::OnCreateNewProfileComitted, InMode) .OnVerifyTextChanged_Lambda([](const FText& InNewText, FText& OutErrorMessage) -> bool { return FName::IsValidXName(InNewText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage); });
490 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup))
```

<a id="sym-1101206"></a>

## SBlendProfilePicker::OnCreateNewProfile::__anon179de8b80302

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 486 · function

```
bool SBlendProfilePicker::OnCreateNewProfile::__anon179de8b80302(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST с фрагментами · строки 486–488

```
485 Захват лямбды — []
487 Возвращает FName::IsValidXName(InNewText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage)
```

<a id="sym-1101207"></a>

## SBlendProfilePicker::OnCreateNewProfileComitted

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 498 · function

```
void SBlendProfilePicker::OnCreateNewProfileComitted(const FText & NewName,ETextCommit::Type CommitType,EBlendProfileMode InMode)
```

AST · строки 498–520

```
500 Вызывает FSlateApplication::Get().DismissAllMenus()
502 Если ((CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus) && EditableSkeleton.IsValid())
504   Объявляет — FScopedTransaction Transaction(LOCTEXT("Trans_NewProfile", "Create new blend profile."));
506   Объявляет — FName NameToUse = FName(*NewName.ToString());
509   Если (UBlendProfile* FoundProfile = EditableSkeleton->GetBlendProfile(NameToUse))
511     Вызывает OnProfileSelected(FoundProfile->GetFName())
513   Иначе
513     Если (UBlendProfile* NewProfile = EditableSkeleton->CreateNewBlendProfile(NameToUse))
516       Записывает в NewProfile->Mode значение InMode
517       Вызывает OnProfileSelected(NewProfile->GetFName())
```

<a id="sym-1101208"></a>

## SBlendProfilePicker::SetSelectedProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 522 · function

```
void SBlendProfilePicker::SetSelectedProfile(UBlendProfile * InProfile,bool bBroadcast)
```

AST · строки 522–536

```
524 Если (EditableSkeleton->GetBlendProfiles().Contains(InProfile))
526   Записывает в SelectedProfileName значение InProfile->GetFName()
527   Если (bBroadcast)
529     Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(InProfile)
532 Иначе
532   Если (!InProfile)
534     Вызывает OnClearSelection()
```

<a id="sym-1101209"></a>

## SBlendProfilePicker::GetSelectedBlendProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 538 · function

```
UBlendProfile * const SBlendProfilePicker::GetSelectedBlendProfile() const
```

Возвращает результат EditableSkeleton->GetBlendProfile с аргументами SelectedProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает EditableSkeleton->GetBlendProfile(SelectedProfileName)
```

<a id="sym-1101210"></a>

## SBlendProfilePicker::GetSelectedBlendProfileName

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 543 · function

```
FName SBlendProfilePicker::GetSelectedBlendProfileName() const
```

AST · строки 543–548

```
545 Объявляет — UBlendProfile* SelectedProfile = EditableSkeleton->GetBlendProfile(SelectedProfileName);
547 Возвращает SelectedProfile ? SelectedProfile->GetFName() : NAME_None
```

<a id="sym-1101211"></a>

## SBlendProfilePicker::PostUndo

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 550 · function

```
void SBlendProfilePicker::PostUndo(bool bSuccess)
```

AST · строки 550–553

```
552 Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(EditableSkeleton->GetBlendProfile(SelectedProfileName))
```

<a id="sym-1101212"></a>

## SBlendProfilePicker::PostRedo

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.cpp, строка 555 · function

```
void SBlendProfilePicker::PostRedo(bool bSuccess)
```

AST · строки 555–558

```
557 Вызывает BlendProfileSelectedDelegate.ExecuteIfBound(EditableSkeleton->GetBlendProfile(SelectedProfileName))
```

<a id="sym-1101213"></a>

## SBlendProfilePicker::SLATE_BEGIN_ARGS

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 20 · function

```
SBlendProfilePicker::SLATE_BEGIN_ARGS(SBlendProfilePicker)
```

AST · строки 20–28

```
21 Инициализирует — : _InitialProfile(nullptr) , _OnBlendProfileSelected() , _SupportedBlendProfileModes(EBlendProfilePickerMode::AllModes) , _AllowNew(true) , _AllowClear(true) , _AllowModify(true) , _Standalone(false)
28 Пустое тело функции.
```

<a id="sym-1101214"></a>

## SBlendProfilePicker::SLATE_ARGUMENT

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 30 · prototype

```
SBlendProfilePicker::SLATE_ARGUMENT(UBlendProfile *,InitialProfile)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Initial blend profile selected
```

<a id="sym-1101215"></a>

## SBlendProfilePicker::Construct

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 49 · prototype

```
void SBlendProfilePicker::Construct(const FArguments & InArgs,TSharedRef<class IEditableSkeleton> InEditableSkeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1101216"></a>

## SBlendProfilePicker::SetSelectedProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 55 · prototype

```
void SBlendProfilePicker::SetSelectedProfile(UBlendProfile * InProfile,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101208)

Комментарий исходника

```
Set the selected profile externally 
 @param InProfile New Profile to set
 @param bBroadcast Whether or not to broadcast this selection
```

<a id="sym-1101217"></a>

## SBlendProfilePicker::GetSelectedBlendProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 58 · prototype

```
UBlendProfile * const SBlendProfilePicker::GetSelectedBlendProfile() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101209)

Комментарий исходника

```
Get the currently selected blend profile
```

<a id="sym-1101218"></a>

## SBlendProfilePicker::GetSelectedBlendProfileName

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 61 · prototype

```
FName SBlendProfilePicker::GetSelectedBlendProfileName() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101210)

Комментарий исходника

```
Get the currently selected blend profile name
```

<a id="sym-1101219"></a>

## SBlendProfilePicker::OnCreateNewProfileComitted

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 64 · prototype

```
void SBlendProfilePicker::OnCreateNewProfileComitted(const FText & NewName,ETextCommit::Type CommitType,EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101207)

Комментарий исходника

```
Create a New Blend profile withe the provided profile name and mode
```

<a id="sym-1101220"></a>

## SBlendProfilePicker::OnClearSelection

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 67 · prototype

```
void SBlendProfilePicker::OnClearSelection()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101202)

Комментарий исходника

```
Deselect the current blend profile
```

<a id="sym-1101221"></a>

## SBlendProfilePicker::PostUndo

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 72 · prototype

```
void SBlendProfilePicker::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101211)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1101222"></a>

## SBlendProfilePicker::PostRedo

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 73 · prototype

```
void SBlendProfilePicker::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101212)

<a id="sym-1101223"></a>

## SBlendProfilePicker::OnCreateNewProfile

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 75 · prototype

```
void SBlendProfilePicker::OnCreateNewProfile(EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101205)

<a id="sym-1101224"></a>

## SBlendProfilePicker::OnProfileSelected

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 77 · prototype

```
void SBlendProfilePicker::OnProfileSelected(FName InBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101201)

<a id="sym-1101225"></a>

## SBlendProfilePicker::OnProfileRemoved

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 78 · prototype

```
void SBlendProfilePicker::OnProfileRemoved(FName InBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101203)

<a id="sym-1101226"></a>

## SBlendProfilePicker::OnProfileModeChanged

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 79 · prototype

```
void SBlendProfilePicker::OnProfileModeChanged(EBlendProfileMode ProfileMode,FName InBlendProfileName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101204)

<a id="sym-1101227"></a>

## SBlendProfilePicker::GetSelectedProfileName

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 81 · prototype

```
FText SBlendProfilePicker::GetSelectedProfileName() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101199)

<a id="sym-1101228"></a>

## SBlendProfilePicker::GetMenuContent

Source/Editor/SkeletonEditor/Private/SBlendProfilePicker.h, строка 83 · prototype

```
TSharedRef<SWidget> SBlendProfilePicker::GetMenuContent()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101200)

<a id="sym-1101229"></a>

## SSkeletonTreeView::Private_CanItemBeSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 88 · function

```
bool SSkeletonTreeView::Private_CanItemBeSelected(ItemType InItem) const
```

AST · строки 88–91

```
90 Возвращает !(InItem->GetFilterResult() == ESkeletonTreeFilterResult::ShownDescendant && GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering)
```

<a id="sym-1101230"></a>

## SSkeletonTreeView::Private_SelectRangeFromCurrentTo

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 93 · function

```
void SSkeletonTreeView::Private_SelectRangeFromCurrentTo(ItemType InRangeSelectionEnd)
```

AST · строки 93–128

```
95 Если ( this->GetSelectionMode() == ESelectionMode::None )
97   Завершает вызов без значения
100 Объявляет — const TArrayView<const ItemType> ItemsSourceRef = this->SListView<ItemType>::GetItems();
102 Объявляет — int32 RangeStartIndex = 0;
103 Если ( TListTypeTraits<ItemType>::IsPtrValid(this->RangeSelectionStart) )
105   Записывает в RangeStartIndex значение ItemsSourceRef.Find( TListTypeTraits<ItemType>::NullableItemTypeConvertToItemType( this->RangeSelectionStart ) )
108 Объявляет — int32 RangeEndIndex = ItemsSourceRef.Find( InRangeSelectionEnd );
110 Записывает в RangeStartIndex значение FMath::Clamp(RangeStartIndex, 0, ItemsSourceRef.Num()-1)
111 Записывает в RangeEndIndex значение FMath::Clamp(RangeEndIndex, 0, ItemsSourceRef.Num()-1)
113 Если (RangeEndIndex < RangeStartIndex)
115   Вызывает Swap( RangeStartIndex, RangeEndIndex )
118 Цикл — for( int32 ItemIndex = RangeStartIndex; ItemIndex <= RangeEndIndex; ++ItemIndex )
121   Если (Private_CanItemBeSelected(ItemsSourceRef[ItemIndex]))
123     Вызывает this->SelectedItems.Add( ItemsSourceRef[ItemIndex] )
127 Вызывает this->InertialScrollManager.ClearScrollVelocity()
```

<a id="sym-1101231"></a>

## SSkeletonTreeView::Private_SignalSelectionChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 130 · function

```
void SSkeletonTreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 130–152

```
132 Вызывает STreeView<ItemType>::Private_SignalSelectionChanged(SelectInfo)
138 Объявляет — TArray<ItemType> FilteredSelection;
139 Перебор — for (const ItemType& Item: this->SelectedItems)
141   Если (Private_CanItemBeSelected(Item))
143     Вызывает FilteredSelection.Add(Item)
146 Если (FilteredSelection.Num() != this->SelectedItems.Num())
148   Вызывает this->ClearSelection()
149   Вызывает this->SetItemSelection(FilteredSelection, true, SelectInfo)
```

<a id="sym-1101232"></a>

## SSkeletonTreeView::StoreSparseItemInfos

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 155 · function

```
void SSkeletonTreeView::StoreSparseItemInfos()
```

AST · строки 155–158

```
157 Записывает в CachedSparseItemInfos значение STreeView<ItemType>::SparseItemInfos
```

<a id="sym-1101233"></a>

## SSkeletonTreeView::RestoreSparseItemInfos

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 161 · function

```
void SSkeletonTreeView::RestoreSparseItemInfos(const TArray<TSharedPtr<ISkeletonTreeItem>> TreeItems)
```

AST · строки 161–184

```
163 Цикл — for (auto It = STreeView<ItemType>::SparseItemInfos.CreateIterator(); It; ++It)
165   Если (!TreeItems.Contains(It->Key))
167     Вызывает It.RemoveCurrent()
171 Перебор — for (const auto& [TreeItem, SparseItemInfo] : CachedSparseItemInfos)
173   Объявляет — const TSharedPtr<ISkeletonTreeItem>* TreeItemPtr = TreeItems.FindByPredicate( [&TreeItem](const TSharedPtr<ISkeletonTreeItem>& OtherTreeItem) { return TreeItem->GetRowItemName() == OtherTreeItem->GetRowItemName(); });
179   Если (TreeItemPtr)
181     Вызывает STreeView<ItemType>::SparseItemInfos.Add(*TreeItemPtr, SparseItemInfo)
```

<a id="sym-1101234"></a>

## SSkeletonTreeView::RestoreSparseItemInfos::__anonbadc99790102

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 175 · function

```
SSkeletonTreeView::RestoreSparseItemInfos::__anonbadc99790102(const TSharedPtr<ISkeletonTreeItem>& OtherTreeItem)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&TreeItem]
176 Возвращает TreeItem->GetRowItemName() == OtherTreeItem->GetRowItemName()
```

<a id="sym-1101235"></a>

## SSkeletonTree::Construct

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 191 · function

```
void SSkeletonTree::Construct(const FArguments & InArgs,const TSharedRef<FEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 191–351

```
193 Если (InSkeletonTreeArgs.bHideBonesByDefault)
195   Записывает в BoneFilter значение EBoneFilter::None
197 Иначе
199   Записывает в BoneFilter значение EBoneFilter::All
201 Записывает в SocketFilter значение ESocketFilter::Active
202 Записывает в bSelecting значение false
204 Записывает в EditableSkeleton значение InEditableSkeleton
205 Записывает в PreviewScene значение InSkeletonTreeArgs.PreviewScene
206 Записывает в IsEditable значение InArgs._IsEditable
207 Записывает в Mode значение InSkeletonTreeArgs.Mode
208 Записывает в bAllowMeshOperations значение InSkeletonTreeArgs.bAllowMeshOperations
209 Записывает в bAllowSkeletonOperations значение InSkeletonTreeArgs.bAllowSkeletonOperations
210 Записывает в bShowDebugVisualizationOptions значение InSkeletonTreeArgs.bShowDebugVisualizationOptions
211 Записывает в bAllowInvisibleItemSelection значение InSkeletonTreeArgs.bAllowInvisibleItemSelection
212 Записывает в Extenders значение InSkeletonTreeArgs.Extenders
213 Записывает в OnGetFilterText значение InSkeletonTreeArgs.OnGetFilterText
214 Записывает в Builder значение InSkeletonTreeArgs.Builder
215 Если (!Builder.IsValid())
217   Записывает в Builder значение MakeShareable(new FSkeletonTreeBuilder(FSkeletonTreeBuilderArgs()))
220 Вызывает Builder->Initialize(SharedThis(this), InSkeletonTreeArgs.PreviewScene, FOnFilterSkeletonTreeItem::CreateSP(this, &SSkeletonTree::HandleFilterSkeletonTreeItem))
222 Записывает в ContextName значение InSkeletonTreeArgs.ContextName
224 Записывает в TextFilterPtr значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
226 Вызывает SetPreviewComponentSocketFilter()
230 Если (PreviewScene.IsValid())
232   Если (TSharedPtr<IPersonaPreviewScene> PreviewScenePtr = PreviewScene.Pin())
234     Вызывает PreviewScenePtr->RegisterOnLODChanged(FSimpleDelegate::CreateSP(this, &SSkeletonTree::OnLODSwitched))
235     Вызывает PreviewScenePtr->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &SSkeletonTree::OnPreviewMeshChanged))
236     Вызывает PreviewScenePtr->RegisterOnSelectedBonesChanged(FOnSelectedBonesChanged::CreateSP(this, &SSkeletonTree::HandleSelectedBonesChanged))
237     Вызывает PreviewScenePtr->RegisterOnSelectedSocketChanged(FOnSelectedSocketChanged::CreateSP(this, &SSkeletonTree::HandleSelectedSocketChanged))
238     Вызывает PreviewScenePtr->RegisterOnDeselectAll(FSimpleDelegate::CreateSP(this, &SSkeletonTree::HandleDeselectAll))
240     Вызывает RegisterOnSelectionChanged(FOnSkeletonTreeSelectionChanged::CreateRaw(PreviewScenePtr.Get(), &IPersonaPreviewScene::HandleSkeletonTreeSelectionChanged))
244 Если (InSkeletonTreeArgs.OnSelectionChanged.IsBound())
246   Вызывает RegisterOnSelectionChanged(InSkeletonTreeArgs.OnSelectionChanged)
249 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddSP(this, &SSkeletonTree::HandlePackageReloaded)
252 Объявляет — IPinnedCommandListModule& PinnedCommandListModule = FModuleManager::LoadModuleChecked<IPinnedCommandListModule>(TEXT("PinnedCommandList"));
253 Записывает в PinnedCommands значение PinnedCommandListModule.CreatePinnedCommandList(ContextName)
256 Вызывает FSkeletonTreeCommands::Register()
257 Вызывает BindCommands()
259 Вызывает RegisterBlendProfileMenu()
260 Вызывает RegisterNewMenu()
261 Вызывает RegisterFilterMenu()
263 Операция — this->ChildSlot [ SNew( SOverlay ) +SOverlay::Slot() [ // Add a border if we are being used as a picker SNew(SBorder) .Visibility_Lambda([this](){ return Mode == ESkeletonTreeMode::Picker ? EVisibility::Visible: EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) ] +SOverlay::Slot() [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 2.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(SPositiveActionButton) .Visibility_Lambda([this](){ return bAllowSkeletonOperations ? EVisibility::Visible : EVisibility::Collapsed; }) .OnGetMenuContent( this, &SSkeletonTree::CreateNewMenuWidget ) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SSkeletonTree::OnFilterTextChanged ) .HintText( LOCTEXT( "SearchBoxHint", "Search Skeleton Tree...") ) .AddMetaData<FTagMetaData>(TEXT("SkelTree.Search")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(6.f, 0.0)) .VAlign(VAlign_Center) [ SAssignNew(FilterComboButton, SComboButton) .Visibility(InSkeletonTreeArgs.bShowFilterMenu ? EVisibility::Visible : EVisibility::Collapsed) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ForegroundColor(FSlateColor::UseStyle()) .ContentPadding(2.0f) .OnGetMenuContent( this, &SSkeletonTree::CreateFilterMenuWidget ) .ToolTipText( this, &SSkeletonTree::GetFilterMenuTooltip ) .AddMetaData<FTagMetaData>(TEXT("SkelTree.Bones")) .HasDownArrow(true) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .Padding( FMargin( 0.0f, 2.0f, 0.0f, 0.0f ) ) .AutoHeight() [ PinnedCommands.ToSharedRef() ] + SVerticalBox::Slot() .Padding( FMargin( 0.0f, 2.0f, 0.0f, 0.0f ) ) [ SAssignNew(TreeHolder, SOverlay) ] ] ]
341 Вызывает SAssignNew(BlendProfilePicker, SBlendProfilePicker, GetEditableSkeleton()) .Standalone(true) .OnBlendProfileSelected(this, &SSkeletonTree::OnBlendProfileSelected)
346 Вызывает CreateTreeColumns()
348 Вызывает SetInitialExpansionState()
350 Вызывает OnLODSwitched()
```

<a id="sym-1101236"></a>

## SSkeletonTree::Construct::__anonbadc99790202

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 270 · function

```
SSkeletonTree::Construct::__anonbadc99790202()
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [this]
270 Возвращает Mode == ESkeletonTreeMode::Picker ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1101237"></a>

## SSkeletonTree::Construct::__anonbadc99790302

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 287 · function

```
SSkeletonTree::Construct::__anonbadc99790302()
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [this]
287 Возвращает bAllowSkeletonOperations ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101238"></a>

## SSkeletonTree::~SSkeletonTree

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 354 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SSkeletonTree::~SSkeletonTree()
```

AST · строки 354–361

```
356 Если (EditableSkeleton.IsValid())
358   Вызывает EditableSkeleton.Pin()->UnregisterOnSkeletonHierarchyChanged(this)
360 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-1101239"></a>

## SSkeletonTree::BindCommands

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 364 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SSkeletonTree::BindCommands()
```

AST · строки 364–597

```
367 Вызывает check( !UICommandList.IsValid() )
369 Записывает в UICommandList значение MakeShareable( new FUICommandList_Pinnable )
371 Объявляет — FUICommandList_Pinnable& CommandList = *UICommandList;
374 Объявляет — const FSkeletonTreeCommands& MenuActions = FSkeletonTreeCommands::Get();
378 Вызывает CommandList.MapAction( MenuActions.FilteringFlattensHierarchy, FExecuteAction::CreateLambda([this]() { GetMutableDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering = !GetDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering; ApplyFilter(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering; }))
384 Вызывает CommandList.MapAction( MenuActions.HideParentsWhenFiltering, FExecuteAction::CreateLambda([this]() { GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering = !GetDefault<UPersonaOptions>()->bHideParentsWhenFiltering; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UPersonaOptions>()->bHideParentsWhenFiltering; }))
390 Вызывает CommandList.MapAction( MenuActions.ShowBoneIndex, FExecuteAction::CreateLambda([this]() { GetMutableDefault<UPersonaOptions>()->bShowBoneIndexes = !GetDefault<UPersonaOptions>()->bShowBoneIndexes; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GetDefault<UPersonaOptions>()->bShowBoneIndexes; }))
397 Вызывает CommandList.BeginGroup(TEXT("BoneFilterGroup"))
399 Вызывает CommandList.MapAction( MenuActions.ShowAllBones, FExecuteAction::CreateSP( this, &SSkeletonTree::SetBoneFilter, EBoneFilter::All ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsBoneFilter, EBoneFilter::All ), FIsActionButtonVisible::CreateSP( Builder.Get(), &ISkeletonTreeBuilder::IsShowingBones ))
406 Вызывает CommandList.MapAction( MenuActions.ShowMeshBones, FExecuteAction::CreateSP( this, &SSkeletonTree::SetBoneFilter, EBoneFilter::Mesh ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsBoneFilter, EBoneFilter::Mesh ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingBones))
413 Вызывает CommandList.MapAction( MenuActions.ShowLODBones, FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneFilter, EBoneFilter::LOD), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSkeletonTree::IsBoneFilter, EBoneFilter::LOD), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingBones))
420 Вызывает CommandList.MapAction( MenuActions.ShowWeightedBones, FExecuteAction::CreateSP( this, &SSkeletonTree::SetBoneFilter, EBoneFilter::Weighted ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsBoneFilter, EBoneFilter::Weighted ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingBones))
427 Вызывает CommandList.MapAction( MenuActions.HideBones, FExecuteAction::CreateSP( this, &SSkeletonTree::SetBoneFilter, EBoneFilter::None ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsBoneFilter, EBoneFilter::None ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingBones))
434 Вызывает CommandList.EndGroup()
437 Вызывает CommandList.BeginGroup(TEXT("SocketFilterGroup"))
439 Вызывает CommandList.MapAction( MenuActions.ShowActiveSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::SetSocketFilter, ESocketFilter::Active ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsSocketFilter, ESocketFilter::Active ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingSockets ))
446 Вызывает CommandList.MapAction( MenuActions.ShowMeshSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::SetSocketFilter, ESocketFilter::Mesh ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsSocketFilter, ESocketFilter::Mesh ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingSockets ))
453 Вызывает CommandList.MapAction( MenuActions.ShowSkeletonSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::SetSocketFilter, ESocketFilter::Skeleton ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsSocketFilter, ESocketFilter::Skeleton ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingSockets ))
460 Вызывает CommandList.MapAction( MenuActions.ShowAllSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::SetSocketFilter, ESocketFilter::All ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsSocketFilter, ESocketFilter::All ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingSockets ))
467 Вызывает CommandList.MapAction( MenuActions.HideSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::SetSocketFilter, ESocketFilter::None ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SSkeletonTree::IsSocketFilter, ESocketFilter::None ), FIsActionButtonVisible::CreateSP(Builder.Get(), &ISkeletonTreeBuilder::IsShowingSockets ))
474 Вызывает CommandList.EndGroup()
476 Вызывает CommandList.MapAction( MenuActions.ShowRetargeting, FExecuteAction::CreateSP(this, &SSkeletonTree::OnChangeShowingAdvancedOptions), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSkeletonTree::IsShowingAdvancedOptions), FIsActionButtonVisible::CreateLambda([this]() { return Builder->IsShowingBones() && bAllowSkeletonOperations; }))
483 Вызывает CommandList.MapAction( MenuActions.ShowDebugVisualization, FExecuteAction::CreateSP(this, &SSkeletonTree::OnChangeShowingDebugVisualizationOptions), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSkeletonTree::IsShowingDebugVisualizationOptions), FIsActionButtonVisible::CreateLambda([this](){ return bShowDebugVisualizationOptions; }))
491 Вызывает CommandList.MapAction( MenuActions.AddSocket, FExecuteAction::CreateSP( this, &SSkeletonTree::OnAddSocket ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::IsAddingSocketsAllowed ), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
498 Вызывает CommandList.MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP( this, &SSkeletonTree::OnRenameSelected ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanRenameSelected ) )
503 Вызывает CommandList.MapAction( MenuActions.CreateMeshSocket, FExecuteAction::CreateSP( this, &SSkeletonTree::OnCustomizeSocket ), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowMeshOperations))
510 Вызывает CommandList.MapAction( MenuActions.RemoveMeshSocket, FExecuteAction::CreateSP( this, &SSkeletonTree::OnDeleteSelectedRows ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanDeleteSelectedRows ), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowMeshOperations))
517 Вызывает CommandList.MapAction( MenuActions.PromoteSocketToSkeleton, FExecuteAction::CreateSP( this, &SSkeletonTree::OnPromoteSocket ), // Adding customization just deletes the mesh socket FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
524 Вызывает CommandList.MapAction( MenuActions.DeleteSelectedRows, FExecuteAction::CreateSP( this, &SSkeletonTree::OnDeleteSelectedRows ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanDeleteSelectedRows ))
529 Вызывает CommandList.MapAction( MenuActions.CopyBoneNames, FExecuteAction::CreateSP( this, &SSkeletonTree::OnCopyBoneNames ))
533 Объявляет — static constexpr bool bSelectedOnly = true;
534 Вызывает CommandList.MapAction( MenuActions.ResetBoneTransforms, FExecuteAction::CreateSP(this, &SSkeletonTree::OnResetBoneTransforms, bSelectedOnly ) )
538 Вызывает CommandList.MapAction( MenuActions.ResetAllBonesTransforms, FExecuteAction::CreateSP(this, &SSkeletonTree::OnResetBoneTransforms, !bSelectedOnly ) )
542 Вызывает CommandList.MapAction( MenuActions.CopySockets, FExecuteAction::CreateSP( this, &SSkeletonTree::OnCopySockets ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanCopySockets ))
547 Вызывает CommandList.MapAction( MenuActions.PasteSockets, FExecuteAction::CreateSP( this, &SSkeletonTree::OnPasteSockets, false ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanPasteSockets ))
552 Вызывает CommandList.MapAction( MenuActions.PasteSocketsToSelectedBone, FExecuteAction::CreateSP(this, &SSkeletonTree::OnPasteSockets, true), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanPasteSockets ))
557 Вызывает CommandList.MapAction( MenuActions.FocusCamera, FExecuteAction::CreateSP(this, &SSkeletonTree::HandleFocusCamera))
561 Вызывает CommandList.MapAction( MenuActions.CreateTimeBlendProfile, FExecuteAction::CreateSP( this, &SSkeletonTree::OnCreateBlendProfile, EBlendProfileMode::TimeFactor), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
568 Вызывает CommandList.MapAction( MenuActions.CreateWeightBlendProfile, FExecuteAction::CreateSP(this, &SSkeletonTree::OnCreateBlendProfile, EBlendProfileMode::WeightFactor), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
575 Вызывает CommandList.MapAction( MenuActions.CreateBlendMask, FExecuteAction::CreateSP(this, &SSkeletonTree::OnCreateBlendProfile, EBlendProfileMode::BlendMask), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
582 Вызывает CommandList.MapAction( MenuActions.DeleteCurrentBlendProfile, FExecuteAction::CreateSP( this, &SSkeletonTree::OnDeleteCurrentBlendProfile), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
589 Вызывает CommandList.MapAction( MenuActions.RenameBlendProfile, FExecuteAction::CreateSP(this, &SSkeletonTree::OnRenameBlendProfile), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SSkeletonTree::ShouldAllowSkeletonOperations))
596 Вызывает PinnedCommands->BindCommandList(UICommandList.ToSharedRef())
```

<a id="sym-1101240"></a>

## SSkeletonTree::BindCommands::__anonbadc99790402

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 380 · function

```
SSkeletonTree::BindCommands::__anonbadc99790402()
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [this]
380 Записывает в GetMutableDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering значение !GetDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering
380 Вызывает ApplyFilter()
```

<a id="sym-1101241"></a>

## SSkeletonTree::BindCommands::__anonbadc99790502

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 382 · function

```
SSkeletonTree::BindCommands::__anonbadc99790502()
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает GetDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering
```

<a id="sym-1101242"></a>

## SSkeletonTree::BindCommands::__anonbadc99790602

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 386 · function

```
SSkeletonTree::BindCommands::__anonbadc99790602()
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this]
386 Записывает в GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering значение !GetDefault<UPersonaOptions>()->bHideParentsWhenFiltering
```

<a id="sym-1101243"></a>

## SSkeletonTree::BindCommands::__anonbadc99790702

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 388 · function

```
SSkeletonTree::BindCommands::__anonbadc99790702()
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Возвращает GetDefault<UPersonaOptions>()->bHideParentsWhenFiltering
```

<a id="sym-1101244"></a>

## SSkeletonTree::BindCommands::__anonbadc99790802

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 392 · function

```
SSkeletonTree::BindCommands::__anonbadc99790802()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [this]
392 Записывает в GetMutableDefault<UPersonaOptions>()->bShowBoneIndexes значение !GetDefault<UPersonaOptions>()->bShowBoneIndexes
```

<a id="sym-1101245"></a>

## SSkeletonTree::BindCommands::__anonbadc99790902

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 394 · function

```
SSkeletonTree::BindCommands::__anonbadc99790902()
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — []
394 Возвращает GetDefault<UPersonaOptions>()->bShowBoneIndexes
```

<a id="sym-1101246"></a>

## SSkeletonTree::BindCommands::__anonbadc99790a02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 481 · function

```
SSkeletonTree::BindCommands::__anonbadc99790a02()
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — [this]
481 Возвращает Builder->IsShowingBones() && bAllowSkeletonOperations
```

<a id="sym-1101247"></a>

## SSkeletonTree::BindCommands::__anonbadc99790b02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 488 · function

```
SSkeletonTree::BindCommands::__anonbadc99790b02()
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — [this]
488 Возвращает bShowDebugVisualizationOptions
```

<a id="sym-1101248"></a>

## SSkeletonTree::MakeTreeRowWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 599 · function

```
TSharedRef<ITableRow> SSkeletonTree::MakeTreeRowWidget(TSharedPtr<ISkeletonTreeItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 599–604

```
601 Вызывает check( InInfo.IsValid() )
603 Возвращает InInfo->MakeTreeRowWidget(OwnerTable, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() { return FilterText; })))
```

<a id="sym-1101249"></a>

## SSkeletonTree::MakeTreeRowWidget::__anonbadc99790c02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 603 · function

```
SSkeletonTree::MakeTreeRowWidget::__anonbadc99790c02()
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [this]
603 Возвращает FilterText
```

<a id="sym-1101250"></a>

## SSkeletonTree::GetFilteredChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 606 · function

```
void SSkeletonTree::GetFilteredChildren(TSharedPtr<ISkeletonTreeItem> InInfo,TArray<TSharedPtr<ISkeletonTreeItem>> & OutChildren)
```

AST · строки 606–610

```
608 Вызывает check(InInfo.IsValid())
609 Записывает в OutChildren значение InInfo->GetFilteredChildren()
```

<a id="sym-1101251"></a>

## FScopedSavedSelection::FScopedSavedSelection

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 615 · function

```
FScopedSavedSelection::FScopedSavedSelection(TSharedPtr<SSkeletonTree> InSkeletonTree)
```

AST · строки 615–627

```
616 Инициализирует — : SkeletonTree(InSkeletonTree)
619 Если (SkeletonTree.IsValid() && InSkeletonTree->SkeletonTreeView.IsValid())
621   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = InSkeletonTree->SkeletonTreeView->GetSelectedItems();
622   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SelectedItem : SelectedItems)
624     Вызывает SavedSelections.Add({ SelectedItem->GetRowItemName(), SelectedItem->GetTypeName(), SelectedItem->GetObject() })
```

<a id="sym-1101252"></a>

## FScopedSavedSelection::~FScopedSavedSelection

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 629 · function

```
FScopedSavedSelection::~FScopedSavedSelection()
```

AST · строки 629–649

```
631 Если (SkeletonTree.IsValid() && SkeletonTree->SkeletonTreeView.IsValid())
634   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : SkeletonTree->LinearItems)
636     Если (Item->GetFilterResult() != ESkeletonTreeFilterResult::Hidden)
638       Перебор — for (FSavedSelection& SavedSelection : SavedSelections)
640         Если (Item->GetRowItemName() == SavedSelection.ItemName && Item->GetTypeName() == SavedSelection.ItemType && Item->GetObject() == SavedSelection.ItemObject)
642           Вызывает SkeletonTree->SkeletonTreeView->SetItemSelection(Item, true)
643           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1101253"></a>

## SSkeletonTree::CreateTreeColumns

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 668 · function

```
void SSkeletonTree::CreateTreeColumns()
```

AST с фрагментами · строки 668–763

```
670 Объявляет — TArray<FName> HiddenColumnsList;
671 Вызывает HiddenColumnsList.Add(ISkeletonTree::Columns::Retargeting)
672 Вызывает HiddenColumnsList.Add(ISkeletonTree::Columns::BlendProfile)
673 Вызывает HiddenColumnsList.Add(ISkeletonTree::Columns::DebugVisualization)
675 Объявляет — TSharedRef<SHeaderRow> TreeHeaderRow = SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList(HiddenColumnsList) + SHeaderRow::Column(ISkeletonTree::Columns::Name) .ShouldGenerateWidget(true) .DefaultLabel(LOCTEXT("SkeletonBoneNameLabel", "Name")) .FillWidth(0.5f) + SHeaderRow::Column(ISkeletonTree::Columns::Retargeting) .DefaultLabel(LOCTEXT("SkeletonBoneTranslationRetargetingLabel", "Translation Retargeting")) .FillWidth(0.25f) + SHeaderRow::Column(ISkeletonTree::Columns::DebugVisualization) .DefaultLabel(LOCTEXT("SkeletonBoneDebugVisualizationLabel", "Debug")) .FillWidth(0.25f) + SHeaderRow::Column(ISkeletonTree::Columns::BlendProfile) .DefaultLabel(LOCTEXT("BlendProfile", "Blend Profile")) .FillWidth(0.25f) .OnGetMenuContent(this, &SSkeletonTree::GetBlendProfileColumnMenuContent ) .HeaderContent() [ SNew(SBox) .HeightOverride(24.f) .HAlign(HAlign_Left) [ SAssignNew(BlendProfileHeader, SInlineEditableTextBlock) .Text_Lambda([this] () -> FText { FName CurrentProfile = BlendProfilePicker->GetSelectedBlendProfileName(); return (CurrentProfile != NAME_None) ? FText::FromName(CurrentProfile) : LOCTEXT("NoBlendProfile", "NoBlend"); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { if (bIsCreateNewBlendProfile) { BlendProfilePicker->OnCreateNewProfileComitted(InText, InCommitType, NewBlendProfileMode); bIsCreateNewBlendProfile = false; } else if(BlendProfilePicker->GetSelectedBlendProfileName() != NAME_None) { if (UBlendProfile* Profile = EditableSkeleton.Pin()->RenameBlendProfile(BlendProfilePicker->GetSelectedBlendProfileName(), FName(InText.ToString()))) { BlendProfilePicker->SetSelectedProfile(Profile); } } }) .OnVerifyTextChanged_Lambda([](const FText& InNewText, FText& OutErrorMessage) -> bool { return FName::IsValidXName(InNewText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage); }) .IsReadOnly(true) ] ];
733 Объявляет — FScopedSavedSelection ScopedSelection(SharedThis(this));
735 Записывает в SkeletonTreeView значение SNew(SSkeletonTreeView<TSharedPtr<ISkeletonTreeItem>>) .TreeItemsSource(&FilteredItems) .OnGenerateRow(this, &SSkeletonTree::MakeTreeRowWidget) .OnGetChildren(this, &SSkeletonTree::GetFilteredChildren) .OnContextMenuOpening(this, &SSkeletonTree::CreateContextMenu) .OnSelectionChanged(this, &SSkeletonTree::OnSelectionChanged) .OnIsSelectableOrNavigable(this, &SSkeletonTree::OnIsSelectableOrNavigable) .OnItemScrolledIntoView(this, &SSkeletonTree::OnItemScrolledIntoView) .OnMouseButtonDoubleClick(this, &SSkeletonTree::OnTreeDoubleClick) .OnSetExpansionRecursive(this, &SSkeletonTree::SetTreeItemExpansionRecursive) .HighlightParentNodesForSelection(true) .AllowInvisibleItemSelection(bAllowInvisibleItemSelection) .HeaderRow ( TreeHeaderRow )
752 Вызывает TreeHolder->ClearChildren()
753 Операция — TreeHolder->AddSlot() [ SNew(SScrollBorder, SkeletonTreeView.ToSharedRef()) [ SkeletonTreeView.ToSharedRef() ] ]
762 Вызывает CreateFromSkeleton()
```

<a id="sym-1101254"></a>

## SSkeletonTree::CreateTreeColumns::__anonbadc99790d02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 705 · function

```
FText SSkeletonTree::CreateTreeColumns::__anonbadc99790d02()
```

Лямбда AST · строки 705–708

```
704 Захват лямбды — [this]
706 Объявляет — FName CurrentProfile = BlendProfilePicker->GetSelectedBlendProfileName();
707 Возвращает (CurrentProfile != NAME_None) ? FText::FromName(CurrentProfile) : LOCTEXT("NoBlendProfile", "NoBlend")
```

<a id="sym-1101255"></a>

## SSkeletonTree::CreateTreeColumns::__anonbadc99790e02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 710 · function

```
SSkeletonTree::CreateTreeColumns::__anonbadc99790e02(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 710–723

```
709 Захват лямбды — [this]
711 Если (bIsCreateNewBlendProfile)
713   Вызывает BlendProfilePicker->OnCreateNewProfileComitted(InText, InCommitType, NewBlendProfileMode)
714   Записывает в bIsCreateNewBlendProfile значение false
716 Иначе
716   Если (BlendProfilePicker->GetSelectedBlendProfileName() != NAME_None)
718     Если (UBlendProfile* Profile = EditableSkeleton.Pin()->RenameBlendProfile(BlendProfilePicker->GetSelectedBlendProfileName(), FName(InText.ToString())))
720       Вызывает BlendProfilePicker->SetSelectedProfile(Profile)
```

<a id="sym-1101256"></a>

## SSkeletonTree::CreateTreeColumns::__anonbadc99790f02

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 725 · function

```
bool SSkeletonTree::CreateTreeColumns::__anonbadc99790f02(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST с фрагментами · строки 725–727

```
724 Захват лямбды — []
726 Возвращает FName::IsValidXName(InNewText.ToString(), INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage)
```

<a id="sym-1101257"></a>

## SSkeletonTree::CreateFromSkeleton

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 765 · function

```
void SSkeletonTree::CreateFromSkeleton()
```

AST · строки 765–781

```
767 Вызывает SkeletonTreeView->StoreSparseItemInfos()
770 Объявляет — FScopedSavedSelection ScopedSelection(SharedThis(this));
772 Вызывает Items.Empty()
773 Вызывает LinearItems.Empty()
774 Вызывает FilteredItems.Empty()
776 Объявляет — FSkeletonTreeBuilderOutput Output(Items, LinearItems);
777 Вызывает Builder->Build(Output)
778 Вызывает ApplyFilter()
780 Вызывает SkeletonTreeView->RestoreSparseItemInfos(LinearItems)
```

<a id="sym-1101258"></a>

## SSkeletonTree::ApplyFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 783 · function

```
void SSkeletonTree::ApplyFilter()
```

AST · строки 783–809

```
785 Вызывает TextFilterPtr->SetFilterText(FilterText)
787 Вызывает FilteredItems.Empty()
789 Объявляет — FSkeletonTreeFilterArgs FilterArgs(!FilterText.IsEmpty() ? TextFilterPtr : nullptr);
790 Записывает в FilterArgs.bFlattenHierarchyOnFilter значение GetDefault<UPersonaOptions>()->bFlattenSkeletonHierarchyWhenFiltering
791 Вызывает Builder->Filter(FilterArgs, Items, FilteredItems)
793 Если (!FilterText.IsEmpty())
795   Перебор — for (TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
797     Если (Item->GetFilterResult() > ESkeletonTreeFilterResult::Hidden)
799       Вызывает SkeletonTreeView->SetItemExpansion(Item, true)
803 Иначе
805   Вызывает SetInitialExpansionState()
808 Вызывает HandleTreeRefresh()
```

<a id="sym-1101259"></a>

## SSkeletonTree::SetInitialExpansionState

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 811 · function

```
void SSkeletonTree::SetInitialExpansionState()
```

AST · строки 811–817

```
813 Перебор — for (TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
815   Вызывает SkeletonTreeView->SetItemExpansion(Item, Item->IsInitiallyExpanded())
```

<a id="sym-1101260"></a>

## SSkeletonTree::CreateContextMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 819 · function

```
TSharedPtr<SWidget> SSkeletonTree::CreateContextMenu()
```

AST · строки 819–1066

```
821 Объявляет — const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get();
823 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
824 Объявляет — FSkeletonTreeSelection BoneTreeSelection(SelectedItems);
826 Объявляет — const bool CloseAfterSelection = true;
827 Объявляет — FMenuBuilder MenuBuilder( CloseAfterSelection, UICommandList, Extenders );
829 Если (BoneTreeSelection.HasSelectedOfType<FSkeletonTreeAttachedAssetItem>() || BoneTreeSelection.HasSelectedOfType<FSkeletonTreeSocketItem>() || BoneTreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>())
831   Вызывает MenuBuilder.BeginSection("SkeletonTreeSelectedItemsActions", LOCTEXT( "SelectedActions", "Selected Item Actions" ) )
832   Вызывает MenuBuilder.AddMenuEntry( Actions.DeleteSelectedRows )
833   Вызывает MenuBuilder.EndSection()
837 Объявляет — const bool bNeedsBoneActionsHeading = BoneTreeSelection.HasSelectedOfType<FSkeletonTreeBoneItem>() || BoneTreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>();
839 Если (bNeedsBoneActionsHeading)
841   Вызывает MenuBuilder.BeginSection("SkeletonTreeBonesAction", LOCTEXT("BoneActions", "Selected Bone Actions"))
844 Объявляет — const bool bHasBoneSelected = BoneTreeSelection.HasSelectedOfType<FSkeletonTreeBoneItem>();
845 Объявляет — const bool bHasVirtualBoneSelected = BoneTreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>();
846 Если (bHasBoneSelected || bHasVirtualBoneSelected)
848   Вызывает MenuBuilder.AddMenuEntry(Actions.CopyBoneNames)
850   Если (bHasBoneSelected)
852     Вызывает MenuBuilder.AddMenuEntry(Actions.ResetBoneTransforms)
855   Если (BoneTreeSelection.IsSingleOfTypesSelected<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>() && bAllowSkeletonOperations)
857     Вызывает MenuBuilder.AddMenuEntry(Actions.AddSocket)
858     Вызывает MenuBuilder.AddMenuEntry(Actions.PasteSockets)
859     Вызывает MenuBuilder.AddMenuEntry(Actions.PasteSocketsToSelectedBone)
863 Если (bNeedsBoneActionsHeading)
865   Если (bAllowSkeletonOperations)
867     Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AddVirtualBone", "Add Virtual Bone"), LOCTEXT("AddVirtualBone_ToolTip", "Adds a virtual bone to the skeleton."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { TSharedRef<SBoneTreeMenu> MenuContent = SSkeletonTree::CreateVirtualBoneMenu(this); MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true); }))
876   Вызывает MenuBuilder.EndSection()
879 Если (bAllowSkeletonOperations)
881   Если (BoneTreeSelection.HasSelectedOfType<FSkeletonTreeBoneItem>())
883     Объявляет — UBlendProfile* const SelectedBlendProfile = BlendProfilePicker->GetSelectedBlendProfile();
884     Если (SelectedBlendProfile && BoneTreeSelection.IsSingleOfTypeSelected<FSkeletonTreeBoneItem>())
886       Объявляет — TSharedPtr<FSkeletonTreeBoneItem> BoneItem = BoneTreeSelection.GetSelectedItems<FSkeletonTreeBoneItem>()[0];
888       Объявляет — FName BoneName = BoneItem->GetAttachName();
889       Объявляет — const USkeleton& Skeleton = GetEditableSkeletonInternal()->GetSkeleton();
890       Объявляет — int32 BoneIndex = Skeleton.GetReferenceSkeleton().FindBoneIndex(BoneName);
892       Объявляет — float CurrentBlendScale = SelectedBlendProfile->GetBoneBlendScale(BoneIndex);
894       Вызывает MenuBuilder.BeginSection("SkeletonTreeBlendProfileScales", LOCTEXT("BlendProfileContextOptions", "Blend Profile"))
896       Объявляет — FUIAction RecursiveSetScales;
897       Записывает в RecursiveSetScales.ExecuteAction значение FExecuteAction::CreateSP(this, &SSkeletonTree::RecursiveSetBlendProfileScales, CurrentBlendScale)
899       Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("RecursiveSetBlendScales_Label", "Recursively Set Blend Scales To {0}"), FText::AsNumber(CurrentBlendScale)), LOCTEXT("RecursiveSetBlendScales_ToolTip", "Sets all child bones to use the same blend profile scale as the selected bone"), FSlateIcon(), RecursiveSetScales )
907       Вызывает MenuBuilder.EndSection()
910     Если (IsShowingAdvancedOptions() && bAllowSkeletonOperations)
912       Вызывает MenuBuilder.BeginSection("SkeletonTreeBoneTranslationRetargeting", LOCTEXT("BoneTranslationRetargetingHeader", "Bone Translation Retargeting"))
914       Объявляет — FUIAction RecursiveRetargetingSkeletonAction = FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneTranslationRetargetingModeRecursive, EBoneTranslationRetargetingMode::Skeleton));
915       Объявляет — FUIAction RecursiveRetargetingAnimationAction = FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneTranslationRetargetingModeRecursive, EBoneTranslationRetargetingMode::Animation));
916       Объявляет — FUIAction RecursiveRetargetingAnimationScaledAction = FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneTranslationRetargetingModeRecursive, EBoneTranslationRetargetingMode::AnimationScaled));
917       Объявляет — FUIAction RecursiveRetargetingAnimationRelativeAction = FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneTranslationRetargetingModeRecursive, EBoneTranslationRetargetingMode::AnimationRelative));
918       Объявляет — FUIAction RecursiveRetargetingOrientAndScaleAction = FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::SetBoneTranslationRetargetingModeRecursive, EBoneTranslationRetargetingMode::OrientAndScale));
920       Вызывает MenuBuilder.AddMenuEntry (LOCTEXT("SetTranslationRetargetingSkeletonChildrenAction", "Recursively Set Translation Retargeting Skeleton") , LOCTEXT("BoneTranslationRetargetingSkeletonToolTip", "Use translation from Skeleton.") , FSlateIcon() , RecursiveRetargetingSkeletonAction )
927       Вызывает MenuBuilder.AddMenuEntry (LOCTEXT("SetTranslationRetargetingAnimationChildrenAction", "Recursively Set Translation Retargeting Animation") , LOCTEXT("BoneTranslationRetargetingAnimationToolTip", "Use translation from animation.") , FSlateIcon() , RecursiveRetargetingAnimationAction )
934       Вызывает MenuBuilder.AddMenuEntry (LOCTEXT("SetTranslationRetargetingAnimationScaledChildrenAction", "Recursively Set Translation Retargeting AnimationScaled") , LOCTEXT("BoneTranslationRetargetingAnimationScaledToolTip", "Use translation from animation, scale length by Skeleton's proportions.") , FSlateIcon() , RecursiveRetargetingAnimationScaledAction )
941       Вызывает MenuBuilder.AddMenuEntry (LOCTEXT("SetTranslationRetargetingAnimationRelativeChildrenAction", "Recursively Set Translation Retargeting AnimationRelative") , LOCTEXT("BoneTranslationRetargetingAnimationRelativeToolTip", "Use relative translation from animation similar to an additive animation.") , FSlateIcon() , RecursiveRetargetingAnimationRelativeAction )
948       Вызывает MenuBuilder.AddMenuEntry (LOCTEXT("SetTranslationRetargetingOrientAndScaleChildrenAction", "Recursively Set Translation Retargeting OrientAndScale") , LOCTEXT("BoneTranslationRetargetingOrientAndScaleToolTip", "Orient And Scale Translation.") , FSlateIcon() , RecursiveRetargetingOrientAndScaleAction )
955       Вызывает MenuBuilder.EndSection()
960 Если (bAllowMeshOperations)
962   Вызывает MenuBuilder.BeginSection("SkeletonTreeBoneReductionForLOD", LOCTEXT("BoneReductionHeader", "LOD Bone Reduction"))
964   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SkeletonTreeBoneReductionForLOD_RemoveSelectedFromLOD", "Remove Selected..."), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SSkeletonTree::CreateMenuForBoneReduction, this, LastCachedLODForPreviewMeshComponent, true) )
970   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SkeletonTreeBoneReductionForLOD_RemoveChildrenFromLOD", "Remove Children..."), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SSkeletonTree::CreateMenuForBoneReduction, this, LastCachedLODForPreviewMeshComponent, false) )
976   Вызывает MenuBuilder.AddSeparator()
978   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SkeletonTreeBoneReductionForLOD_RemoveAllUnskinnedBones", "Remove All Unused") , LOCTEXT("SkeletonTreeBoneReductionForLOD_RemoveAllUnskinnedBonesTooltip", "Remove all bones that have no vertices weighted against them from LOD 0 and below. Parent bones, and parents of parents of needed bones will be kept.") , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(this, &SSkeletonTree::RemoveFromLOD, 0, EBoneReductionSelectionMode::AllUnusedBones, true)) )
985   Вызывает MenuBuilder.EndSection()
988 Если (bAllowSkeletonOperations)
990   Если (BoneTreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>())
992     Вызывает MenuBuilder.BeginSection("SkeletonTreeVirtualBoneActions", LOCTEXT("VirtualBoneActions", "Selected Virtual Bone Actions"))
994     Если (BoneTreeSelection.IsSingleOfTypeSelected<FSkeletonTreeVirtualBoneItem>())
996       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameVirtualBone_Label", "Rename Virtual Bone"), LOCTEXT("RenameVirtualBone_Tooltip", "Rename this virtual bone"))
999     Вызывает MenuBuilder.EndSection()
1002   Если (BoneTreeSelection.HasSelectedOfType<FSkeletonTreeSocketItem>())
1004     Вызывает MenuBuilder.BeginSection("SkeletonTreeSocketsActions", LOCTEXT( "SocketActions", "Selected Socket Actions" ) )
1006     Вызывает MenuBuilder.AddMenuEntry( Actions.CopySockets )
1008     Если (BoneTreeSelection.IsSingleOfTypeSelected<FSkeletonTreeSocketItem>())
1010       Вызывает MenuBuilder.AddMenuEntry( FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameSocket_Label", "Rename Socket"), LOCTEXT("RenameSocket_Tooltip", "Rename this socket") )
1012       Объявляет — TSharedPtr<FSkeletonTreeSocketItem> SocketItem = BoneTreeSelection.GetSelectedItems<FSkeletonTreeSocketItem>()[0];
1014       Если (SocketItem->IsSocketCustomized() && SocketItem->GetParentType() == ESocketParentType::Mesh && bAllowMeshOperations)
1016         Вызывает MenuBuilder.AddMenuEntry( Actions.RemoveMeshSocket )
1021       Если (SocketItem->CanCustomizeSocket() )
1023         Если (SocketItem->GetParentType() == ESocketParentType::Skeleton && bAllowMeshOperations)
1025           Вызывает MenuBuilder.AddMenuEntry( Actions.CreateMeshSocket )
1027         Иначе
1027           Если (SocketItem->GetParentType() == ESocketParentType::Mesh )
1030             Вызывает MenuBuilder.AddMenuEntry( Actions.PromoteSocketToSkeleton )
1035     Вызывает MenuBuilder.EndSection()
1039 Если (BoneTreeSelection.HasSelectedOfType<FSkeletonTreeBoneItem>() || BoneTreeSelection.HasSelectedOfType<FSkeletonTreeSocketItem>())
1041   Вызывает MenuBuilder.BeginSection("SkeletonTreeAttachedAssets", LOCTEXT( "AttachedAssetsActionsHeader", "Attached Assets Actions" ) )
1043   Если ( BoneTreeSelection.IsSingleItemSelected() )
1045     Вызывает MenuBuilder.AddSubMenu( LOCTEXT( "AttachNewAsset", "Add Preview Asset" ), LOCTEXT ( "AttachNewAsset_ToolTip", "Attaches an asset to this part of the skeleton. Assets can also be dragged onto the skeleton from a content browser to attach" ), FNewMenuDelegate::CreateSP( this, &SSkeletonTree::FillAttachAssetSubmenu, BoneTreeSelection.GetSingleSelectedItem() ) )
1050   Объявляет — FUIAction RemoveAllAttachedAssets = FUIAction( FExecuteAction::CreateSP( this, &SSkeletonTree::OnRemoveAllAssets ), FCanExecuteAction::CreateSP( this, &SSkeletonTree::CanRemoveAllAssets ));
1053   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT( "RemoveAllAttachedAssets", "Remove All Attached Assets" ), LOCTEXT ( "RemoveAllAttachedAssets_ToolTip", "Removes all the attached assets from the skeleton and mesh." ), FSlateIcon(), RemoveAllAttachedAssets )
1057   Вызывает MenuBuilder.EndSection()
1061 Вызывает MenuBuilder.BeginSection("SkeletonTreeContextMenu")
1062 Вызывает MenuBuilder.EndSection()
1065 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1101261"></a>

## SSkeletonTree::CreateContextMenu::__anonbadc99791002

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 870 · function

```
SSkeletonTree::CreateContextMenu::__anonbadc99791002(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 870–873

```
869 Захват лямбды — [this]
871 Объявляет — TSharedRef<SBoneTreeMenu> MenuContent = SSkeletonTree::CreateVirtualBoneMenu(this);
872 Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
```

<a id="sym-1101262"></a>

## GetSourceNameFromItem

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1068 · function

```
bool GetSourceNameFromItem(TSharedPtr<ISkeletonTreeItem> SourceBone,FName & OutName)
```

AST · строки 1068–1081

```
1070 Если (SourceBone->IsOfType<FSkeletonTreeBoneItem>())
1072   Записывает в OutName значение SourceBone->GetRowItemName()
1073   Возвращает true
1075 Если (SourceBone->IsOfType<FSkeletonTreeVirtualBoneItem>())
1077   Записывает в OutName значение SourceBone->GetRowItemName()
1078   Возвращает true
1080 Возвращает false
```

<a id="sym-1101263"></a>

## SSkeletonTree::CreateVirtualBoneMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1083 · function

```
TSharedRef<SBoneTreeMenu> SSkeletonTree::CreateVirtualBoneMenu(SSkeletonTree * InSkeletonTree)
```

AST · строки 1083–1101

```
1085 Объявляет — const TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = InSkeletonTree->GetSelectedItems();
1087 Объявляет — TSharedRef<SBoneTreeMenu> MenuContent = SNew(SBoneTreeMenu) .bShowVirtualBones(false) .Title(LOCTEXT("TargetBonePickerTitle", "Pick Target Bone...")) .OnBoneSelectionChanged(InSkeletonTree, &SSkeletonTree::OnVirtualTargetBonePicked, SelectedItems) .OnGetReferenceSkeleton(InSkeletonTree, &SSkeletonTree::OnGetReferenceSkeleton);
1093 Вызывает MenuContent->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [FilterTextBox = MenuContent->GetFilterTextWidget()](double, float) { FSlateApplication::Get().SetKeyboardFocus(FilterTextBox); return EActiveTimerReturnType::Stop; }))
1100 Возвращает MenuContent
```

<a id="sym-1101264"></a>

## SSkeletonTree::CreateVirtualBoneMenu::__anonbadc99791102

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1095 · function

```
SSkeletonTree::CreateVirtualBoneMenu::__anonbadc99791102(double, float)
```

Лямбда AST · строки 1095–1098

```
1094 Захват лямбды — [FilterTextBox = MenuContent->GetFilterTextWidget()]
1096 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBox)
1097 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1101265"></a>

## SSkeletonTree::OnVirtualTargetBonePicked

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1103 · function

```
void SSkeletonTree::OnVirtualTargetBonePicked(FName TargetBoneName,TArray<TSharedPtr<ISkeletonTreeItem>> SourceBones)
```

AST · строки 1103–1155

```
1105 Вызывает FSlateApplication::Get().DismissAllMenus()
1107 Объявляет — TArray<FName> VirtualBoneNames;
1109 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& SourceBone : SourceBones)
1111   Объявляет — FName SourceBoneName;
1112   Если (GetSourceNameFromItem(SourceBone, SourceBoneName))
1114     Объявляет — FName NewVirtualBoneName;
1115     Если (!GetEditableSkeletonInternal()->HandleAddVirtualBone(SourceBoneName, TargetBoneName, NewVirtualBoneName))
1117       Вызывает UE_LOGF(LogAnimation, Log, "Could not create space switch bone from %ls to %ls, it already exists", *SourceBoneName.ToString(), *TargetBoneName.ToString())
1119     Иначе
1121       Вызывает VirtualBoneNames.Add(NewVirtualBoneName)
1126 Если (VirtualBoneNames.Num() > 0)
1128   Вызывает CreateFromSkeleton()
1129   Вызывает SkeletonTreeView->ClearSelection()
1131   Объявляет — TSharedPtr<ISkeletonTreeItem> LastItem;
1132   Перебор — for (TSharedPtr<ISkeletonTreeItem> SkeletonRow : LinearItems)
1134     Если (SkeletonRow->IsOfType<FSkeletonTreeVirtualBoneItem>())
1136       Записывает в LastItem значение SkeletonRow
1137       Объявляет — FName RowName = SkeletonRow->GetRowItemName();
1138       Перебор — for (const FName& VB : VirtualBoneNames)
1140         Если (RowName == VB)
1142           Вызывает SkeletonTreeView->SetItemSelection(SkeletonRow, true)
1143           Вызывает SkeletonTreeView->RequestScrollIntoView(SkeletonRow)
1144           Выходит из ближайшего цикла или switch — break;
1150   Если (LastItem.IsValid())
1152     Вызывает SkeletonTreeView->RequestScrollIntoView(LastItem)
```

<a id="sym-1101266"></a>

## SSkeletonTree::CreateMenuForBoneReduction

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1157 · function

```
void SSkeletonTree::CreateMenuForBoneReduction(FMenuBuilder & MenuBuilder,SSkeletonTree * Widget,int32 LODIndex,bool bIncludeSelected)
```

AST · строки 1157–1173

```
1159 Объявляет — const EBoneReductionSelectionMode SelectionMode = bIncludeSelected ? EBoneReductionSelectionMode::SelectedBones : EBoneReductionSelectionMode::ChildrenOfSelectedBones;
1160 Вызывает MenuBuilder.AddMenuEntry (FText::FromString(FString::Printf(TEXT("From LOD %d and below"), LODIndex)) , FText::FromString(FString::Printf(TEXT("Remove Selected %s from current LOD %d and all lower LODs"), (bIncludeSelected) ? TEXT("bones") : TEXT("children"), LODIndex)) , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(Widget, &SSkeletonTree::RemoveFromLOD, LODIndex, SelectionMode, true)) )
1167 Вызывает MenuBuilder.AddMenuEntry (FText::FromString(FString::Printf(TEXT("From LOD %d only"), LODIndex)) , FText::FromString(FString::Printf(TEXT("Remove selected %s from current LOD %d only"), (bIncludeSelected) ? TEXT("bones") : TEXT("children"), LODIndex)) , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(Widget, &SSkeletonTree::RemoveFromLOD, LODIndex, SelectionMode, false)) )
```

<a id="sym-1101267"></a>

## SSkeletonTree::SetBoneTranslationRetargetingModeRecursive

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1176 · function

```
void SSkeletonTree::SetBoneTranslationRetargetingModeRecursive(EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

AST · строки 1176–1187

```
1178 Объявляет — TArray<FName> BoneNames;
1179 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1180 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1181 Перебор — for (const TSharedPtr<FSkeletonTreeBoneItem>& Item : TreeSelection.GetSelectedItems<FSkeletonTreeBoneItem>())
1183   Вызывает BoneNames.Add(Item->GetRowItemName())
1186 Вызывает GetEditableSkeletonInternal()->SetBoneTranslationRetargetingModeRecursive(BoneNames, NewRetargetingMode)
```

<a id="sym-1101268"></a>

## SSkeletonTree::RemoveFromLOD

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1189 · function

```
void SSkeletonTree::RemoveFromLOD(int32 LODIndex,EBoneReductionSelectionMode SelectionMode,bool bIncludeBelowLODs)
```

AST · строки 1189–1255

```
1192 Если (!GetPreviewScene().IsValid())
1194   Завершает вызов без значения
1197 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
1198 Объявляет — USkeletalMesh* SkeletalMesh = PreviewMeshComponent->GetSkeletalMeshAsset();
1199 Если (!SkeletalMesh)
1201   Завершает вызов без значения
1205 Объявляет — const FText Message(LOCTEXT("RemoveBonesFromLODWarning", "This action can't be undone. Would you like to continue?"));
1206 Если (FMessageDialog::Open(EAppMsgType::YesNo, Message) == EAppReturnType::Yes)
1208   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1209   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1210   Объявляет — const FReferenceSkeleton& RefSkeleton = GetEditableSkeletonInternal()->GetSkeleton().GetReferenceSkeleton();
1212   Объявляет — IMeshBoneReductionModule& MeshBoneReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshBoneReductionModule>("MeshBoneReduction");
1213   Объявляет — IMeshBoneReduction& MeshBoneReduction = *MeshBoneReductionModule.GetMeshBoneReductionInterface();
1215   Объявляет — TArray<FName> BonesToRemove;
1216   Объявляет — TArray<FName> ForceKeepBones;
1218   Если (SelectionMode == EBoneReductionSelectionMode::AllUnusedBones)
1220     Вызывает MeshBoneReduction.BuildBonesToBeRemovedUsedBySkinWeights(SkeletalMesh, ForceKeepBones, BonesToRemove)
1222   Иначе
1224     Перебор — for (const TSharedPtr<FSkeletonTreeBoneItem>& Item : TreeSelection.GetSelectedItems<FSkeletonTreeBoneItem>())
1226       Объявляет — FName BoneName = Item->GetRowItemName();
1227       Объявляет — int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
1228       Если (BoneIndex != INDEX_NONE)
1230         Если (SelectionMode == EBoneReductionSelectionMode::SelectedBones)
1232           Вызывает BonesToRemove.AddUnique(BoneName)
1234         Иначе
1237           Цикл — for (int32 ChildIndex = BoneIndex + 1; ChildIndex < RefSkeleton.GetRawBoneNum(); ++ChildIndex)
1239             Если (RefSkeleton.GetParentIndex(ChildIndex) == BoneIndex)
1241               Объявляет — FName ChildBoneName = RefSkeleton.GetBoneName(ChildIndex);
1242               Вызывает BonesToRemove.AddUnique(ChildBoneName)
1250   Вызывает MeshBoneReduction.ReduceBoneCounts(SkeletalMesh, ForceKeepBones, BonesToRemove, LODIndex, bIncludeBelowLODs)
1253   Вызывает OnLODSwitched()
```

<a id="sym-1101269"></a>

## SSkeletonTree::OnCopyBoneNames

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1257 · function

```
void SSkeletonTree::OnCopyBoneNames()
```

AST · строки 1257–1280

```
1259 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1260 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1262 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedBones = TreeSelection.GetSelectedItemsOfTypes<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>();
1264 Если ( SelectedBones.Num() > 0 )
1266   Объявляет — bool bFirst = true;
1267   Объявляет — FString BoneNames;
1268   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : SelectedBones)
1270     Объявляет — FName BoneName = Item->GetRowItemName();
1271     Если (!bFirst)
1273       Обновляет BoneNames операцией += с "\r\n"
1275     Обновляет BoneNames операцией += с BoneName.ToString()
1276     Записывает в bFirst значение false
1278   Вызывает FPlatformApplicationMisc::ClipboardCopy( *BoneNames )
```

<a id="sym-1101270"></a>

## SSkeletonTree::OnResetBoneTransforms

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1282 · function

```
void SSkeletonTree::OnResetBoneTransforms(const bool bSelectedOnly)
```

AST · строки 1282–1337

```
1284 Если (GetPreviewScene().IsValid())
1286   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1287   Вызывает check(PreviewComponent)
1288   Объявляет — UAnimPreviewInstance* PreviewInstance = PreviewComponent->PreviewInstance;
1289   Вызывает check(PreviewInstance)
1291   Объявляет — const TArray<FAnimNode_ModifyBone>& ModifyBones = PreviewInstance->GetBoneControllers();
1292   Если (ModifyBones.IsEmpty())
1294     Завершает вызов без значения
1297   Если (!bSelectedOnly)
1299     Вызывает GEditor->BeginTransaction(LOCTEXT("SkeletonTree_ResetAllBonesTransforms", "Reset All Bone Transforms"))
1301     Вызывает PreviewInstance->SetFlags(RF_Transactional)
1302     Вызывает PreviewInstance->Modify()
1303     Вызывает PreviewInstance->ResetModifiedBone()
1305     Вызывает GEditor->EndTransaction()
1306     Завершает вызов без значения
1309   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1310   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1311   Объявляет — TArray<TSharedPtr<FSkeletonTreeBoneItem>> SelectedBones = TreeSelection.GetSelectedItems<FSkeletonTreeBoneItem>();
1312   Если (SelectedBones.Num() > 0)
1314     Объявляет — bool bModified = false;
1315     Вызывает GEditor->BeginTransaction(LOCTEXT("SkeletonTree_ResetBoneTransforms", "Reset Bone Transforms"))
1317     Перебор — for (const TSharedPtr<FSkeletonTreeBoneItem>& Item : SelectedBones)
1319       Объявляет — FName BoneName = Item->GetRowItemName();
1320       Объявляет — const FAnimNode_ModifyBone* ModifiedBone = PreviewInstance->FindModifiedBone(BoneName);
1321       Если (ModifiedBone != nullptr)
1323         Если (!bModified)
1325           Вызывает PreviewInstance->SetFlags(RF_Transactional)
1326           Вызывает PreviewInstance->Modify()
1327           Записывает в bModified значение true
1330         Вызывает PreviewInstance->RemoveBoneModification(BoneName)
1334     Вызывает GEditor->EndTransaction()
```

<a id="sym-1101271"></a>

## SSkeletonTree::OnCopySockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1339 · function

```
void SSkeletonTree::OnCopySockets() const
```

AST · строки 1339–1358

```
1341 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1342 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1343 Объявляет — TArray<TSharedPtr<FSkeletonTreeSocketItem>> SelectedSockets = TreeSelection.GetSelectedItems<FSkeletonTreeSocketItem>();
1344 Объявляет — int32 NumSocketsToCopy = SelectedSockets.Num();
1345 Если ( NumSocketsToCopy > 0 )
1347   Объявляет — FString SocketsDataString;
1349   Перебор — for (const TSharedPtr<FSkeletonTreeSocketItem>& Item : SelectedSockets)
1351     Обновляет SocketsDataString операцией += с SerializeSocketToString(Item->GetSocket(), Item->GetParentType())
1354   Объявляет — FString CopyString = FString::Printf( TEXT("%s\nNumSockets=%d\n%s"), *FEditableSkeleton::SocketCopyPasteHeader, NumSocketsToCopy, *SocketsDataString );
1356   Вызывает FPlatformApplicationMisc::ClipboardCopy( *CopyString )
```

<a id="sym-1101272"></a>

## SSkeletonTree::CanCopySockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1360 · function

```
bool SSkeletonTree::CanCopySockets() const
```

AST · строки 1360–1366

```
1362 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1363 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1364 Объявляет — TArray<TSharedPtr<FSkeletonTreeSocketItem>> SelectedSockets = TreeSelection.GetSelectedItems<FSkeletonTreeSocketItem>();
1365 Возвращает SelectedSockets.Num() > 0
```

<a id="sym-1101273"></a>

## SSkeletonTree::SerializeSocketToString

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1368 · function

```
FString SSkeletonTree::SerializeSocketToString(USkeletalMeshSocket * Socket,ESocketParentType ParentType) const
```

AST · строки 1368–1380

```
1370 Объявляет — FString SocketString;
1372 Обновляет SocketString операцией += с FString::Printf( TEXT( "IsOnSkeleton=%s\n" ), ParentType == ESocketParentType::Skeleton ? TEXT( "1" ) : TEXT( "0" ) )
1374 Объявляет — FStringOutputDevice Buffer;
1375 Объявляет — const FExportObjectInnerContext Context;
1376 Вызывает UExporter::ExportToOutputDevice( &Context, Socket, nullptr, Buffer, TEXT( "copy" ), 0, PPF_Copy, false )
1377 Обновляет SocketString операцией += с Buffer
1379 Возвращает SocketString
```

<a id="sym-1101274"></a>

## SSkeletonTree::OnPasteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1382 · function

```
void SSkeletonTree::OnPasteSockets(bool bPasteToSelectedBone)
```

AST · строки 1382–1396

```
1384 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1385 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1388 Если ( TreeSelection.IsSingleOfTypesSelected<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>())
1390   Объявляет — FName DestBoneName = bPasteToSelectedBone ? TreeSelection.GetSingleSelectedItem()->GetRowItemName() : NAME_None;
1391   Объявляет — USkeletalMesh* SkeletalMesh = GetPreviewScene().IsValid() ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
1392   Вызывает GetEditableSkeletonInternal()->HandlePasteSockets(DestBoneName, SkeletalMesh)
1394   Вызывает CreateFromSkeleton()
```

<a id="sym-1101275"></a>

## SSkeletonTree::CanPasteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1398 · function

```
bool SSkeletonTree::CanPasteSockets() const
```

AST · строки 1398–1409

```
1400 Если (SkeletonTreeView->GetNumItemsSelected() == 1)
1402   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1403   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1405   Возвращает TreeSelection.IsSingleOfTypesSelected<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>()
1408 Возвращает false
```

<a id="sym-1101276"></a>

## SSkeletonTree::OnAddSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1411 · function

```
void SSkeletonTree::OnAddSocket()
```

AST · строки 1411–1440

```
1414 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1415 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1418 Если (TreeSelection.IsSingleOfTypesSelected<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>())
1420   Объявляет — FName BoneName = TreeSelection.GetSingleSelectedItem()->GetRowItemName();
1421   Объявляет — USkeletalMeshSocket* NewSocket = GetEditableSkeletonInternal()->HandleAddSocket(BoneName);
1422   Вызывает CreateFromSkeleton()
1424   Объявляет — FSelectedSocketInfo SocketInfo(NewSocket, true);
1425   Вызывает SetSelectedSocket(SocketInfo)
1428   Перебор — for (TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
1430     Если (Item->IsOfType<FSkeletonTreeSocketItem>())
1432       Если (Item->GetRowItemName() == NewSocket->SocketName)
1434         Вызывает OnRenameSelected()
1435         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1101277"></a>

## SSkeletonTree::OnCustomizeSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1442 · function

```
void SSkeletonTree::OnCustomizeSocket()
```

AST · строки 1442–1456

```
1446 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1447 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1449 Если (TreeSelection.IsSingleOfTypeSelected<FSkeletonTreeSocketItem>())
1451   Объявляет — USkeletalMeshSocket* SocketToCustomize = StaticCastSharedPtr<FSkeletonTreeSocketItem>(TreeSelection.GetSingleSelectedItem())->GetSocket();
1452   Объявляет — USkeletalMesh* SkeletalMesh = GetPreviewScene().IsValid() ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
1453   Вызывает GetEditableSkeletonInternal()->HandleCustomizeSocket(SocketToCustomize, SkeletalMesh)
1454   Вызывает CreateFromSkeleton()
```

<a id="sym-1101278"></a>

## SSkeletonTree::OnPromoteSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1458 · function

```
void SSkeletonTree::OnPromoteSocket()
```

AST · строки 1458–1472

```
1462 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1463 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1466 Если (TreeSelection.IsSingleOfTypeSelected<FSkeletonTreeSocketItem>())
1468   Объявляет — USkeletalMeshSocket* SocketToPromote = StaticCastSharedPtr<FSkeletonTreeSocketItem>(TreeSelection.GetSingleSelectedItem())->GetSocket();
1469   Вызывает GetEditableSkeletonInternal()->HandlePromoteSocket(SocketToPromote)
1470   Вызывает CreateFromSkeleton()
```

<a id="sym-1101279"></a>

## SSkeletonTree::FillAttachAssetSubmenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1474 · function

```
void SSkeletonTree::FillAttachAssetSubmenu(FMenuBuilder & MenuBuilder,const TSharedPtr<ISkeletonTreeItem> TargetItem)
```

AST · строки 1474–1502

```
1476 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1478 Объявляет — TArray<UClass*> FilterClasses = FComponentAssetBrokerage::GetSupportedAssets(USceneComponent::StaticClass());
1481 Вызывает FilterClasses.RemoveSingleSwap(UBlueprint::StaticClass(), EAllowShrinking::No)
1482 Вызывает FilterClasses.RemoveSingleSwap(USoundBase::StaticClass(), EAllowShrinking::No)
1484 Объявляет — FAssetPickerConfig AssetPickerConfig;
1485 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
1487 Цикл — for(int i = 0; i < FilterClasses.Num(); ++i)
1489   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FilterClasses[i]->GetClassPathName())
1493 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSkeletonTree::OnAssetSelectedFromPicker, TargetItem)
1495 Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .WidthOverride(384.f) .HeightOverride(500.f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ];
1501 Вызывает MenuBuilder.AddWidget( MenuContent, FText::GetEmpty(), true)
```

<a id="sym-1101280"></a>

## SSkeletonTree::OnAssetSelectedFromPicker

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1504 · function

```
void SSkeletonTree::OnAssetSelectedFromPicker(const FAssetData & AssetData,const TSharedPtr<ISkeletonTreeItem> TargetItem)
```

AST · строки 1504–1511

```
1506 Вызывает FSlateApplication::Get().DismissAllMenus()
1507 Объявляет — TArray<FAssetData> Assets;
1508 Вызывает Assets.Add(AssetData)
1510 Вызывает AttachAssets(TargetItem.ToSharedRef(), Assets)
```

<a id="sym-1101281"></a>

## SSkeletonTree::OnRemoveAllAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1513 · function

```
void SSkeletonTree::OnRemoveAllAssets()
```

AST · строки 1513–1518

```
1515 Вызывает GetEditableSkeletonInternal()->HandleRemoveAllAssets(GetPreviewScene())
1517 Вызывает CreateFromSkeleton()
```

<a id="sym-1101282"></a>

## SSkeletonTree::CanRemoveAllAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1520 · function

```
bool SSkeletonTree::CanRemoveAllAssets() const
```

AST · строки 1520–1528

```
1522 Объявляет — USkeletalMesh* SkeletalMesh = GetPreviewScene().IsValid() ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
1524 Объявляет — const bool bHasPreviewAttachedObjects = GetEditableSkeletonInternal()->GetSkeleton().PreviewAttachedAssetContainer.Num() > 0;
1525 Объявляет — const bool bHasMeshPreviewAttachedObjects = ( SkeletalMesh && SkeletalMesh->GetPreviewAttachedAssetContainer().Num() );
1527 Возвращает bHasPreviewAttachedObjects || bHasMeshPreviewAttachedObjects
```

<a id="sym-1101283"></a>

## SSkeletonTree::CanRenameSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1530 · function

```
bool SSkeletonTree::CanRenameSelected() const
```

AST · строки 1530–1535

```
1532 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1534 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->CanRenameItem()
```

<a id="sym-1101284"></a>

## SSkeletonTree::OnRenameSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1537 · function

```
void SSkeletonTree::OnRenameSelected()
```

AST · строки 1537–1546

```
1539 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1541 Если (SelectedItems.Num() == 1 && SelectedItems[0]->CanRenameItem())
1543   Вызывает SkeletonTreeView->RequestScrollIntoView(SelectedItems[0])
1544   Записывает в DeferredRenameRequest значение SelectedItems[0]
```

<a id="sym-1101285"></a>

## SSkeletonTree::OnIsSelectableOrNavigable

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1548 · function

```
bool SSkeletonTree::OnIsSelectableOrNavigable(TSharedPtr<class ISkeletonTreeItem> InItem) const
```

AST · строки 1548–1551

```
1550 Возвращает InItem && InItem->GetFilterResult() == ESkeletonTreeFilterResult::Shown
```

<a id="sym-1101286"></a>

## SSkeletonTree::OnSelectionChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1553 · function

```
void SSkeletonTree::OnSelectionChanged(TSharedPtr<ISkeletonTreeItem> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 1553–1637

```
1555 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
1557 Если ( Selection.IsValid() )
1560   Перебор — for (TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
1562     Если (Item->IsOfType<FSkeletonTreeBoneItem>())
1564       Вызывает StaticCastSharedPtr<FSkeletonTreeBoneItem>(Item)->EnableBoneProxyTick(false)
1566     Иначе
1566       Если (Item->IsOfType<FSkeletonTreeVirtualBoneItem>())
1568         Вызывает StaticCastSharedPtr<FSkeletonTreeVirtualBoneItem>(Item)->EnableBoneProxyTick(false)
1573   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
1575   Если (GetPreviewScene().IsValid())
1577     Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1578     Если (TreeSelection.SelectedItems.Num() > 0 && PreviewComponent)
1581       Перебор — for (TSharedPtr<ISkeletonTreeItem> Item : TreeSelection.SelectedItems)
1583         Если ((Item->IsOfType<FSkeletonTreeBoneItem>() || Item->IsOfType<FSkeletonTreeVirtualBoneItem>()))
1586           Если (Item->IsOfType<FSkeletonTreeBoneItem>())
1588             Вызывает StaticCastSharedPtr<FSkeletonTreeBoneItem>(Item)->EnableBoneProxyTick(true)
1590           Иначе
1590             Если (Item->IsOfType<FSkeletonTreeVirtualBoneItem>())
1592               Вызывает StaticCastSharedPtr<FSkeletonTreeVirtualBoneItem>(Item)->EnableBoneProxyTick(true)
1596           Если (SelectInfo != ESelectInfo::Direct)
1598             Объявляет — FName BoneName = Item->GetRowItemName();
1601             Объявляет — int32 BoneIndex = PreviewComponent->GetBoneIndex(BoneName);
1602             Если (BoneIndex != INDEX_NONE)
1604               Вызывает GetPreviewScene()->SetSelectedBone(BoneName, SelectInfo)
1605               Выходит из ближайшего цикла или switch — break;
1610         Иначе
1610           Если (SelectInfo != ESelectInfo::Direct && Item->IsOfType<FSkeletonTreeSocketItem>())
1612             Объявляет — TSharedPtr<FSkeletonTreeSocketItem> SocketItem = StaticCastSharedPtr<FSkeletonTreeSocketItem>(Item);
1613             Объявляет — USkeletalMeshSocket* Socket = SocketItem->GetSocket();
1614             Объявляет — FSelectedSocketInfo SocketInfo(Socket, SocketItem->GetParentType() == ESocketParentType::Skeleton);
1615             Вызывает GetPreviewScene()->SetSelectedSocket(SocketInfo)
1617           Иначе
1617             Если (Item->IsOfType<FSkeletonTreeAttachedAssetItem>())
1619               Вызывает GetPreviewScene()->DeselectAll()
1622       Вызывает PreviewComponent->PostInitMeshObject(PreviewComponent->MeshObject)
1626 Иначе
1628   Если (GetPreviewScene().IsValid())
1631     Вызывает GetPreviewScene()->DeselectAll()
1635 Объявляет — TArrayView<TSharedPtr<ISkeletonTreeItem>> ArrayView(SelectedItems);
1636 Вызывает OnSelectionChangedMulticast.Broadcast(ArrayView, SelectInfo)
```

<a id="sym-1101287"></a>

## SSkeletonTree::AttachAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1639 · function

```
void SSkeletonTree::AttachAssets(const TSharedRef<ISkeletonTreeItem> & TargetItem,const TArray<FAssetData> & AssetData)
```

AST · строки 1639–1668

```
1641 Объявляет — bool bAllAssetWereLoaded = true;
1642 Объявляет — TArray<UObject*> DroppedObjects;
1643 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetData.Num(); ++AssetIdx)
1645   Объявляет — UObject* Object = AssetData[AssetIdx].GetAsset();
1646   Если ( Object != NULL )
1648     Если (FComponentAssetBrokerage::GetPrimaryComponentForAsset(Object->GetClass()) != nullptr)
1650       Вызывает DroppedObjects.Add(Object)
1653   Иначе
1655     Записывает в bAllAssetWereLoaded значение false
1659 Если (bAllAssetWereLoaded)
1661   Объявляет — FName AttachToName = TargetItem->GetAttachName();
1662   Объявляет — bool bAttachToMesh = TargetItem->IsOfType<FSkeletonTreeSocketItem>() && StaticCastSharedRef<FSkeletonTreeSocketItem>(TargetItem)->GetParentType() == ESocketParentType::Mesh;
1665   Вызывает GetEditableSkeletonInternal()->HandleAttachAssets(DroppedObjects, AttachToName, bAttachToMesh, GetPreviewScene())
1666   Вызывает CreateFromSkeleton()
```

<a id="sym-1101288"></a>

## SSkeletonTree::OnItemScrolledIntoView

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1670 · function

```
void SSkeletonTree::OnItemScrolledIntoView(TSharedPtr<ISkeletonTreeItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 1670–1677

```
1672 Если (DeferredRenameRequest.IsValid())
1674   Вызывает DeferredRenameRequest->RequestRename()
1675   Вызывает DeferredRenameRequest.Reset()
```

<a id="sym-1101289"></a>

## SSkeletonTree::OnTreeDoubleClick

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1679 · function

```
void SSkeletonTree::OnTreeDoubleClick(TSharedPtr<ISkeletonTreeItem> InItem)
```

Передаёт управление InItem->OnItemDoubleClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1679–1682

```
1681 Вызывает InItem->OnItemDoubleClicked()
```

<a id="sym-1101290"></a>

## SSkeletonTree::SetTreeItemExpansionRecursive

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1684 · function

```
void SSkeletonTree::SetTreeItemExpansionRecursive(TSharedPtr<ISkeletonTreeItem> TreeItem,bool bInExpansionState) const
```

AST · строки 1684–1693

```
1686 Вызывает SkeletonTreeView->SetItemExpansion(TreeItem, bInExpansionState)
1689 Цикл — for (auto It = TreeItem->GetChildren().CreateIterator(); It; ++It)
1691   Вызывает SetTreeItemExpansionRecursive(*It, bInExpansionState)
```

<a id="sym-1101291"></a>

## SSkeletonTree::PostUndo

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1695 · function

```
void SSkeletonTree::PostUndo(bool bSuccess)
```

AST · строки 1695–1700

```
1698 Вызывает CreateFromSkeleton()
1699 Вызывает HandleTreeRefresh()
```

<a id="sym-1101292"></a>

## SSkeletonTree::PostRedo

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1702 · function

```
void SSkeletonTree::PostRedo(bool bSuccess)
```

AST · строки 1702–1707

```
1705 Вызывает CreateFromSkeleton()
1706 Вызывает HandleTreeRefresh()
```

<a id="sym-1101293"></a>

## SSkeletonTree::OnFilterTextChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1709 · function

```
void SSkeletonTree::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 1709–1714

```
1711 Записывает в FilterText значение SearchText
1713 Вызывает ApplyFilter()
```

<a id="sym-1101294"></a>

## SSkeletonTree::HandlePackageReloaded

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1716 · function

```
void SSkeletonTree::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 1716–1731

```
1718 Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
1720   Перебор — for (const auto& RepointedObjectPair : InPackageReloadedEvent->GetRepointedObjects())
1722     Если (USkeleton* NewObject = Cast<USkeleton>(RepointedObjectPair.Value))
1724       Если (&GetEditableSkeletonInternal()->GetSkeleton() == NewObject)
1726         Вызывает Refresh()
```

<a id="sym-1101295"></a>

## SSkeletonTree::GetBlendProfileColumnMenuContent

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1733 · function

```
TSharedRef<SWidget> SSkeletonTree::GetBlendProfileColumnMenuContent()
```

AST · строки 1733–1741

```
1735 Объявляет — FToolMenuContext MenuContext(UICommandList, Extenders);
1736 Объявляет — USkeletonTreeMenuContext* SkeletonTreeMenuContext = NewObject<USkeletonTreeMenuContext>();
1737 Записывает в SkeletonTreeMenuContext->SkeletonTree значение SharedThis(this)
1738 Вызывает MenuContext.AddObject(SkeletonTreeMenuContext)
1740 Возвращает UToolMenus::Get()->GenerateWidget("SkeletonTree.BlendProfilesMenu", MenuContext)
```

<a id="sym-1101296"></a>

## SSkeletonTree::ExpandTreeOnSelection

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1743 · function

```
void SSkeletonTree::ExpandTreeOnSelection(TSharedPtr<ISkeletonTreeItem> RowToExpand,bool bForce)
```

AST · строки 1743–1754

```
1745 Если (GetDefault<UPersonaOptions>()->bExpandTreeOnSelection || bForce)
1747   Записывает в RowToExpand значение RowToExpand->GetParent()
1748   Цикл с условием — while(RowToExpand.IsValid())
1750     Вызывает SkeletonTreeView->SetItemExpansion(RowToExpand, true)
1751     Записывает в RowToExpand значение RowToExpand->GetParent()
```

<a id="sym-1101297"></a>

## SSkeletonTree::RegisterBlendProfileMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1756 · function

```
void SSkeletonTree::RegisterBlendProfileMenu()
```

AST · строки 1756–1773

```
1758 Объявляет — const FName MenuName("SkeletonTree.BlendProfilesMenu");
1759 Если (UToolMenus::Get()->IsMenuRegistered(MenuName))
1761   Завершает вызов без значения
1764 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
1766 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
1768 Вызывает Menu->AddDynamicSection(NAME_None, FNewSectionConstructChoice(FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { CreateBlendProfileMenu(InMenu); })))
```

<a id="sym-1101298"></a>

## SSkeletonTree::RegisterBlendProfileMenu::__anonbadc99791202

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1770 · function

```
SSkeletonTree::RegisterBlendProfileMenu::__anonbadc99791202(UToolMenu* InMenu)
```

Лямбда AST · строки 1770–1772

```
1769 Захват лямбды — []
1771 Вызывает CreateBlendProfileMenu(InMenu)
```

<a id="sym-1101299"></a>

## SSkeletonTree::CreateBlendProfileMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1775 · function

```
void SSkeletonTree::CreateBlendProfileMenu(UToolMenu * InMenu)
```

AST · строки 1775–1870

```
1777 Объявляет — USkeletonTreeMenuContext* MenuContext = InMenu->Context.FindContext<USkeletonTreeMenuContext>();
1778 Если (MenuContext == nullptr)
1780   Завершает вызов без значения
1783 Объявляет — TSharedPtr<SSkeletonTree> SkeletonTree = MenuContext->SkeletonTree.Pin();
1784 Если (!SkeletonTree.IsValid())
1786   Завершает вызов без значения
1789 Объявляет — const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get();
1791 Объявляет — static const FName BlendProfileSectionNames[] { TEXT("BlendProfileTimeActions"), TEXT("BlendProfileWeightActions"), TEXT("BlendMaskActions") };
1798 Вызывает InMenu->AddSection(BlendProfileSectionNames[0], LOCTEXT("BlendProfilesTime", "Blend Profiles - Time"))
1799 Вызывает InMenu->AddSection(BlendProfileSectionNames[1], LOCTEXT("BlendProfilesWeight", "Blend Profiles - Weight"))
1800 Вызывает InMenu->AddSection(BlendProfileSectionNames[2], LOCTEXT("BlendProfiles", "Blend Masks"))
1801 Объявляет — FToolMenuSection* BlendProfileSections[] = { InMenu->FindSection(BlendProfileSectionNames[0]), InMenu->FindSection(BlendProfileSectionNames[1]), InMenu->FindSection(BlendProfileSectionNames[2]) };
1808 Объявляет — static const FText SelectBlendProfileToolTipText = LOCTEXT("SelectBlendProfileTooltip", "Select this blend profile for editing.");
1809 Объявляет — static const FText SelectBlendMaskToolTipText = LOCTEXT("SelectBlendMaskTooltip", "Select this blend mask for editing.");
1810 Объявляет — static const FText SelectBlendProfileToolTipTexts[] = { SelectBlendProfileToolTipText, SelectBlendProfileToolTipText, SelectBlendMaskToolTipText };
1817 Объявляет — UEnum* ModeEnum = StaticEnum<EBlendProfileMode>();
1818 Вызывает check(ModeEnum)
1820 Перебор — for (UBlendProfile* Profile : SkeletonTree->GetEditableSkeletonInternal()->GetBlendProfiles())
1822   Если (Profile)
1824     Объявляет — int32 EnumIndex = ModeEnum->GetIndexByValue((int64)Profile->GetMode());
1825     Вызывает BlendProfileSections[EnumIndex]->AddMenuEntry( Profile->GetFName(), FText::FromName(Profile->GetFName()), SelectBlendProfileToolTipTexts[EnumIndex], FSlateIcon(), FToolUIActionChoice( FUIAction( FExecuteAction::CreateSP(SkeletonTree->BlendProfilePicker.ToSharedRef(), &SBlendProfilePicker::SetSelectedProfile, Profile, true), FCanExecuteAction(), FIsActionChecked::CreateSP(SkeletonTree.Get(), &SSkeletonTree::IsBlendProfileSelected, Profile->GetFName()) ) ), EUserInterfaceActionType::RadioButton )
1842 Если (SkeletonTree->BlendProfilePicker->GetSelectedBlendProfileName() != NAME_None)
1844   Объявляет — FToolMenuSection& EditSection = InMenu->AddSection(TEXT("BlendProfileEdit"), LOCTEXT("EditBlendProfilesSection", "Edit"));
1846   Вызывает EditSection.AddMenuEntry( "ClearBlendProfile", LOCTEXT("Clear", "Clear Selected"), LOCTEXT("Clear_ToolTip", "Clear the selected blend profile/mask."), FSlateIcon(), FToolUIActionChoice(FUIAction(FExecuteAction::CreateSP(SkeletonTree->BlendProfilePicker.ToSharedRef(), &SBlendProfilePicker::OnClearSelection))))
1853   Вызывает EditSection.AddMenuEntry( Actions.RenameBlendProfile, FText::Format(LOCTEXT("RenameBlendProfileLabel", "Rename {0}"), FText::FromName(SkeletonTree->BlendProfilePicker->GetSelectedBlendProfileName())))
1858   Вызывает EditSection.AddMenuEntry( Actions.DeleteCurrentBlendProfile, FText::Format(LOCTEXT("DeleteBlendProfileLabel", "Delete {0}"), FText::FromName(SkeletonTree->BlendProfilePicker->GetSelectedBlendProfileName())))
1865 Объявляет — FToolMenuSection& NewSection = InMenu->AddSection(TEXT("BlendProfileNew"), LOCTEXT("NewBlendProfiles", "New"));
1866 Вызывает NewSection.AddMenuEntry(Actions.CreateTimeBlendProfile)
1867 Вызывает NewSection.AddMenuEntry(Actions.CreateWeightBlendProfile)
1868 Вызывает NewSection.AddMenuEntry(Actions.CreateBlendMask)
```

<a id="sym-1101300"></a>

## SSkeletonTree::OnCreateBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1872 · function

```
void SSkeletonTree::OnCreateBlendProfile(const EBlendProfileMode InMode)
```

AST · строки 1872–1885

```
1875 Вызывает BlendProfilePicker->OnClearSelection()
1876 Вызывает SkeletonTreeView->GetHeaderRow()->SetShowGeneratedColumn(ISkeletonTree::Columns::BlendProfile)
1879 Записывает в NewBlendProfileMode значение InMode
1882 Вызывает BlendProfileHeader->SetReadOnly(false)
1883 Вызывает BlendProfileHeader->EnterEditingMode()
1884 Записывает в bIsCreateNewBlendProfile значение true
```

<a id="sym-1101301"></a>

## SSkeletonTree::OnDeleteCurrentBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1887 · function

```
void SSkeletonTree::OnDeleteCurrentBlendProfile()
```

AST · строки 1887–1891

```
1889 Вызывает GetEditableSkeletonInternal()->RemoveBlendProfile(BlendProfilePicker->GetSelectedBlendProfile())
1890 Вызывает BlendProfilePicker->OnClearSelection()
```

<a id="sym-1101302"></a>

## SSkeletonTree::OnRenameBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1893 · function

```
void SSkeletonTree::OnRenameBlendProfile()
```

AST · строки 1893–1898

```
1896 Вызывает BlendProfileHeader->SetReadOnly(false)
1897 Вызывает BlendProfileHeader->EnterEditingMode()
```

<a id="sym-1101303"></a>

## SSkeletonTree::IsBlendProfileSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1900 · function

```
bool SSkeletonTree::IsBlendProfileSelected(FName ProfileName) const
```

AST · строки 1900–1903

```
1902 Возвращает BlendProfilePicker->GetSelectedBlendProfileName() == ProfileName
```

<a id="sym-1101304"></a>

## SSkeletonTree::Refresh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1905 · function

```
void SSkeletonTree::Refresh()
```

Передаёт управление CreateFromSkeleton без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1905–1908

```
1907 Вызывает CreateFromSkeleton()
```

<a id="sym-1101305"></a>

## SSkeletonTree::RefreshFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1910 · function

```
void SSkeletonTree::RefreshFilter()
```

Передаёт управление ApplyFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1910–1913

```
1912 Вызывает ApplyFilter()
```

<a id="sym-1101306"></a>

## SSkeletonTree::SetSkeletalMesh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1915 · function

```
void SSkeletonTree::SetSkeletalMesh(USkeletalMesh * NewSkeletalMesh)
```

AST · строки 1915–1923

```
1917 Если (GetPreviewScene().IsValid())
1919   Вызывает GetPreviewScene()->SetPreviewMesh(NewSkeletalMesh)
1922 Вызывает CreateFromSkeleton()
```

<a id="sym-1101307"></a>

## SSkeletonTree::SetSelectedSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1925 · function

```
void SSkeletonTree::SetSelectedSocket(const FSelectedSocketInfo & SocketInfo)
```

AST · строки 1925–1944

```
1927 Если (!bSelecting)
1929   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
1932   Цикл — for (auto SkeletonRowIt = LinearItems.CreateConstIterator(); SkeletonRowIt; ++SkeletonRowIt)
1934     Объявляет — TSharedPtr<ISkeletonTreeItem> SkeletonRow = *(SkeletonRowIt);
1936     Если (SkeletonRow->GetFilterResult() != ESkeletonTreeFilterResult::Hidden && SkeletonRow->IsOfType<FSkeletonTreeSocketItem>() && StaticCastSharedPtr<FSkeletonTreeSocketItem>(SkeletonRow)->GetSocket() == SocketInfo.Socket)
1938       Вызывает SkeletonTreeView->SetItemSelection(SkeletonRow, true)
1939       Вызывает ExpandTreeOnSelection(SkeletonRow)
1940       Вызывает SkeletonTreeView->RequestScrollIntoView(SkeletonRow)
```

<a id="sym-1101308"></a>

## SSkeletonTree::SetSelectedBone

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1946 · function

```
void SSkeletonTree::SetSelectedBone(const FName & BoneName,ESelectInfo::Type InSelectInfo)
```

AST · строки 1946–1965

```
1948 Если (!bSelecting)
1950   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
1953   Цикл — for (auto SkeletonRowIt = LinearItems.CreateConstIterator(); SkeletonRowIt; ++SkeletonRowIt)
1955     Объявляет — TSharedPtr<ISkeletonTreeItem> SkeletonRow = *(SkeletonRowIt);
1957     Если (SkeletonRow->GetFilterResult() != ESkeletonTreeFilterResult::Hidden && (SkeletonRow->IsOfType<FSkeletonTreeBoneItem>() || SkeletonRow->IsOfType<FSkeletonTreeVirtualBoneItem>()) && SkeletonRow->GetRowItemName() == BoneName)
1959       Вызывает SkeletonTreeView->SetItemSelection(SkeletonRow, true, InSelectInfo)
1960       Вызывает ExpandTreeOnSelection(SkeletonRow)
1961       Вызывает SkeletonTreeView->RequestScrollIntoView(SkeletonRow)
```

<a id="sym-1101309"></a>

## SSkeletonTree::SetSelectedBones

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1967 · function

```
void SSkeletonTree::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

AST · строки 1967–2003

```
1969 Если (InBoneNames.IsEmpty())
1971   Завершает вызов без значения
1974 Если (!bSelecting)
1976   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
1978   Объявляет — const TArray<TSharedPtr<ISkeletonTreeItem>> SkeletonTreeItems = LinearItems.FilterByPredicate([&InBoneNames](const TSharedPtr<ISkeletonTreeItem>& SkeletonRow) { if (SkeletonRow->GetFilterResult() == ESkeletonTreeFilterResult::Hidden) { return false; } if (SkeletonRow->IsOfType<FSkeletonTreeBoneItem>() || SkeletonRow->IsOfType<FSkeletonTreeVirtualBoneItem>()) { return InBoneNames.Contains(SkeletonRow->GetRowItemName()); } return false; });
1993   Если (SkeletonTreeItems.IsEmpty())
1995     Завершает вызов без значения
1998   Вызывает ExpandTreeOnSelection(SkeletonTreeItems[0])
1999   Объявляет — constexpr bool bSelected = true;
2000   Вызывает SkeletonTreeView->SetItemSelection(SkeletonTreeItems, bSelected, InSelectInfo)
2001   Вызывает SkeletonTreeView->RequestScrollIntoView(SkeletonTreeItems[0])
```

<a id="sym-1101310"></a>

## SSkeletonTree::SetSelectedBones::__anonbadc99791302

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 1979 · function

```
SSkeletonTree::SetSelectedBones::__anonbadc99791302(const TSharedPtr<ISkeletonTreeItem>& SkeletonRow)
```

Лямбда AST · строки 1979–1991

```
1978 Захват лямбды — [&InBoneNames]
1980 Если (SkeletonRow->GetFilterResult() == ESkeletonTreeFilterResult::Hidden)
1982   Возвращает false
1985 Если (SkeletonRow->IsOfType<FSkeletonTreeBoneItem>() || SkeletonRow->IsOfType<FSkeletonTreeVirtualBoneItem>())
1987   Возвращает InBoneNames.Contains(SkeletonRow->GetRowItemName())
1990 Возвращает false
```

<a id="sym-1101311"></a>

## SSkeletonTree::DeselectAll

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2005 · function

```
void SSkeletonTree::DeselectAll()
```

AST · строки 2005–2012

```
2007 Если (!bSelecting)
2009   Объявляет — TGuardValue<bool> RecursionGuard(bSelecting, true);
2010   Вызывает SkeletonTreeView->ClearSelection()
```

<a id="sym-1101312"></a>

## SSkeletonTree::GetSelectedItems

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2014 · function

```
TArray<TSharedPtr<ISkeletonTreeItem>> SSkeletonTree::GetSelectedItems() const
```

Возвращает результат SkeletonTreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2014–2017

```
2016 Возвращает SkeletonTreeView->GetSelectedItems()
```

<a id="sym-1101313"></a>

## SSkeletonTree::NotifyUser

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2019 · function

```
void SSkeletonTree::NotifyUser(FNotificationInfo & NotificationInfo)
```

AST · строки 2019–2026

```
2021 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification( NotificationInfo );
2022 Если ( Notification.IsValid() )
2024   Вызывает Notification->SetCompletionState( SNotificationItem::CS_Fail )
```

<a id="sym-1101314"></a>

## SSkeletonTree::RegisterNewMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2028 · function

```
void SSkeletonTree::RegisterNewMenu()
```

AST · строки 2028–2105

```
2030 Объявляет — const FName MenuName("SkeletonTree.NewMenu");
2031 Если (UToolMenus::Get()->IsMenuRegistered(MenuName))
2033   Завершает вызов без значения
2036 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
2037 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
2040 Объявляет — FToolMenuSection& CreateSection = Menu->AddSection("CreateNew", LOCTEXT("SkeletonCreateNew", "Create"));
2042 Вызывает CreateSection.AddDynamicEntry("SocketAndVirtualBone", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { USkeletonTreeMenuContext* Context = InSection.FindContext<USkeletonTreeMenuContext>(); if (!Context) { return; } TSharedPtr<SSkeletonTree> SkeletonTree = Context->SkeletonTree.Pin(); if (!SkeletonTree.IsValid() || !SkeletonTree->ShouldAllowSkeletonOperations()) { return; } const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get(); InSection.AddMenuEntry(Actions.AddSocket); InSection.AddSubMenu( "VirtualBones", LOCTEXT("AddVirtualBone", "Add Virtual Bone"), LOCTEXT("AddVirtualBone_ToolTip", "Adds a virtual bone to the skeleton."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USkeletonTreeMenuContext* MenuContext = InMenu->Context.FindContext<USkeletonTreeMenuContext>(); if (MenuContext == nullptr) { return; } TSharedPtr<SSkeletonTree> InnerSkeletonTree = MenuContext->SkeletonTree.Pin(); if (!InnerSkeletonTree.IsValid()) { return; } TSharedRef<SBoneTreeMenu> MenuContent = SSkeletonTree::CreateVirtualBoneMenu(InnerSkeletonTree.Get()); FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget("VirtualBones", MenuContent, FText()); InMenu->AddMenuEntry(NAME_None, WidgetEntry); })); }))
2084 Объявляет — FToolMenuSection& BlendSection = Menu->AddSection("Blend", LOCTEXT("SkeletonBlend", "Blend"));
2085 Вызывает BlendSection.AddDynamicEntry("BlendProfileEntries", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { USkeletonTreeMenuContext* Context = InSection.FindContext<USkeletonTreeMenuContext>(); if (!Context) { return; } TSharedPtr<SSkeletonTree> SkeletonTree = Context->SkeletonTree.Pin(); if (!SkeletonTree.IsValid() || !SkeletonTree->ShouldAllowSkeletonOperations()) { return; } const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get(); InSection.AddMenuEntry(Actions.CreateTimeBlendProfile); InSection.AddMenuEntry(Actions.CreateWeightBlendProfile); InSection.AddMenuEntry(Actions.CreateBlendMask); }))
```

<a id="sym-1101315"></a>

## SSkeletonTree::RegisterNewMenu::__anonbadc99791402

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2043 · function

```
SSkeletonTree::RegisterNewMenu::__anonbadc99791402(FToolMenuSection& InSection)
```

Лямбда AST · строки 2043–2080

```
2042 Захват лямбды — []
2044 Объявляет — USkeletonTreeMenuContext* Context = InSection.FindContext<USkeletonTreeMenuContext>();
2045 Если (!Context)
2047   Завершает вызов без значения
2050 Объявляет — TSharedPtr<SSkeletonTree> SkeletonTree = Context->SkeletonTree.Pin();
2051 Если (!SkeletonTree.IsValid() || !SkeletonTree->ShouldAllowSkeletonOperations())
2053   Завершает вызов без значения
2056 Объявляет — const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get();
2057 Вызывает InSection.AddMenuEntry(Actions.AddSocket)
2058 Вызывает InSection.AddSubMenu( "VirtualBones", LOCTEXT("AddVirtualBone", "Add Virtual Bone"), LOCTEXT("AddVirtualBone_ToolTip", "Adds a virtual bone to the skeleton."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USkeletonTreeMenuContext* MenuContext = InMenu->Context.FindContext<USkeletonTreeMenuContext>(); if (MenuContext == nullptr) { return; } TSharedPtr<SSkeletonTree> InnerSkeletonTree = MenuContext->SkeletonTree.Pin(); if (!InnerSkeletonTree.IsValid()) { return; } TSharedRef<SBoneTreeMenu> MenuContent = SSkeletonTree::CreateVirtualBoneMenu(InnerSkeletonTree.Get()); FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget("VirtualBones", MenuContent, FText()); InMenu->AddMenuEntry(NAME_None, WidgetEntry); }))
```

<a id="sym-1101316"></a>

## SSkeletonTree::RegisterNewMenu::__anonbadc99791402::__anonbadc99791502

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2063 · function

```
SSkeletonTree::RegisterNewMenu::__anonbadc99791402::__anonbadc99791502(UToolMenu* InMenu)
```

Лямбда AST · строки 2063–2079

```
2062 Захват лямбды — []
2064 Объявляет — USkeletonTreeMenuContext* MenuContext = InMenu->Context.FindContext<USkeletonTreeMenuContext>();
2065 Если (MenuContext == nullptr)
2067   Завершает вызов без значения
2070 Объявляет — TSharedPtr<SSkeletonTree> InnerSkeletonTree = MenuContext->SkeletonTree.Pin();
2071 Если (!InnerSkeletonTree.IsValid())
2073   Завершает вызов без значения
2076 Объявляет — TSharedRef<SBoneTreeMenu> MenuContent = SSkeletonTree::CreateVirtualBoneMenu(InnerSkeletonTree.Get());
2077 Объявляет — FToolMenuEntry WidgetEntry = FToolMenuEntry::InitWidget("VirtualBones", MenuContent, FText());
2078 Вызывает InMenu->AddMenuEntry(NAME_None, WidgetEntry)
```

<a id="sym-1101317"></a>

## SSkeletonTree::RegisterNewMenu::__anonbadc99791602

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2086 · function

```
SSkeletonTree::RegisterNewMenu::__anonbadc99791602(FToolMenuSection& InSection)
```

Лямбда AST · строки 2086–2103

```
2085 Захват лямбды — []
2087 Объявляет — USkeletonTreeMenuContext* Context = InSection.FindContext<USkeletonTreeMenuContext>();
2088 Если (!Context)
2090   Завершает вызов без значения
2093 Объявляет — TSharedPtr<SSkeletonTree> SkeletonTree = Context->SkeletonTree.Pin();
2094 Если (!SkeletonTree.IsValid() || !SkeletonTree->ShouldAllowSkeletonOperations())
2096   Завершает вызов без значения
2099 Объявляет — const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get();
2100 Вызывает InSection.AddMenuEntry(Actions.CreateTimeBlendProfile)
2101 Вызывает InSection.AddMenuEntry(Actions.CreateWeightBlendProfile)
2102 Вызывает InSection.AddMenuEntry(Actions.CreateBlendMask)
```

<a id="sym-1101318"></a>

## SSkeletonTree::CreateNewMenuWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2107 · function

```
TSharedRef<SWidget> SSkeletonTree::CreateNewMenuWidget()
```

AST · строки 2107–2115

```
2109 Объявляет — FToolMenuContext MenuContext(UICommandList, Extenders);
2110 Объявляет — USkeletonTreeMenuContext* SkeletonTreeMenuContext = NewObject<USkeletonTreeMenuContext>();
2111 Записывает в SkeletonTreeMenuContext->SkeletonTree значение SharedThis(this)
2112 Вызывает MenuContext.AddObject(SkeletonTreeMenuContext)
2114 Возвращает UToolMenus::Get()->GenerateWidget("SkeletonTree.NewMenu", MenuContext)
```

<a id="sym-1101319"></a>

## SSkeletonTree::RegisterFilterMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2117 · function

```
void SSkeletonTree::RegisterFilterMenu()
```

AST · строки 2117–2166

```
2119 Объявляет — const FName MenuName("SkeletonTree.FilterMenu");
2120 Если (UToolMenus::Get()->IsMenuRegistered(MenuName))
2122   Завершает вызов без значения
2125 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
2127 Объявляет — const FSkeletonTreeCommands& Actions = FSkeletonTreeCommands::Get();
2129 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
2132 Объявляет — FToolMenuSection& BlendProfilesSection = Menu->AddSection("BlendProfiles", LOCTEXT("BlendProfilesMenuHeading", "Blend Profiles"));
2133 Вызывает BlendProfilesSection.AddSubMenu( "BlendProfiles", LOCTEXT("BlendProfilesSubMenu", "Blend Profiles"), LOCTEXT("BlendProfilesSubMenuTooltip", "Edit Blend Profiles in this Skeleton"), FNewToolMenuChoice(FNewToolMenuDelegate::CreateStatic(&SSkeletonTree::CreateBlendProfileMenu)))
2141 Объявляет — FToolMenuSection& OptionsSection = Menu->AddSection("FilterOptions", LOCTEXT("OptionsMenuHeading", "Options"));
2142 Вызывает OptionsSection.AddMenuEntry(Actions.ShowRetargeting)
2143 Вызывает OptionsSection.AddMenuEntry(Actions.FilteringFlattensHierarchy)
2144 Вызывает OptionsSection.AddMenuEntry(Actions.HideParentsWhenFiltering)
2145 Вызывает OptionsSection.AddMenuEntry(Actions.ShowDebugVisualization)
2146 Вызывает OptionsSection.AddMenuEntry(Actions.ShowBoneIndex)
2150 Объявляет — FToolMenuSection& BonesSection = Menu->AddSection("FilterBones", LOCTEXT("BonesMenuHeading", "Bones"));
2151 Вызывает BonesSection.AddMenuEntry(Actions.ShowAllBones)
2152 Вызывает BonesSection.AddMenuEntry(Actions.ShowMeshBones)
2153 Вызывает BonesSection.AddMenuEntry(Actions.ShowLODBones)
2154 Вызывает BonesSection.AddMenuEntry(Actions.ShowWeightedBones)
2155 Вызывает BonesSection.AddMenuEntry(Actions.HideBones)
2159 Объявляет — FToolMenuSection& BonesSection = Menu->AddSection("FilterSockets", LOCTEXT("SocketsMenuHeading", "Sockets"));
2160 Вызывает BonesSection.AddMenuEntry(Actions.ShowActiveSockets)
2161 Вызывает BonesSection.AddMenuEntry(Actions.ShowMeshSockets)
2162 Вызывает BonesSection.AddMenuEntry(Actions.ShowSkeletonSockets)
2163 Вызывает BonesSection.AddMenuEntry(Actions.ShowAllSockets)
2164 Вызывает BonesSection.AddMenuEntry(Actions.HideSockets)
```

<a id="sym-1101320"></a>

## SSkeletonTree::CreateFilterMenuWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2168 · function

```
TSharedRef<SWidget> SSkeletonTree::CreateFilterMenuWidget()
```

AST · строки 2168–2176

```
2170 Объявляет — FToolMenuContext MenuContext(UICommandList, Extenders);
2171 Объявляет — USkeletonTreeMenuContext* SkeletonTreeMenuContext = NewObject<USkeletonTreeMenuContext>();
2172 Записывает в SkeletonTreeMenuContext->SkeletonTree значение SharedThis(this)
2173 Вызывает MenuContext.AddObject(SkeletonTreeMenuContext)
2175 Возвращает UToolMenus::Get()->GenerateWidget("SkeletonTree.FilterMenu", MenuContext)
```

<a id="sym-1101321"></a>

## SSkeletonTree::SetBoneFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2178 · function

```
void SSkeletonTree::SetBoneFilter(EBoneFilter InBoneFilter)
```

AST · строки 2178–2184

```
2180 Вызывает check( InBoneFilter < EBoneFilter::Count )
2181 Записывает в BoneFilter значение InBoneFilter
2183 Вызывает ApplyFilter()
```

<a id="sym-1101322"></a>

## SSkeletonTree::IsBoneFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2186 · function

```
bool SSkeletonTree::IsBoneFilter(EBoneFilter InBoneFilter) const
```

Результат определяет оператор == для левого операнда BoneFilter и правого операнда InBoneFilter.

AST · строки 2186–2189

```
2188 Возвращает BoneFilter == InBoneFilter
```

<a id="sym-1101323"></a>

## SSkeletonTree::SetSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2191 · function

```
void SSkeletonTree::SetSocketFilter(ESocketFilter InSocketFilter)
```

AST · строки 2191–2199

```
2193 Вызывает check( InSocketFilter < ESocketFilter::Count )
2194 Записывает в SocketFilter значение InSocketFilter
2196 Вызывает SetPreviewComponentSocketFilter()
2198 Вызывает ApplyFilter()
```

<a id="sym-1101324"></a>

## SSkeletonTree::SetPreviewComponentSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2201 · function

```
void SSkeletonTree::SetPreviewComponentSocketFilter() const
```

AST · строки 2201–2216

```
2204 Если (GetPreviewScene().IsValid())
2206   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2208   Объявляет — bool bAllOrActive = (SocketFilter == ESocketFilter::All || SocketFilter == ESocketFilter::Active);
2210   Если (PreviewComponent)
2212     Записывает в PreviewComponent->bMeshSocketsVisible значение bAllOrActive || SocketFilter == ESocketFilter::Mesh
2213     Записывает в PreviewComponent->bSkeletonSocketsVisible значение bAllOrActive || SocketFilter == ESocketFilter::Skeleton
```

<a id="sym-1101325"></a>

## SSkeletonTree::IsSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2218 · function

```
bool SSkeletonTree::IsSocketFilter(ESocketFilter InSocketFilter) const
```

Результат определяет оператор == для левого операнда SocketFilter и правого операнда InSocketFilter.

AST · строки 2218–2221

```
2220 Возвращает SocketFilter == InSocketFilter
```

<a id="sym-1101326"></a>

## SSkeletonTree::GetFilterMenuTooltip

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2223 · function

```
FText SSkeletonTree::GetFilterMenuTooltip() const
```

AST · строки 2223–2305

```
2225 Объявляет — TArray<FText> FilterLabels;
2227 Если (Builder->IsShowingBones())
2229   Выбор ветви — switch ( BoneFilter )
2231     Ветка EBoneFilter::All
2232       Вызывает FilterLabels.Add(LOCTEXT( "BoneFilterMenuAll", "Bones" ))
2233       Выходит из ближайшего цикла или switch — break;
2235     Ветка EBoneFilter::Mesh
2236       Вызывает FilterLabels.Add(LOCTEXT( "BoneFilterMenuMesh", "Mesh Bones" ))
2237       Выходит из ближайшего цикла или switch — break;
2239     Ветка EBoneFilter::LOD
2240       Вызывает FilterLabels.Add(LOCTEXT("BoneFilterMenuLOD", "LOD Bones"))
2241       Выходит из ближайшего цикла или switch — break;
2243     Ветка EBoneFilter::Weighted
2244       Вызывает FilterLabels.Add(LOCTEXT( "BoneFilterMenuWeighted", "Weighted Bones" ))
2245       Выходит из ближайшего цикла или switch — break;
2247     Ветка EBoneFilter::None
2248       Выходит из ближайшего цикла или switch — break;
2250     Ветка default
2252       Вызывает check(false)
2253       Выходит из ближайшего цикла или switch — break;
2257 Если (Builder->IsShowingSockets())
2259   Выбор ветви — switch (SocketFilter)
2261     Ветка ESocketFilter::Active
2262       Вызывает FilterLabels.Add(LOCTEXT("SocketFilterMenuActive", "Active Sockets"))
2263       Выходит из ближайшего цикла или switch — break;
2265     Ветка ESocketFilter::Mesh
2266       Вызывает FilterLabels.Add(LOCTEXT("SocketFilterMenuMesh", "Mesh Sockets"))
2267       Выходит из ближайшего цикла или switch — break;
2269     Ветка ESocketFilter::Skeleton
2270       Вызывает FilterLabels.Add(LOCTEXT("SocketFilterMenuSkeleton", "Skeleton Sockets"))
2271       Выходит из ближайшего цикла или switch — break;
2273     Ветка ESocketFilter::All
2274       Вызывает FilterLabels.Add(LOCTEXT("SocketFilterMenuAll", "All Sockets"))
2275       Выходит из ближайшего цикла или switch — break;
2277     Ветка ESocketFilter::None
2278       Выходит из ближайшего цикла или switch — break;
2280     Ветка default
2282       Вызывает check(false)
2283       Выходит из ближайшего цикла или switch — break;
2287 Вызывает OnGetFilterText.ExecuteIfBound(FilterLabels)
2289 Объявляет — FText Label;
2290 Если (FilterLabels.Num() > 0)
2292   Записывает в Label значение FText::Format(LOCTEXT("FilterMenuLabelFormatStart", "Showing: {0}"), FilterLabels[0])
2293   Цикл — for(int32 LabelIndex = 1; LabelIndex < FilterLabels.Num(); ++LabelIndex)
2295     Записывает в Label значение FText::Format(LOCTEXT("FilterMenuLabelFormat", "{0}, {1}"), Label, FilterLabels[LabelIndex])
2297   Записывает в Label значение FText::Format(LOCTEXT("FilterMenuLabelFormatEnd", "{0}\nShift-clicking on items will 'pin' them to the skeleton tree."), Label)
2299 Иначе
2301   Записывает в Label значение LOCTEXT("ShowingNoneLabel", "Filters.\nShift-clicking on items will 'pin' them to the skeleton tree.")
2304 Возвращает Label
```

<a id="sym-1101327"></a>

## SSkeletonTree::IsAddingSocketsAllowed

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2307 · function

```
bool SSkeletonTree::IsAddingSocketsAllowed() const
```

AST · строки 2307–2319

```
2309 Если ( SocketFilter == ESocketFilter::Skeleton || SocketFilter == ESocketFilter::Active || SocketFilter == ESocketFilter::All )
2313   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
2314   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
2315   Возвращает TreeSelection.IsSingleOfTypesSelected<FSkeletonTreeBoneItem, FSkeletonTreeVirtualBoneItem>()
2318 Возвращает false
```

<a id="sym-1101328"></a>

## SSkeletonTree::OnKeyDown

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2321 · function

```
FReply SSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2321–2329

```
2323 Если ( UICommandList->ProcessCommandBindings( InKeyEvent ) )
2325   Возвращает FReply::Handled()
2328 Возвращает FReply::Unhandled()
```

<a id="sym-1101329"></a>

## SSkeletonTree::CanDeleteSelectedRows

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2331 · function

```
bool SSkeletonTree::CanDeleteSelectedRows() const
```

AST · строки 2331–2336

```
2333 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
2334 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
2335 Возвращает (TreeSelection.HasSelectedOfType<FSkeletonTreeAttachedAssetItem>() || TreeSelection.HasSelectedOfType<FSkeletonTreeSocketItem>() || TreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>())
```

<a id="sym-1101330"></a>

## SSkeletonTree::OnDeleteSelectedRows

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2338 · function

```
void SSkeletonTree::OnDeleteSelectedRows()
```

AST · строки 2338–2353

```
2340 Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
2341 Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
2343 Если (TreeSelection.HasSelectedOfType<FSkeletonTreeAttachedAssetItem>() || TreeSelection.HasSelectedOfType<FSkeletonTreeSocketItem>() || TreeSelection.HasSelectedOfType<FSkeletonTreeVirtualBoneItem>())
2345   Объявляет — FScopedTransaction Transaction( LOCTEXT( "SkeletonTreeDeleteSelected", "Delete selected sockets/meshes/bones from skeleton tree" ) );
2347   Вызывает DeleteAttachedAssets( TreeSelection.GetSelectedItems<FSkeletonTreeAttachedAssetItem>() )
2348   Вызывает DeleteSockets( TreeSelection.GetSelectedItems<FSkeletonTreeSocketItem>() )
2349   Вызывает DeleteVirtualBones( TreeSelection.GetSelectedItems<FSkeletonTreeVirtualBoneItem>() )
2351   Вызывает CreateFromSkeleton()
```

<a id="sym-1101331"></a>

## SSkeletonTree::DeleteAttachedAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2355 · function

```
void SSkeletonTree::DeleteAttachedAssets(const TArray<TSharedPtr<FSkeletonTreeAttachedAssetItem>> & InDisplayedAttachedAssetInfos)
```

AST · строки 2355–2370

```
2357 Вызывает DeselectAll()
2359 Объявляет — TArray<FPreviewAttachedObjectPair> AttachedObjects;
2360 Перебор — for(const TSharedPtr<FSkeletonTreeAttachedAssetItem>& AttachedAssetInfo : InDisplayedAttachedAssetInfos)
2362   Объявляет — FPreviewAttachedObjectPair Pair;
2363   Вызывает Pair.SetAttachedObject(AttachedAssetInfo->GetAsset())
2364   Записывает в Pair.AttachedTo значение AttachedAssetInfo->GetParentName()
2366   Вызывает AttachedObjects.Add(Pair)
2369 Вызывает GetEditableSkeletonInternal()->HandleDeleteAttachedAssets(AttachedObjects, GetPreviewScene())
```

<a id="sym-1101332"></a>

## SSkeletonTree::DeleteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2372 · function

```
void SSkeletonTree::DeleteSockets(const TArray<TSharedPtr<FSkeletonTreeSocketItem>> & InDisplayedSocketInfos)
```

AST · строки 2372–2385

```
2374 Вызывает DeselectAll()
2376 Объявляет — TArray<FSelectedSocketInfo> SocketInfo;
2378 Перебор — for (const TSharedPtr<FSkeletonTreeSocketItem>& DisplayedSocketInfo : InDisplayedSocketInfos)
2380   Объявляет — USkeletalMeshSocket* SocketToDelete = DisplayedSocketInfo->GetSocket();
2381   Вызывает SocketInfo.Add(FSelectedSocketInfo(SocketToDelete, DisplayedSocketInfo->GetParentType() == ESocketParentType::Skeleton))
2384 Вызывает GetEditableSkeletonInternal()->HandleDeleteSockets(SocketInfo, GetPreviewScene())
```

<a id="sym-1101333"></a>

## SSkeletonTree::DeleteVirtualBones

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2387 · function

```
void SSkeletonTree::DeleteVirtualBones(const TArray<TSharedPtr<FSkeletonTreeVirtualBoneItem>> & InDisplayedVirtualBoneInfos)
```

AST · строки 2387–2399

```
2389 Вызывает DeselectAll()
2391 Объявляет — TArray<FName> VirtualBoneInfo;
2393 Перебор — for (const TSharedPtr<FSkeletonTreeVirtualBoneItem>& DisplayedVirtualBoneInfo : InDisplayedVirtualBoneInfos)
2395   Вызывает VirtualBoneInfo.Add(DisplayedVirtualBoneInfo->GetRowItemName())
2398 Вызывает GetEditableSkeletonInternal()->HandleDeleteVirtualBones(VirtualBoneInfo, GetPreviewScene())
```

<a id="sym-1101334"></a>

## SSkeletonTree::OnChangeShowingAdvancedOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2401 · function

```
void SSkeletonTree::OnChangeShowingAdvancedOptions()
```

AST · строки 2401–2405

```
2403 Вызывает SkeletonTreeView->GetHeaderRow()->SetShowGeneratedColumn(ISkeletonTree::Columns::Retargeting, !IsShowingAdvancedOptions())
2404 Вызывает HandleTreeRefresh()
```

<a id="sym-1101335"></a>

## SSkeletonTree::IsShowingAdvancedOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2407 · function

```
bool SSkeletonTree::IsShowingAdvancedOptions() const
```

AST · строки 2407–2410

```
2409 Возвращает SkeletonTreeView->GetHeaderRow()->IsColumnVisible(ISkeletonTree::Columns::Retargeting)
```

<a id="sym-1101336"></a>

## SSkeletonTree::OnChangeShowingDebugVisualizationOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2412 · function

```
void SSkeletonTree::OnChangeShowingDebugVisualizationOptions()
```

AST · строки 2412–2415

```
2414 Вызывает SkeletonTreeView->GetHeaderRow()->SetShowGeneratedColumn(ISkeletonTree::Columns::DebugVisualization, !IsShowingDebugVisualizationOptions())
```

<a id="sym-1101337"></a>

## SSkeletonTree::IsShowingDebugVisualizationOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2417 · function

```
bool SSkeletonTree::IsShowingDebugVisualizationOptions() const
```

AST · строки 2417–2420

```
2419 Возвращает SkeletonTreeView->GetHeaderRow()->IsColumnVisible(ISkeletonTree::Columns::DebugVisualization)
```

<a id="sym-1101338"></a>

## SSkeletonTree::GetSelectedBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2422 · function

```
UBlendProfile * SSkeletonTree::GetSelectedBlendProfile()
```

Возвращает результат BlendProfilePicker->GetSelectedBlendProfile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2422–2425

```
2424 Возвращает BlendProfilePicker->GetSelectedBlendProfile()
```

<a id="sym-1101339"></a>

## SSkeletonTree::GetSelectedBlendProfileName

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2427 · function

```
FName SSkeletonTree::GetSelectedBlendProfileName() const
```

Возвращает результат BlendProfilePicker->GetSelectedBlendProfileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2427–2430

```
2429 Возвращает BlendProfilePicker->GetSelectedBlendProfileName()
```

<a id="sym-1101340"></a>

## SSkeletonTree::OnBlendProfileSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2432 · function

```
void SSkeletonTree::OnBlendProfileSelected(UBlendProfile * NewProfile)
```

AST · строки 2432–2441

```
2434 Вызывает SkeletonTreeView->GetHeaderRow()->RefreshColumns()
2435 Если (NewProfile != nullptr)
2436   Вызывает SkeletonTreeView->GetHeaderRow()->SetShowGeneratedColumn(ISkeletonTree::Columns::BlendProfile)
2437 Вызывает HandleTreeRefresh()
2440 Вызывает BlendProfileHeader->SetReadOnly(BlendProfilePicker->GetSelectedBlendProfileName() == NAME_None)
```

<a id="sym-1101341"></a>

## SSkeletonTree::RecursiveSetBlendProfileScales

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2443 · function

```
void SSkeletonTree::RecursiveSetBlendProfileScales(float InScaleToSet)
```

AST · строки 2443–2461

```
2445 Объявляет — UBlendProfile* SelectedBlendProfile = BlendProfilePicker->GetSelectedBlendProfile();
2446 Если (SelectedBlendProfile)
2448   Объявляет — TArray<FName> BoneNames;
2449   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> SelectedItems = SkeletonTreeView->GetSelectedItems();
2450   Объявляет — FSkeletonTreeSelection TreeSelection(SelectedItems);
2452   Перебор — for(TSharedPtr<FSkeletonTreeBoneItem>& SelectedBone : TreeSelection.GetSelectedItems<FSkeletonTreeBoneItem>())
2454     Вызывает BoneNames.Add(SelectedBone->GetRowItemName())
2457   Вызывает GetEditableSkeletonInternal()->RecursiveSetBlendProfileScales(SelectedBlendProfile->GetFName(), BoneNames, InScaleToSet)
2459   Вызывает HandleTreeRefresh()
```

<a id="sym-1101342"></a>

## SSkeletonTree::HandleTreeRefresh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2463 · function

```
void SSkeletonTree::HandleTreeRefresh()
```

Передаёт управление SkeletonTreeView->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2463–2466

```
2465 Вызывает SkeletonTreeView->RequestTreeRefresh()
```

<a id="sym-1101343"></a>

## SSkeletonTree::PostRenameSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2468 · function

```
void SSkeletonTree::PostRenameSocket(UObject * InAttachedObject,const FName & InOldName,const FName & InNewName)
```

AST · строки 2468–2476

```
2470 Объявляет — TSharedPtr<IPersonaPreviewScene> LinkedPreviewScene = GetPreviewScene();
2471 Если (LinkedPreviewScene.IsValid())
2473   Вызывает LinkedPreviewScene->RemoveAttachedObjectFromPreviewComponent(InAttachedObject, InOldName)
2474   Вызывает LinkedPreviewScene->AttachObjectToPreviewComponent(InAttachedObject, InNewName)
```

<a id="sym-1101344"></a>

## SSkeletonTree::PostDuplicateSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2478 · function

```
void SSkeletonTree::PostDuplicateSocket(UObject * InAttachedObject,const FName & InSocketName)
```

AST · строки 2478–2487

```
2480 Объявляет — TSharedPtr<IPersonaPreviewScene> LinkedPreviewScene = GetPreviewScene();
2481 Если (LinkedPreviewScene.IsValid())
2483   Вызывает LinkedPreviewScene->AttachObjectToPreviewComponent(InAttachedObject, InSocketName)
2486 Вызывает CreateFromSkeleton()
```

<a id="sym-1101345"></a>

## SSkeletonTree::PostSetSocketParent

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2489 · function

```
void SSkeletonTree::PostSetSocketParent()
```

Передаёт управление CreateFromSkeleton без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2489–2492

```
2491 Вызывает CreateFromSkeleton()
```

<a id="sym-1101346"></a>

## RecursiveSetLODChange

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2494 · function

```
void RecursiveSetLODChange(UDebugSkelMeshComponent * PreviewComponent,TSharedPtr<ISkeletonTreeItem> TreeRow)
```

AST · строки 2494–2505

```
2496 Если (TreeRow->IsOfType<FSkeletonTreeBoneItem>())
2498   Вызывает StaticCastSharedPtr<FSkeletonTreeBoneItem>(TreeRow)->CacheLODChange(PreviewComponent)
2501 Перебор — for (auto& Child : TreeRow->GetChildren())
2503   Вызывает RecursiveSetLODChange(PreviewComponent, Child)
```

<a id="sym-1101347"></a>

## SSkeletonTree::OnLODSwitched

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2507 · function

```
void SSkeletonTree::OnLODSwitched()
```

AST · строки 2507–2530

```
2509 Если (GetPreviewScene().IsValid())
2511   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2513   Если (PreviewComponent)
2515     Записывает в LastCachedLODForPreviewMeshComponent значение PreviewComponent->GetPredictedLODLevel()
2517     Если (BoneFilter == EBoneFilter::Weighted || BoneFilter == EBoneFilter::LOD)
2519       Вызывает CreateFromSkeleton()
2521     Иначе
2523       Перебор — for (TSharedPtr<ISkeletonTreeItem>& Item : Items)
2525         Вызывает RecursiveSetLODChange(PreviewComponent, Item)
```

<a id="sym-1101348"></a>

## SSkeletonTree::OnPreviewMeshChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2532 · function

```
void SSkeletonTree::OnPreviewMeshChanged(USkeletalMesh * InOldSkeletalMesh,USkeletalMesh * InNewSkeletalMesh)
```

AST · строки 2532–2538

```
2534 Если (InOldSkeletalMesh != InNewSkeletalMesh || InNewSkeletalMesh == nullptr)
2536   Вызывает DeselectAll()
```

<a id="sym-1101349"></a>

## SSkeletonTree::SelectItemsBy

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2540 · function

```
void SSkeletonTree::SelectItemsBy(TFunctionRef<bool (const TSharedRef<ISkeletonTreeItem> &,bool &)> Predicate,const ESelectInfo::Type SelectInfo) const
```

AST · строки 2540–2589

```
2542 Объявляет — TArray<TPair<TSharedPtr<ISkeletonTreeItem>, bool>> ItemsToSelect;
2543 Объявляет — TSharedPtr<ISkeletonTreeItem> ScrollItem = nullptr;
2544 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
2546   Если (Item->GetFilterResult() != ESkeletonTreeFilterResult::Hidden)
2548     Объявляет — bool bExpand = false;
2549     Если (Predicate(Item.ToSharedRef(), bExpand))
2551       Вызывает ItemsToSelect.Emplace(Item, bExpand)
2552       Записывает в ScrollItem значение Item
2557 Если (ItemsToSelect.Num() > 0)
2559   Вызывает SkeletonTreeView->ClearSelection()
2561   Перебор — for (const TPair<TSharedPtr<ISkeletonTreeItem>, bool>& ItemPair : ItemsToSelect)
2563     Объявляет — TSharedPtr<ISkeletonTreeItem> Item = ItemPair.Key;
2565     Вызывает SkeletonTreeView->SetItemSelection(Item, true, SelectInfo)
2566     Если (ItemPair.Value)
2568       Если (Item->GetChildren().Num() == 0)
2571         Объявляет — TSharedPtr<ISkeletonTreeItem> ParentItem = Item->GetParent();
2572         Если (ParentItem.IsValid())
2574           Вызывает SkeletonTreeView->SetItemExpansion(ParentItem, true)
2577       Иначе
2579         Вызывает SkeletonTreeView->SetItemExpansion(Item, true)
2585 Если (ScrollItem.IsValid())
2587   Вызывает SkeletonTreeView->RequestScrollIntoView(ScrollItem)
```

<a id="sym-1101350"></a>

## SSkeletonTree::DuplicateAndSelectSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2591 · function

```
void SSkeletonTree::DuplicateAndSelectSocket(const FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName)
```

AST · строки 2591–2605

```
2593 Объявляет — USkeletalMesh* SkeletalMesh = GetPreviewScene().IsValid() ? ToRawPtr(GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
2594 Объявляет — USkeletalMeshSocket* NewSocket = GetEditableSkeleton()->DuplicateSocket(SocketInfoToDuplicate, NewParentBoneName, SkeletalMesh);
2596 Если (GetPreviewScene().IsValid())
2598   Вызывает GetPreviewScene()->SetSelectedSocket(FSelectedSocketInfo(NewSocket, SocketInfoToDuplicate.bSocketIsOnSkeleton))
2601 Вызывает CreateFromSkeleton()
2603 Объявляет — FSelectedSocketInfo NewSocketInfo(NewSocket, SocketInfoToDuplicate.bSocketIsOnSkeleton);
2604 Вызывает SetSelectedSocket(NewSocketInfo)
```

<a id="sym-1101351"></a>

## SSkeletonTree::ResetBoneTransforms

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2607 · function

```
void SSkeletonTree::ResetBoneTransforms(const bool bSelectedOnly)
```

Передаёт управление OnResetBoneTransforms с аргументами bSelectedOnly. Сам вызов записан как отдельная инструкция.

AST · строки 2607–2610

```
2609 Вызывает OnResetBoneTransforms(bSelectedOnly)
```

<a id="sym-1101352"></a>

## SSkeletonTree::HandleFocusCamera

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2612 · function

```
void SSkeletonTree::HandleFocusCamera()
```

AST · строки 2612–2625

```
2614 Если (GetPreviewScene().IsValid())
2616   Вызывает GetPreviewScene()->FocusViews()
2619 Если (!SkeletonTreeView->GetSelectedItems().IsEmpty())
2621   Объявляет — TSharedPtr<class ISkeletonTreeItem> SelectedRow = SkeletonTreeView->GetSelectedItems()[0];
2622   Вызывает ExpandTreeOnSelection(SelectedRow)
2623   Вызывает SkeletonTreeView->RequestScrollIntoView(SelectedRow)
```

<a id="sym-1101353"></a>

## SSkeletonTree::HandleFilterSkeletonTreeItem

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2627 · function

```
ESkeletonTreeFilterResult SSkeletonTree::HandleFilterSkeletonTreeItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

AST · строки 2627–2713

```
2629 Объявляет — ESkeletonTreeFilterResult Result = ESkeletonTreeFilterResult::Shown;
2631 Если (InItem->IsOfType<FSkeletonTreeBoneItem>() || InItem->IsOfType<FSkeletonTreeSocketItem>() || InItem->IsOfType<FSkeletonTreeAttachedAssetItem>() || InItem->IsOfType<FSkeletonTreeVirtualBoneItem>())
2634   Если (InArgs.TextFilter.IsValid())
2636     Если (InArgs.TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(InItem->GetRowItemName().ToString())))
2638       Записывает в Result значение ESkeletonTreeFilterResult::ShownHighlighted
2640     Иначе
2642       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2647   Если (InItem->IsOfType<FSkeletonTreeBoneItem>())
2649     Объявляет — TSharedPtr<FSkeletonTreeBoneItem> BoneItem = StaticCastSharedPtr<FSkeletonTreeBoneItem>(InItem);
2651     Если (BoneFilter == EBoneFilter::None)
2653       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2655     Иначе
2655       Если (GetPreviewScene().IsValid())
2657         Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
2658         Если (PreviewMeshComponent)
2660           Объявляет — const int32 BoneMeshIndex = PreviewMeshComponent->GetBoneIndex(BoneItem->GetRowItemName());
2663           Если ((BoneFilter == EBoneFilter::Mesh || BoneFilter == EBoneFilter::Weighted || BoneFilter == EBoneFilter::LOD) && BoneMeshIndex == INDEX_NONE)
2666             Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2670           Иначе
2670             Если (BoneFilter == EBoneFilter::Weighted && !BoneItem->IsBoneWeighted(BoneMeshIndex, PreviewMeshComponent))
2672               Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2676             Иначе
2676               Если (BoneFilter == EBoneFilter::LOD && !BoneItem->IsBoneRequired(BoneMeshIndex, PreviewMeshComponent))
2678                 Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2683   Иначе
2683     Если (InItem->IsOfType<FSkeletonTreeSocketItem>())
2685       Объявляет — TSharedPtr<FSkeletonTreeSocketItem> SocketItem = StaticCastSharedPtr<FSkeletonTreeSocketItem>(InItem);
2687       Если (SocketFilter == ESocketFilter::None)
2689         Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2693       Иначе
2693         Если ((SocketFilter == ESocketFilter::Mesh || SocketFilter == ESocketFilter::None) && SocketItem->GetParentType() == ESocketParentType::Skeleton)
2695           Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2699         Иначе
2699           Если ((SocketFilter == ESocketFilter::Skeleton || SocketFilter == ESocketFilter::None) && SocketItem->GetParentType() == ESocketParentType::Mesh)
2701             Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2704           Иначе
2704             Если (SocketFilter == ESocketFilter::Active && SocketItem->GetParentType() == ESocketParentType::Skeleton && SocketItem->IsSocketCustomized())
2707               Записывает в Result значение ESkeletonTreeFilterResult::Hidden
2712 Возвращает Result
```

<a id="sym-1101354"></a>

## SSkeletonTree::HandleSelectedBonesChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2715 · function

```
void SSkeletonTree::HandleSelectedBonesChanged(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

Передаёт управление SetSelectedBones с аргументами InBoneNames, InSelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 2715–2718

```
2717 Вызывает SetSelectedBones(InBoneNames, InSelectInfo)
```

<a id="sym-1101355"></a>

## SSkeletonTree::HandleSelectedSocketChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2720 · function

```
void SSkeletonTree::HandleSelectedSocketChanged(const FSelectedSocketInfo & InSocketInfo)
```

Передаёт управление SetSelectedSocket с аргументами InSocketInfo. Сам вызов записан как отдельная инструкция.

AST · строки 2720–2723

```
2722 Вызывает SetSelectedSocket(InSocketInfo)
```

<a id="sym-1101356"></a>

## SSkeletonTree::HandleDeselectAll

Source/Editor/SkeletonEditor/Private/SSkeletonTree.cpp, строка 2725 · function

```
void SSkeletonTree::HandleDeselectAll()
```

Передаёт управление DeselectAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2725–2728

```
2727 Вызывает DeselectAll()
```

<a id="sym-1101357"></a>

## SSkeletonTree::SLATE_BEGIN_ARGS

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 55 · function

```
SSkeletonTree::SLATE_BEGIN_ARGS(SSkeletonTree)
```

AST · строки 55–57

```
56 Инициализирует — : _IsEditable(true)
57 Пустое тело функции.
```

<a id="sym-1101358"></a>

## SSkeletonTree::SSkeletonTree

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 65 · function

```
SSkeletonTree::SSkeletonTree()
```

AST · строки 65–67

```
66 Инициализирует — : bSelecting(false)
67 Пустое тело функции.
```

<a id="sym-1101359"></a>

## SSkeletonTree::~SSkeletonTree

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 69 · prototype

```
SSkeletonTree::~SSkeletonTree()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101238)

<a id="sym-1101360"></a>

## SSkeletonTree::Construct

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 71 · prototype

```
void SSkeletonTree::Construct(const FArguments & InArgs,const TSharedRef<FEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101235)

<a id="sym-1101361"></a>

## SSkeletonTree::Refresh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 74 · prototype

```
void SSkeletonTree::Refresh()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101304)

Комментарий исходника

```
ISkeletonTree interface
```

<a id="sym-1101362"></a>

## SSkeletonTree::RefreshFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 75 · prototype

```
void SSkeletonTree::RefreshFilter()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101305)

<a id="sym-1101363"></a>

## SSkeletonTree::GetEditableSkeleton

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 76 · function

```
TSharedRef<class IEditableSkeleton> SSkeletonTree::GetEditableSkeleton() const
```

AST · строки 76–76

```
76 Возвращает EditableSkeleton.Pin().ToSharedRef()
```

<a id="sym-1101364"></a>

## SSkeletonTree::GetPreviewScene

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 77 · function

```
TSharedPtr<class IPersonaPreviewScene> SSkeletonTree::GetPreviewScene() const
```

Возвращает результат PreviewScene.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает PreviewScene.Pin()
```

<a id="sym-1101365"></a>

## SSkeletonTree::SetSkeletalMesh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 78 · prototype

```
void SSkeletonTree::SetSkeletalMesh(USkeletalMesh * NewSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101306)

<a id="sym-1101366"></a>

## SSkeletonTree::SetSelectedSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 79 · prototype

```
void SSkeletonTree::SetSelectedSocket(const struct FSelectedSocketInfo & InSocketInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101307)

<a id="sym-1101367"></a>

## SSkeletonTree::SetSelectedBone

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 80 · prototype

```
void SSkeletonTree::SetSelectedBone(const FName & InBoneName,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101308)

<a id="sym-1101368"></a>

## SSkeletonTree::SetSelectedBones

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 81 · prototype

```
void SSkeletonTree::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101309)

<a id="sym-1101369"></a>

## SSkeletonTree::DeselectAll

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 82 · prototype

```
void SSkeletonTree::DeselectAll()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101311)

<a id="sym-1101370"></a>

## SSkeletonTree::GetSelectedItems

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 83 · prototype

```
TArray<TSharedPtr<ISkeletonTreeItem>> SSkeletonTree::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101312)

<a id="sym-1101371"></a>

## SSkeletonTree::SelectItemsBy

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 84 · prototype

```
void SSkeletonTree::SelectItemsBy(TFunctionRef<bool (const TSharedRef<ISkeletonTreeItem> &,bool &)> Predicate,const ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101349)

<a id="sym-1101372"></a>

## SSkeletonTree::DuplicateAndSelectSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 85 · prototype

```
void SSkeletonTree::DuplicateAndSelectSocket(const FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName=FName ())
```

[Разбор связанной реализации](symbols-1102.md#sym-1101350)

<a id="sym-1101373"></a>

## SSkeletonTree::ResetBoneTransforms

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 86 · prototype

```
void SSkeletonTree::ResetBoneTransforms(const bool bSelectedOnly)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101351)

<a id="sym-1101374"></a>

## SSkeletonTree::RegisterOnSelectionChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 88 · function

```
FDelegateHandle SSkeletonTree::RegisterOnSelectionChanged(const FOnSkeletonTreeSelectionChanged & Delegate)
```

Возвращает результат OnSelectionChangedMulticast.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает OnSelectionChangedMulticast.Add(Delegate)
```

<a id="sym-1101375"></a>

## SSkeletonTree::UnregisterOnSelectionChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 93 · function

```
void SSkeletonTree::UnregisterOnSelectionChanged(FDelegateHandle DelegateHandle)
```

Передаёт управление OnSelectionChangedMulticast.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OnSelectionChangedMulticast.Remove(DelegateHandle)
```

<a id="sym-1101376"></a>

## SSkeletonTree::GetSelectedBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 98 · prototype

```
UBlendProfile * SSkeletonTree::GetSelectedBlendProfile()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101338)

<a id="sym-1101377"></a>

## SSkeletonTree::AttachAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 99 · prototype

```
void SSkeletonTree::AttachAssets(const TSharedRef<ISkeletonTreeItem> & TargetItem,const TArray<FAssetData> & AssetData)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101287)

<a id="sym-1101378"></a>

## SSkeletonTree::GetSearchWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 100 · function

```
TSharedPtr<SWidget> SSkeletonTree::GetSearchWidget() const
```

AST · строки 100–100

```
100 Возвращает NameFilterBox
```

<a id="sym-1101379"></a>

## SSkeletonTree::GetPinnedCommandList

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 101 · function

```
TSharedPtr<IPinnedCommandList> SSkeletonTree::GetPinnedCommandList() const
```

AST · строки 101–101

```
101 Возвращает PinnedCommands
```

<a id="sym-1101380"></a>

## SSkeletonTree::ShouldAllowSkeletonOperations

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 103 · function

```
bool SSkeletonTree::ShouldAllowSkeletonOperations() const
```

AST · строки 103–103

```
103 Возвращает bAllowSkeletonOperations
```

<a id="sym-1101381"></a>

## SSkeletonTree::ShouldAllowMeshOperations

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 104 · function

```
bool SSkeletonTree::ShouldAllowMeshOperations() const
```

AST · строки 104–104

```
104 Возвращает bAllowMeshOperations
```

<a id="sym-1101382"></a>

## SSkeletonTree::PostUndo

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 107 · prototype

```
void SSkeletonTree::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101291)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient interface
```

<a id="sym-1101383"></a>

## SSkeletonTree::PostRedo

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 108 · prototype

```
void SSkeletonTree::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101292)

<a id="sym-1101384"></a>

## SSkeletonTree::CreateTreeColumns

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 111 · prototype

```
void SSkeletonTree::CreateTreeColumns()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101253)

Комментарий исходника

```
Creates the tree control and then populates
```

<a id="sym-1101385"></a>

## SSkeletonTree::CreateFromSkeleton

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 114 · prototype

```
void SSkeletonTree::CreateFromSkeleton()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101257)

Комментарий исходника

```
Function to build the skeleton tree widgets from the source skeleton tree
```

<a id="sym-1101386"></a>

## SSkeletonTree::ApplyFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 117 · prototype

```
void SSkeletonTree::ApplyFilter()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101258)

Комментарий исходника

```
Apply filtering to the tree
```

<a id="sym-1101387"></a>

## SSkeletonTree::SetInitialExpansionState

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 120 · prototype

```
void SSkeletonTree::SetInitialExpansionState()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101259)

Комментарий исходника

```
Set the initial expansion state of the tree items
```

<a id="sym-1101388"></a>

## SSkeletonTree::NotifyUser

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 123 · prototype

```
void SSkeletonTree::NotifyUser(FNotificationInfo & NotificationInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101313)

Комментарий исходника

```
Utility function to print notifications to the user
```

<a id="sym-1101389"></a>

## SSkeletonTree::OnItemScrolledIntoView

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 126 · prototype

```
void SSkeletonTree::OnItemScrolledIntoView(TSharedPtr<ISkeletonTreeItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101288)

Комментарий исходника

```
Callback when an item is scrolled into view, handling calls to rename items
```

<a id="sym-1101390"></a>

## SSkeletonTree::OnTreeDoubleClick

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 129 · prototype

```
void SSkeletonTree::OnTreeDoubleClick(TSharedPtr<ISkeletonTreeItem> InItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101289)

Комментарий исходника

```
Callback for when the user double-clicks on an item in the tree
```

<a id="sym-1101391"></a>

## SSkeletonTree::SetTreeItemExpansionRecursive

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 132 · prototype

```
void SSkeletonTree::SetTreeItemExpansionRecursive(TSharedPtr<ISkeletonTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101290)

Комментарий исходника

```
Handle recursive expansion/contraction of the tree
```

<a id="sym-1101392"></a>

## SSkeletonTree::SetBoneTranslationRetargetingModeRecursive

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 135 · prototype

```
void SSkeletonTree::SetBoneTranslationRetargetingModeRecursive(EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101267)

Комментарий исходника

```
Set Bone Translation Retargeting Mode for bone selection, and their children.
```

<a id="sym-1101393"></a>

## SSkeletonTree::RemoveFromLOD

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 143 · prototype

```
void SSkeletonTree::RemoveFromLOD(int32 LODIndex,EBoneReductionSelectionMode SelectionMode,bool bIncludeBelowLODs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101268)

<a id="sym-1101394"></a>

## SSkeletonTree::RemoveFromLOD

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 147 · function

```
void SSkeletonTree::RemoveFromLOD(int32 LODIndex,bool bIncludeSelected,bool bIncludeBelowLODs)
```

AST · строки 147–151

```
149 Объявляет — const EBoneReductionSelectionMode SelectionMode = bIncludeSelected ? EBoneReductionSelectionMode::SelectedBones : EBoneReductionSelectionMode::ChildrenOfSelectedBones;
150 Вызывает RemoveFromLOD(LODIndex, SelectionMode, bIncludeBelowLODs)
```

<a id="sym-1101395"></a>

## SSkeletonTree::OnLODSwitched

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 154 · prototype

```
void SSkeletonTree::OnLODSwitched()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101347)

Комментарий исходника

```
Called when the preview mesh is changed - simply rebuilds the skeleton tree for the new mesh
```

<a id="sym-1101396"></a>

## SSkeletonTree::OnPreviewMeshChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 157 · prototype

```
void SSkeletonTree::OnPreviewMeshChanged(USkeletalMesh * InOldSkeletalMesh,USkeletalMesh * InNewSkeletalMesh)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101348)

Комментарий исходника

```
Called when the preview mesh is changed
```

<a id="sym-1101397"></a>

## SSkeletonTree::GetSelectedBlendProfileName

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 160 · prototype

```
FName SSkeletonTree::GetSelectedBlendProfileName() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101339)

Комментарий исходника

```
Get the name of the currently selected blend profile
```

<a id="sym-1101398"></a>

## SSkeletonTree::HandleTreeRefresh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 163 · prototype

```
void SSkeletonTree::HandleTreeRefresh()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101342)

Комментарий исходника

```
Delegate handler for when the tree needs refreshing
```

<a id="sym-1101399"></a>

## SSkeletonTree::GetEditableSkeletonInternal

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 166 · function

```
TSharedRef<FEditableSkeleton> SSkeletonTree::GetEditableSkeletonInternal() const
```

AST · строки 166–166

```
166 Возвращает EditableSkeleton.Pin().ToSharedRef()
```

<a id="sym-1101400"></a>

## SSkeletonTree::PostRenameSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 169 · prototype

```
void SSkeletonTree::PostRenameSocket(UObject * InAttachedObject,const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101343)

Комментарий исходника

```
Update preview scene and tree after a socket rename
```

<a id="sym-1101401"></a>

## SSkeletonTree::PostDuplicateSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 172 · prototype

```
void SSkeletonTree::PostDuplicateSocket(UObject * InAttachedObject,const FName & InSocketName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101344)

Комментарий исходника

```
Update preview scene and tree after a socket duplication
```

<a id="sym-1101402"></a>

## SSkeletonTree::PostSetSocketParent

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 175 · prototype

```
void SSkeletonTree::PostSetSocketParent()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101345)

Комментарий исходника

```
Update tree after a socket changes parent
```

<a id="sym-1101403"></a>

## SSkeletonTree::BindCommands

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 179 · prototype

```
void SSkeletonTree::BindCommands()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101239)

Комментарий исходника

```
Binds the commands in FSkeletonTreeCommands to functions in this class
```

<a id="sym-1101404"></a>

## SSkeletonTree::MakeTreeRowWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 182 · prototype

```
TSharedRef<ITableRow> SSkeletonTree::MakeTreeRowWidget(TSharedPtr<ISkeletonTreeItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101248)

Комментарий исходника

```
Create a widget for an entry in the tree from an info
```

<a id="sym-1101405"></a>

## SSkeletonTree::GetFilteredChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 185 · prototype

```
void SSkeletonTree::GetFilteredChildren(TSharedPtr<ISkeletonTreeItem> InInfo,TArray<TSharedPtr<ISkeletonTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101250)

Комментарий исходника

```
Get all children for a given entry in the list
```

<a id="sym-1101406"></a>

## SSkeletonTree::CreateContextMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 188 · prototype

```
TSharedPtr<SWidget> SSkeletonTree::CreateContextMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101260)

Комментарий исходника

```
Called to display context menu when right clicking on the widget
```

<a id="sym-1101407"></a>

## SSkeletonTree::CreateNewMenuWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 191 · prototype

```
TSharedRef<SWidget> SSkeletonTree::CreateNewMenuWidget()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101318)

Комментарий исходника

```
Called to display the add new menu
```

<a id="sym-1101408"></a>

## SSkeletonTree::RegisterNewMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 194 · prototype

```
void SSkeletonTree::RegisterNewMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101314)

Комментарий исходника

```
Called to create the add new menu
```

<a id="sym-1101409"></a>

## SSkeletonTree::CreateFilterMenuWidget

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 197 · prototype

```
TSharedRef<SWidget> SSkeletonTree::CreateFilterMenuWidget()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101320)

Комментарий исходника

```
Called to display the filter menu
```

<a id="sym-1101410"></a>

## SSkeletonTree::RegisterFilterMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 200 · prototype

```
void SSkeletonTree::RegisterFilterMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101319)

Комментарий исходника

```
Called to create the filter menu
```

<a id="sym-1101411"></a>

## SSkeletonTree::OnCopyBoneNames

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 203 · prototype

```
void SSkeletonTree::OnCopyBoneNames()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101269)

Комментарий исходника

```
Function to copy selected bone name to the clipboard
```

<a id="sym-1101412"></a>

## SSkeletonTree::OnResetBoneTransforms

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 206 · prototype

```
void SSkeletonTree::OnResetBoneTransforms(const bool bSelectedOnly=true)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101270)

Комментарий исходника

```
Function to reset the transforms of selected bones
```

<a id="sym-1101413"></a>

## SSkeletonTree::OnCopySockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 209 · prototype

```
void SSkeletonTree::OnCopySockets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101271)

Комментарий исходника

```
Function to copy selected sockets to the clipboard
```

<a id="sym-1101414"></a>

## SSkeletonTree::CanCopySockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 212 · prototype

```
bool SSkeletonTree::CanCopySockets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101272)

Комментарий исходника

```
Whether we can copy sockets
```

<a id="sym-1101415"></a>

## SSkeletonTree::SerializeSocketToString

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 215 · prototype

```
FString SSkeletonTree::SerializeSocketToString(class USkeletalMeshSocket * Socket,ESocketParentType ParentType) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101273)

Комментарий исходника

```
Function to serialize a single socket to a string
```

<a id="sym-1101416"></a>

## SSkeletonTree::OnPasteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 218 · prototype

```
void SSkeletonTree::OnPasteSockets(bool bPasteToSelectedBone)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101274)

Комментарий исходника

```
Function to paste selected sockets from the clipboard
```

<a id="sym-1101417"></a>

## SSkeletonTree::CanPasteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 221 · prototype

```
bool SSkeletonTree::CanPasteSockets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101275)

Комментарий исходника

```
Whether we can paste sockets
```

<a id="sym-1101418"></a>

## SSkeletonTree::OnAddSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 224 · prototype

```
void SSkeletonTree::OnAddSocket()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101276)

Комментарий исходника

```
Function to add a socket to the selected bone (skeleton, not mesh)
```

<a id="sym-1101419"></a>

## SSkeletonTree::CanRenameSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 227 · prototype

```
bool SSkeletonTree::CanRenameSelected() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101283)

Комментарий исходника

```
Function to check if it is possible to rename the selected item
```

<a id="sym-1101420"></a>

## SSkeletonTree::OnRenameSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 230 · prototype

```
void SSkeletonTree::OnRenameSelected()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101284)

Комментарий исходника

```
Function to start renaming the selected item
```

<a id="sym-1101421"></a>

## SSkeletonTree::OnCustomizeSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 233 · prototype

```
void SSkeletonTree::OnCustomizeSocket()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101277)

Комментарий исходника

```
Function to customize a socket - this essentially copies a socket from the skeleton to the mesh
```

<a id="sym-1101422"></a>

## SSkeletonTree::OnPromoteSocket

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 236 · prototype

```
void SSkeletonTree::OnPromoteSocket()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101278)

Комментарий исходника

```
Function to promote a socket - this essentially copies a socket from the mesh to the skeleton
```

<a id="sym-1101423"></a>

## SSkeletonTree::CreateVirtualBoneMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 239 · prototype

```
TSharedRef<class SBoneTreeMenu> SSkeletonTree::CreateVirtualBoneMenu(SSkeletonTree * InSkeletonTree)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101263)

Комментарий исходника

```
Create sub menu to allow users to pick a target bone for the new space switching bone(s)
```

<a id="sym-1101424"></a>

## SSkeletonTree::OnVirtualTargetBonePicked

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 242 · prototype

```
void SSkeletonTree::OnVirtualTargetBonePicked(FName TargetBoneName,TArray<TSharedPtr<class ISkeletonTreeItem>> SourceBones)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101265)

Комментарий исходника

```
Handler for user picking a target bone
```

<a id="sym-1101425"></a>

## SSkeletonTree::FillAttachAssetSubmenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 245 · prototype

```
void SSkeletonTree::FillAttachAssetSubmenu(FMenuBuilder & MenuBuilder,const TSharedPtr<class ISkeletonTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101279)

Комментарий исходника

```
Create content picker sub menu to allow users to pick an asset to attach
```

<a id="sym-1101426"></a>

## SSkeletonTree::OnAssetSelectedFromPicker

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 248 · prototype

```
void SSkeletonTree::OnAssetSelectedFromPicker(const FAssetData & AssetData,const TSharedPtr<class ISkeletonTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101280)

Комментарий исходника

```
Helper function for asset picker that handles users choice
```

<a id="sym-1101427"></a>

## SSkeletonTree::OnRemoveAllAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 251 · prototype

```
void SSkeletonTree::OnRemoveAllAssets()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101281)

Комментарий исходника

```
Context menu function to remove all attached assets
```

<a id="sym-1101428"></a>

## SSkeletonTree::CanRemoveAllAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 254 · prototype

```
bool SSkeletonTree::CanRemoveAllAssets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101282)

Комментарий исходника

```
Context menu function to control enabled/disabled status of remove all assets menu item
```

<a id="sym-1101429"></a>

## SSkeletonTree::OnCopySocketToMesh

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 257 · function

```
void SSkeletonTree::OnCopySocketToMesh()
```

Границы Ctags · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-1101430"></a>

## SSkeletonTree::OnIsSelectableOrNavigable

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 260 · prototype

```
bool SSkeletonTree::OnIsSelectableOrNavigable(TSharedPtr<class ISkeletonTreeItem> InItem) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101285)

Комментарий исходника

```
Callback function to be called when selection changes to check if the next item is selectable or navigable.
```

<a id="sym-1101431"></a>

## SSkeletonTree::OnSelectionChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 263 · prototype

```
void SSkeletonTree::OnSelectionChanged(TSharedPtr<class ISkeletonTreeItem> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101286)

Комментарий исходника

```
Callback function to be called when selection changes in the tree view widget.
```

<a id="sym-1101432"></a>

## SSkeletonTree::OnFilterTextChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 266 · prototype

```
void SSkeletonTree::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101293)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)
```

<a id="sym-1101433"></a>

## SSkeletonTree::SetBoneFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 269 · prototype

```
void SSkeletonTree::SetBoneFilter(EBoneFilter InBoneFilter)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101321)

Комментарий исходника

```
Sets which types of bone to show
```

<a id="sym-1101434"></a>

## SSkeletonTree::IsBoneFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 272 · prototype

```
bool SSkeletonTree::IsBoneFilter(EBoneFilter InBoneFilter) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101322)

Комментарий исходника

```
Queries the bone filter
```

<a id="sym-1101435"></a>

## SSkeletonTree::SetSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 275 · prototype

```
void SSkeletonTree::SetSocketFilter(ESocketFilter InSocketFilter)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101323)

Комментарий исходника

```
Sets which types of socket to show
```

<a id="sym-1101436"></a>

## SSkeletonTree::IsSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 278 · prototype

```
bool SSkeletonTree::IsSocketFilter(ESocketFilter InSocketFilter) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101325)

Комментарий исходника

```
Queries the bone filter
```

<a id="sym-1101437"></a>

## SSkeletonTree::GetFilterMenuTooltip

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 281 · prototype

```
FText SSkeletonTree::GetFilterMenuTooltip() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101326)

Комментарий исходника

```
Returns the current text for the filter button tooltip - "All", "Mesh" or "Weighted" etc.
```

<a id="sym-1101438"></a>

## SSkeletonTree::IsAddingSocketsAllowed

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 284 · prototype

```
bool SSkeletonTree::IsAddingSocketsAllowed() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101327)

Комментарий исходника

```
We can only add sockets in Active, Skeleton or All mode (otherwise they just disappear)
```

<a id="sym-1101439"></a>

## SSkeletonTree::IsShowingAdvancedOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 287 · prototype

```
bool SSkeletonTree::IsShowingAdvancedOptions() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101335)

Комментарий исходника

```
Handler for "Show Retargeting Options" check box IsChecked functionality
```

<a id="sym-1101440"></a>

## SSkeletonTree::OnChangeShowingAdvancedOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 290 · prototype

```
void SSkeletonTree::OnChangeShowingAdvancedOptions()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101334)

Комментарий исходника

```
Handler for when we change the "Show Retargeting Options" check box
```

<a id="sym-1101441"></a>

## SSkeletonTree::IsShowingDebugVisualizationOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 293 · prototype

```
bool SSkeletonTree::IsShowingDebugVisualizationOptions() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101337)

Комментарий исходника

```
Handler for "Show Debug Visualization Options" check box IsChecked functionality
```

<a id="sym-1101442"></a>

## SSkeletonTree::OnChangeShowingDebugVisualizationOptions

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 296 · prototype

```
void SSkeletonTree::OnChangeShowingDebugVisualizationOptions()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101336)

Комментарий исходника

```
Handler for when we change the "Show Debug Visualization Options" check box
```

<a id="sym-1101443"></a>

## SSkeletonTree::SetPreviewComponentSocketFilter

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 299 · prototype

```
void SSkeletonTree::SetPreviewComponentSocketFilter() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101324)

Комментарий исходника

```
This replicates the socket filter to the previewcomponent so that the viewport can use the same settings
```

<a id="sym-1101444"></a>

## SSkeletonTree::OnKeyDown

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 302 · prototype

```
FReply SSkeletonTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101328)

Комментарий исходника

```
Override OnKeyDown
```

<a id="sym-1101445"></a>

## SSkeletonTree::CanDeleteSelectedRows

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 305 · prototype

```
bool SSkeletonTree::CanDeleteSelectedRows() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101329)

Комментарий исходника

```
Check whether we can delete all the selected sockets/assets
```

<a id="sym-1101446"></a>

## SSkeletonTree::OnDeleteSelectedRows

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 308 · prototype

```
void SSkeletonTree::OnDeleteSelectedRows()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101330)

Комментарий исходника

```
Function to delete all the selected sockets/assets
```

<a id="sym-1101447"></a>

## SSkeletonTree::DeleteAttachedAssets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 311 · prototype

```
void SSkeletonTree::DeleteAttachedAssets(const TArray<TSharedPtr<class FSkeletonTreeAttachedAssetItem>> & InDisplayedAttachedAssetInfos)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101331)

Комментарий исходника

```
Function to remove attached assets from the skeleton/mesh
```

<a id="sym-1101448"></a>

## SSkeletonTree::DeleteSockets

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 314 · prototype

```
void SSkeletonTree::DeleteSockets(const TArray<TSharedPtr<class FSkeletonTreeSocketItem>> & InDisplayedSocketInfos)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101332)

Комментарий исходника

```
Function to remove sockets from the skeleton/mesh
```

<a id="sym-1101449"></a>

## SSkeletonTree::DeleteVirtualBones

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 317 · prototype

```
void SSkeletonTree::DeleteVirtualBones(const TArray<TSharedPtr<class FSkeletonTreeVirtualBoneItem>> & InDisplayedVirtualBonestInfos)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101333)

Комментарий исходника

```
Function to remove virtual bones from the skeleton/mesh
```

<a id="sym-1101450"></a>

## SSkeletonTree::OnBlendProfileSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 320 · prototype

```
void SSkeletonTree::OnBlendProfileSelected(UBlendProfile * NewProfile)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101340)

Комментарий исходника

```
Called when the user selects a blend profile to edit
```

<a id="sym-1101451"></a>

## SSkeletonTree::RecursiveSetBlendProfileScales

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 323 · prototype

```
void SSkeletonTree::RecursiveSetBlendProfileScales(float InScaleToSet)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101341)

Комментарий исходника

```
Sets the blend scale for the selected bones and all of their children
```

<a id="sym-1101452"></a>

## SSkeletonTree::CreateMenuForBoneReduction

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 326 · prototype

```
void SSkeletonTree::CreateMenuForBoneReduction(FMenuBuilder & MenuBuilder,SSkeletonTree * SkeletonTree,int32 LODIndex,bool bIncludeSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101266)

Комментарий исходника

```
Submenu creator handler for the given skeleton
```

<a id="sym-1101453"></a>

## SSkeletonTree::HandleFocusCamera

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 329 · prototype

```
void SSkeletonTree::HandleFocusCamera()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101352)

Комментарий исходника

```
Handle focusing the camera on the current selection
```

<a id="sym-1101454"></a>

## SSkeletonTree::HandleFrameSelection

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 332 · prototype

```
void SSkeletonTree::HandleFrameSelection()
```

Комментарий исходника

```
Handle framing the selected item in the tree
```

<a id="sym-1101455"></a>

## SSkeletonTree::HandleFilterSkeletonTreeItem

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 335 · prototype

```
ESkeletonTreeFilterResult SSkeletonTree::HandleFilterSkeletonTreeItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101353)

Комментарий исходника

```
Handle filtering the tree
```

<a id="sym-1101456"></a>

## SSkeletonTree::OnGetReferenceSkeleton

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 338 · function

```
const FReferenceSkeleton & SSkeletonTree::OnGetReferenceSkeleton() const
```

Границы Ctags · строки 338–341

```
340 Возвращает GetEditableSkeletonInternal()->GetSkeleton().GetReferenceSkeleton()
```

<a id="sym-1101457"></a>

## SSkeletonTree::HandleSelectedBoneChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 344 · prototype

```
void SSkeletonTree::HandleSelectedBoneChanged(const FName & InBoneName,ESelectInfo::Type InSelectInfo)
```

Комментарий исходника

```
Handle bone selection changing externally
```

<a id="sym-1101458"></a>

## SSkeletonTree::HandleSelectedBonesChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 345 · prototype

```
void SSkeletonTree::HandleSelectedBonesChanged(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101354)

<a id="sym-1101459"></a>

## SSkeletonTree::HandleSelectedSocketChanged

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 348 · prototype

```
void SSkeletonTree::HandleSelectedSocketChanged(const FSelectedSocketInfo & InSocketInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101355)

Комментарий исходника

```
Handle socket selection changing externally
```

<a id="sym-1101460"></a>

## SSkeletonTree::HandleDeselectAll

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 351 · prototype

```
void SSkeletonTree::HandleDeselectAll()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101356)

Комментарий исходника

```
Handle external deselection event
```

<a id="sym-1101461"></a>

## SSkeletonTree::HandlePackageReloaded

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 354 · prototype

```
void SSkeletonTree::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101294)

Комментарий исходника

```
Handle package reloading (might be our skeleton)
```

<a id="sym-1101462"></a>

## SSkeletonTree::OnCreateBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 357 · prototype

```
void SSkeletonTree::OnCreateBlendProfile(const EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101300)

Комментарий исходника

```
Creates a new Blend Profile
```

<a id="sym-1101463"></a>

## SSkeletonTree::OnDeleteCurrentBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 360 · prototype

```
void SSkeletonTree::OnDeleteCurrentBlendProfile()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101301)

Комментарий исходника

```
Removes the active Blend Profile
```

<a id="sym-1101464"></a>

## SSkeletonTree::OnRenameBlendProfile

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 363 · prototype

```
void SSkeletonTree::OnRenameBlendProfile()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101302)

Комментарий исходника

```
Removes the active Blend Profile
```

<a id="sym-1101465"></a>

## SSkeletonTree::RegisterBlendProfileMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 366 · prototype

```
void SSkeletonTree::RegisterBlendProfileMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101297)

Комментарий исходника

```
Register Blend Profile Menu
```

<a id="sym-1101466"></a>

## SSkeletonTree::CreateBlendProfileMenu

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 369 · prototype

```
void SSkeletonTree::CreateBlendProfileMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101299)

Комментарий исходника

```
Create Blend Profile Menu
```

<a id="sym-1101467"></a>

## SSkeletonTree::GetBlendProfileColumnMenuContent

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 371 · prototype

```
TSharedRef<SWidget> SSkeletonTree::GetBlendProfileColumnMenuContent()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101295)

<a id="sym-1101468"></a>

## SSkeletonTree::ExpandTreeOnSelection

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 373 · prototype

```
void SSkeletonTree::ExpandTreeOnSelection(TSharedPtr<ISkeletonTreeItem> RowToExpand,bool bForce=false)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101296)

<a id="sym-1101469"></a>

## SSkeletonTree::AddVirtualBones

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 443 · prototype

```
void SSkeletonTree::AddVirtualBones(const TArray<FVirtualBone> & VirtualBones)
```

Комментарий исходника

```
Add virtual bones to the skeleton tree
```

<a id="sym-1101470"></a>

## SSkeletonTree::IsBlendProfileSelected

Source/Editor/SkeletonEditor/Private/SSkeletonTree.h, строка 446 · prototype

```
bool SSkeletonTree::IsBlendProfileSelected(FName ProfileName) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101303)

Комментарий исходника

```
Checks if the named profile is the currently selected/active one
```

<a id="sym-1101471"></a>

## SSkeletonTreeRow::Construct

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 26 · function

```
void SSkeletonTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 26–38

```
28 Записывает в Item значение InArgs._Item
29 Записывает в OnDraggingItem значение InArgs._OnDraggingItem
30 Записывает в FilterText значение InArgs._FilterText
32 Вызывает check( Item.IsValid() )
34 Объявляет — const FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style( FAppStyle::Get(), "TableView.AlternatingRow" );
37 Вызывает SMultiColumnTableRow< TSharedPtr<ISkeletonTreeItem> >::Construct( Args, InOwnerTableView )
```

<a id="sym-1101472"></a>

## SSkeletonTreeRow::ConstructChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 40 · function

```
void SSkeletonTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 40–62

```
42 Записывает в STableRow<TSharedPtr<ISkeletonTreeItem>>::Content значение InContent
44 Объявляет — TSharedRef<SWidget> InlineEditWidget = Item.Pin()->GenerateInlineEditWidget(FilterText, FIsSelected::CreateSP(this, &STableRow::IsSelected));
47 Операция — this->ChildSlot .Padding(InPadding) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ InContent ] +SVerticalBox::Slot() .AutoHeight() [ InlineEditWidget ] ]
```

<a id="sym-1101473"></a>

## SSkeletonTreeRow::GenerateWidgetForColumn

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 64 · function

```
TSharedRef<SWidget> SSkeletonTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 64–91

```
66 Если ( ColumnName == ISkeletonTree::Columns::Name )
68   Объявляет — TSharedPtr< SHorizontalBox > RowBox;
70   Вызывает SAssignNew( RowBox, SHorizontalBox ) .Visibility_Lambda([this]() { return Item.Pin()->GetFilterResult() == ESkeletonTreeFilterResult::ShownDescendant && GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering ? EVisibility::Collapsed : EVisibility::Visible; })
76   Операция — RowBox->AddSlot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) .ShouldDrawWires(true) ]
83   Вызывает Item.Pin()->GenerateWidgetForNameColumn( RowBox, FilterText, FIsSelected::CreateSP(this, &STableRow::IsSelectedExclusively ) )
85   Возвращает RowBox.ToSharedRef()
87 Иначе
89   Возвращает Item.Pin()->GenerateWidgetForDataColumn(ColumnName, FIsSelected::CreateSP(this, &STableRow::IsSelectedExclusively ))
```

<a id="sym-1101474"></a>

## SSkeletonTreeRow::GenerateWidgetForColumn::__anon610ef4110102

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 72 · function

```
SSkeletonTreeRow::GenerateWidgetForColumn::__anon610ef4110102()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Возвращает Item.Pin()->GetFilterResult() == ESkeletonTreeFilterResult::ShownDescendant && GetMutableDefault<UPersonaOptions>()->bHideParentsWhenFiltering ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1101475"></a>

## SSkeletonTreeRow::OnDragEnter

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 93 · function

```
void SSkeletonTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 93–96

```
95 Вызывает Item.Pin()->HandleDragEnter(DragDropEvent)
```

<a id="sym-1101476"></a>

## SSkeletonTreeRow::OnDragLeave

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 98 · function

```
void SSkeletonTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 98–101

```
100 Вызывает Item.Pin()->HandleDragLeave(DragDropEvent)
```

<a id="sym-1101477"></a>

## SSkeletonTreeRow::OnDrop

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 103 · function

```
FReply SSkeletonTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 103–106

```
105 Возвращает Item.Pin()->HandleDrop(DragDropEvent)
```

<a id="sym-1101478"></a>

## SSkeletonTreeRow::OnDragDetected

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 108 · function

```
FReply SSkeletonTreeRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 108–118

```
110 Если ( OnDraggingItem.IsBound() )
112   Возвращает OnDraggingItem.Execute( MyGeometry, MouseEvent )
114 Иначе
116   Возвращает FReply::Unhandled()
```

<a id="sym-1101479"></a>

## SSkeletonTreeRow::DoesItemHaveChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 120 · function

```
int32 SSkeletonTreeRow::DoesItemHaveChildren() const
```

AST · строки 120–128

```
122 Если (Item.Pin()->HasInlineEditor())
124   Возвращает 1
127 Возвращает SMultiColumnTableRow<TSharedPtr<ISkeletonTreeItem>>::DoesItemHaveChildren()
```

<a id="sym-1101480"></a>

## SSkeletonTreeRow::IsItemExpanded

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 130 · function

```
bool SSkeletonTreeRow::IsItemExpanded() const
```

AST · строки 130–133

```
132 Возвращает SMultiColumnTableRow<TSharedPtr<ISkeletonTreeItem>>::IsItemExpanded() || Item.Pin()->IsInlineEditorExpanded()
```

<a id="sym-1101481"></a>

## SSkeletonTreeRow::ToggleExpansion

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.cpp, строка 135 · function

```
void SSkeletonTreeRow::ToggleExpansion()
```

AST · строки 135–144

```
137 Вызывает SMultiColumnTableRow<TSharedPtr<ISkeletonTreeItem>>::ToggleExpansion()
139 Если (Item.Pin()->HasInlineEditor())
141   Вызывает Item.Pin()->ToggleInlineEditorExpansion()
142   Вызывает OwnerTablePtr.Pin()->Private_SetItemExpansion(Item.Pin(), Item.Pin()->IsInlineEditorExpanded())
```

<a id="sym-1101482"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 28 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnDraggingTreeItem,const FGeometry &,const FPointerEvent &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDraggingTreeItem,const FGeometry &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1101483"></a>

## SSkeletonTreeRow::SLATE_BEGIN_ARGS

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 34 · function

```
SSkeletonTreeRow::SLATE_BEGIN_ARGS(SSkeletonTreeRow)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1101484"></a>

## SSkeletonTreeRow::SLATE_ARGUMENT

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 37 · prototype

```
SSkeletonTreeRow::SLATE_ARGUMENT(TSharedPtr<ISkeletonTreeItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-1101485"></a>

## SSkeletonTreeRow::SLATE_EVENT

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 43 · prototype

```
SSkeletonTreeRow::SLATE_EVENT(FOnDraggingTreeItem,OnDraggingItem)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate for dragging items *
```

<a id="sym-1101486"></a>

## SSkeletonTreeRow::SLATE_END_ARGS

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 45 · prototype

```
SSkeletonTreeRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1101487"></a>

## SSkeletonTreeRow::GenerateWidgetForColumn

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 50 · prototype

```
TSharedRef<SWidget> SSkeletonTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101473)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1101488"></a>

## SSkeletonTreeRow::ConstructChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 53 · prototype

```
void SSkeletonTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101472)

Комментарий исходника

```
Overridden from STableRow. Allows us to generate inline edit widgets.
```

<a id="sym-1101489"></a>

## SSkeletonTreeRow::OnDragEnter

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 56 · prototype

```
void SSkeletonTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101475)

Комментарий исходника

```
Override OnDragEnter for drag and drop of sockets onto bones
```

<a id="sym-1101490"></a>

## SSkeletonTreeRow::OnDragLeave

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 59 · prototype

```
void SSkeletonTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101476)

Комментарий исходника

```
Override OnDragLeave for drag and drop of sockets onto bones
```

<a id="sym-1101491"></a>

## SSkeletonTreeRow::OnDrop

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 62 · prototype

```
FReply SSkeletonTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101477)

Комментарий исходника

```
Override OnDrop for drag and drop of sockets and meshes onto bones
```

<a id="sym-1101492"></a>

## SSkeletonTreeRow::DoesItemHaveChildren

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 65 · prototype

```
int32 SSkeletonTreeRow::DoesItemHaveChildren() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101479)

Комментарий исходника

```
Override DoesItemHaveChildren to add expander to in-line editors
```

<a id="sym-1101493"></a>

## SSkeletonTreeRow::IsItemExpanded

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 68 · prototype

```
bool SSkeletonTreeRow::IsItemExpanded() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101480)

Комментарий исходника

```
@return true if the corresponding item is expanded; false otherwise
```

<a id="sym-1101494"></a>

## SSkeletonTreeRow::ToggleExpansion

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 71 · prototype

```
void SSkeletonTreeRow::ToggleExpansion()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101481)

Комментарий исходника

```
Toggle the expansion of the item associated with this row
```

<a id="sym-1101495"></a>

## SSkeletonTreeRow::OnDragDetected

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 76 · prototype

```
FReply SSkeletonTreeRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101478)

Комментарий исходника

```
Handler for starting a drag/drop action
```

<a id="sym-1101496"></a>

## SSkeletonTreeRow::GetEditableSkeleton

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 79 · function

```
TSharedRef<class IEditableSkeleton> SSkeletonTreeRow::GetEditableSkeleton() const
```

AST · строки 79–79

```
79 Возвращает Item.Pin()->GetEditableSkeleton()
```

<a id="sym-1101497"></a>

## SSkeletonTreeRow::GetSkeletonTree

Source/Editor/SkeletonEditor/Private/SSkeletonTreeRow.h, строка 82 · function

```
TSharedRef<class ISkeletonTree> SSkeletonTreeRow::GetSkeletonTree() const
```

AST · строки 82–82

```
82 Возвращает Item.Pin()->GetSkeletonTree()
```

<a id="sym-1101498"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletonEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1101499"></a>

## FSkeletonEditor::FSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 56 · function

```
FSkeletonEditor::FSkeletonEditor()
```

AST · строки 56–63

```
58 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
59 Если (Editor != nullptr)
61   Вызывает Editor->RegisterForUndo(this)
```

<a id="sym-1101500"></a>

## FSkeletonEditor::~FSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 65 · function

```
FSkeletonEditor::~FSkeletonEditor()
```

AST · строки 65–77

```
67 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
68 Если (Editor != nullptr)
70   Вызывает Editor->UnregisterForUndo(this)
72 Если (PersonaToolkit.IsValid())
74   Объявляет — constexpr bool bSetPreviewMeshInAsset = false;
75   Вызывает PersonaToolkit->SetPreviewMesh(nullptr, bSetPreviewMeshInAsset)
```

<a id="sym-1101501"></a>

## FSkeletonEditor::HandleOpenNewAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 79 · function

```
void FSkeletonEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

AST · строки 79–82

```
81 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InNewAsset)
```

<a id="sym-1101502"></a>

## FSkeletonEditor::RegisterTabSpawners

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 84 · function

```
void FSkeletonEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 84–89

```
86 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SkeletonEditor", "Skeleton Editor"))
88 Вызывает FAssetEditorToolkit::RegisterTabSpawners( InTabManager )
```

<a id="sym-1101503"></a>

## FSkeletonEditor::UnregisterTabSpawners

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 91 · function

```
void FSkeletonEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-1101504"></a>

## FSkeletonEditor::InitSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 96 · function

```
void FSkeletonEditor::InitSkeletonEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USkeleton * InSkeleton)
```

AST · строки 96–153

```
98 Записывает в Skeleton значение InSkeleton
100 Объявляет — FPersonaToolkitArgs PersonaToolkitArgs;
101 Записывает в PersonaToolkitArgs.OnPreviewSceneSettingsCustomized значение FOnPreviewSceneSettingsCustomized::FDelegate::CreateSP(this, &FSkeletonEditor::HandleOnPreviewSceneSettingsCustomized)
103 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
104 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InSkeleton, PersonaToolkitArgs)
106 Вызывает PersonaToolkit->GetPreviewScene()->SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode::ReferencePose)
108 Вызывает PersonaModule.RecordAssetOpened(FAssetData(InSkeleton))
110 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
111 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(this, &FSkeletonEditor::HandleSelectionChanged)
112 Записывает в SkeletonTreeArgs.PreviewScene значение PersonaToolkit->GetPreviewScene()
113 Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
118 Записывает в SkeletonTreeArgs.Extenders значение MakeShared<FExtender>()
119 Вызывает SkeletonTreeArgs.Extenders->AddMenuExtension( TEXT("SkeletonTreeContextMenu"), EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateLambda([](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("AssetSection", "Asset")); { InMenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().RemoveUnusedBones); InMenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().UpdateSkeletonRefPose); } InMenuBuilder.EndSection(); }))
133 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
134 Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
136 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
137 Объявляет — const bool bCreateDefaultToolbar = true;
138 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, SkeletonEditorAppIdentifier, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InSkeleton)
140 Вызывает BindCommands()
142 Вызывает AddApplicationMode( SkeletonEditorModes::SkeletonEditorMode, MakeShareable(new FSkeletonEditorMode(SharedThis(this), SkeletonTree.ToSharedRef())))
146 Вызывает SetCurrentMode(SkeletonEditorModes::SkeletonEditorMode)
148 Вызывает ExtendMenu()
149 Вызывает ExtendToolbar()
150 Вызывает RegenerateMenusAndToolbars()
152 Вызывает PersonaToolkit->GetPreviewScene()->SetAllowMeshHitProxies(false)
```

<a id="sym-1101505"></a>

## FSkeletonEditor::InitSkeletonEditor::__anon88b83f7d0102

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 124 · function

```
FSkeletonEditor::InitSkeletonEditor::__anon88b83f7d0102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — []
125 Вызывает InMenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("AssetSection", "Asset"))
127 Вызывает InMenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().RemoveUnusedBones)
128 Вызывает InMenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().UpdateSkeletonRefPose)
130 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1101506"></a>

## FSkeletonEditor::GetToolkitFName

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 155 · function

```
FName FSkeletonEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SkeletonEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FName("SkeletonEditor")
```

<a id="sym-1101507"></a>

## FSkeletonEditor::GetBaseToolkitName

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 160 · function

```
FText FSkeletonEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "SkeletonEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает LOCTEXT("AppLabel", "SkeletonEditor")
```

<a id="sym-1101508"></a>

## FSkeletonEditor::GetWorldCentricTabPrefix

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 165 · function

```
FString FSkeletonEditor::GetWorldCentricTabPrefix() const
```

AST · строки 165–168

```
167 Возвращает LOCTEXT("WorldCentricTabPrefix", "SkeletonEditor ").ToString()
```

<a id="sym-1101509"></a>

## FSkeletonEditor::GetWorldCentricTabColorScale

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 170 · function

```
FLinearColor FSkeletonEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1101510"></a>

## FSkeletonEditor::InitToolMenuContext

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 175 · function

```
void FSkeletonEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 175–186

```
177 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
179 Объявляет — UPersonaToolMenuContext* PersonaContext = NewObject<UPersonaToolMenuContext>();
180 Вызывает PersonaContext->SetToolkit(GetPersonaToolkit())
181 Вызывает MenuContext.AddObject(PersonaContext)
183 Объявляет — USkeletonToolMenuContext* SkeletonContext = NewObject<USkeletonToolMenuContext>();
184 Записывает в SkeletonContext->SkeletonEditor значение SharedThis(this)
185 Вызывает MenuContext.AddObject(SkeletonContext)
```

<a id="sym-1101511"></a>

## FSkeletonEditor::BindCommands

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 188 · function

```
void FSkeletonEditor::BindCommands()
```

AST · строки 188–213

```
190 Вызывает FSkeletonEditorCommands::Register()
192 Вызывает ToolkitCommands->MapAction( FSkeletonEditorCommands::Get().RemoveUnusedBones, FExecuteAction::CreateSP(this, &FSkeletonEditor::RemoveUnusedBones), FCanExecuteAction::CreateSP(this, &FSkeletonEditor::CanRemoveBones))
196 Вызывает ToolkitCommands->MapAction(FSkeletonEditorCommands::Get().TestSkeletonCurveMetaDataForUse, FExecuteAction::CreateSP(this, &FSkeletonEditor::TestSkeletonCurveMetaDataForUse))
199 Вызывает ToolkitCommands->MapAction(FSkeletonEditorCommands::Get().UpdateSkeletonRefPose, FExecuteAction::CreateSP(this, &FSkeletonEditor::UpdateSkeletonRefPose))
202 Вызывает ToolkitCommands->MapAction(FSkeletonEditorCommands::Get().AnimNotifyWindow, FExecuteAction::CreateSP(this, &FSkeletonEditor::OnAnimNotifyWindow))
205 Вызывает ToolkitCommands->MapAction(FSkeletonEditorCommands::Get().Retargeting, FExecuteAction::CreateSP(this, &FSkeletonEditor::OnRetargetManager))
208 Вызывает ToolkitCommands->MapAction(FSkeletonEditorCommands::Get().ImportMesh, FExecuteAction::CreateSP(this, &FSkeletonEditor::OnImportAsset))
211 Вызывает ToolkitCommands->MapAction(FPersonaCommonCommands::Get().TogglePlay, FExecuteAction::CreateRaw(&GetPersonaToolkit()->GetPreviewScene().Get(), &IPersonaPreviewScene::TogglePlayback))
```

<a id="sym-1101512"></a>

## FSkeletonEditor::GetSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 215 · function

```
TSharedPtr<FSkeletonEditor> FSkeletonEditor::GetSkeletonEditor(const FToolMenuContext & InMenuContext)
```

AST · строки 215–226

```
217 Если (USkeletonToolMenuContext* Context = InMenuContext.FindContext<USkeletonToolMenuContext>())
219   Если (Context->SkeletonEditor.IsValid())
221     Возвращает StaticCastSharedPtr<FSkeletonEditor>(Context->SkeletonEditor.Pin())
225 Возвращает TSharedPtr<FSkeletonEditor>()
```

<a id="sym-1101513"></a>

## FSkeletonEditor::ExtendToolbar

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 228 · function

```
void FSkeletonEditor::ExtendToolbar()
```

AST · строки 228–293

```
230 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
233 Объявляет — FName ParentName;
234 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
236 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
237 Объявляет — const FToolMenuInsert SectionInsertLocation("Asset", EToolMenuInsertType::After);
240 Вызывает ToolMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { TSharedPtr<FSkeletonEditor> SkeletonEditor = GetSkeletonEditor(InToolMenu->Context); if (SkeletonEditor.IsValid() && SkeletonEditor->PersonaToolkit.IsValid()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); PersonaModule.AddCommonToolbarExtensions(InToolMenu); } }), SectionInsertLocation)
252 Объявляет — FToolMenuSection& SkeletonSection = ToolMenu->AddSection("Skeleton", LOCTEXT("ToolbarSkeletonSectionLabel", "Skeleton"), SectionInsertLocation);
253 Вызывает SkeletonSection.AddEntry(FToolMenuEntry::InitToolBarButton(FSkeletonEditorCommands::Get().AnimNotifyWindow))
254 Вызывает SkeletonSection.AddEntry(FToolMenuEntry::InitToolBarButton(FSkeletonEditorCommands::Get().Retargeting, LOCTEXT("Toolbar_RetargetManager", "Retarget Manager")))
255 Вызывает SkeletonSection.AddEntry(FToolMenuEntry::InitToolBarButton(FSkeletonEditorCommands::Get().ImportMesh))
259 Если (ToolbarExtender.IsValid())
261   Вызывает RemoveToolbarExtender(ToolbarExtender)
262   Вызывает ToolbarExtender.Reset()
265 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
267 Вызывает AddToolbarExtender(ToolbarExtender)
269 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
270 Вызывает AddToolbarExtender(SkeletonEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
272 Объявляет — TArray<ISkeletonEditorModule::FSkeletonEditorToolbarExtender> ToolbarExtenderDelegates = SkeletonEditorModule.GetAllSkeletonEditorToolbarExtenders();
274 Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
276   Если (ToolbarExtenderDelegate.IsBound())
278     Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
282 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(Skeleton); AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily)); } ))
```

<a id="sym-1101514"></a>

## FSkeletonEditor::ExtendToolbar::__anon88b83f7d0202

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 241 · function

```
FSkeletonEditor::ExtendToolbar::__anon88b83f7d0202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 241–248

```
240 Захват лямбды — []
242 Объявляет — TSharedPtr<FSkeletonEditor> SkeletonEditor = GetSkeletonEditor(InToolMenu->Context);
243 Если (SkeletonEditor.IsValid() && SkeletonEditor->PersonaToolkit.IsValid())
245   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
246   Вызывает PersonaModule.AddCommonToolbarExtensions(InToolMenu)
```

<a id="sym-1101515"></a>

## FSkeletonEditor::ExtendToolbar::__anon88b83f7d0302

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 287 · function

```
FSkeletonEditor::ExtendToolbar::__anon88b83f7d0302(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 287–291

```
286 Захват лямбды — [this]
288 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
289 Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(Skeleton);
290 Вызывает AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily))
```

<a id="sym-1101516"></a>

## FSkeletonEditor::ExtendMenu

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 295 · function

```
void FSkeletonEditor::ExtendMenu()
```

AST · строки 295–325

```
297 Записывает в MenuExtender значение MakeShareable(new FExtender)
299 Операция — struct Local { static void ExtendMenu(FMenuBuilder& MenuBuilder) { // View MenuBuilder.BeginSection("SkeletonEditor", LOCTEXT("SkeletonEditorAssetMenu_Skeleton", "Skeleton")); { MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().RemoveUnusedBones); MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().UpdateSkeletonRefPose); MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().TestSkeletonCurveMetaDataForUse); } MenuBuilder.EndSection(); } }
314 Вызывает MenuExtender->AddMenuExtension( "AssetEditorActions", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::ExtendMenu) )
321 Вызывает AddMenuExtender(MenuExtender)
323 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::GetModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
324 Вызывает AddMenuExtender(SkeletonEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1101517"></a>

## FSkeletonEditor::ExtendMenu::Local::ExtendMenu

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 301 · function

```
void FSkeletonEditor::ExtendMenu::Local::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 301–311

```
304 Вызывает MenuBuilder.BeginSection("SkeletonEditor", LOCTEXT("SkeletonEditorAssetMenu_Skeleton", "Skeleton"))
306 Вызывает MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().RemoveUnusedBones)
307 Вызывает MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().UpdateSkeletonRefPose)
308 Вызывает MenuBuilder.AddMenuEntry(FSkeletonEditorCommands::Get().TestSkeletonCurveMetaDataForUse)
310 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1101518"></a>

## FSkeletonEditor::HandleGetAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 327 · function

```
UObject * FSkeletonEditor::HandleGetAsset()
```

Возвращает результат GetEditingObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает GetEditingObject()
```

<a id="sym-1101519"></a>

## FSkeletonEditor::HandleObjectsSelected

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 332 · function

```
void FSkeletonEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 332–338

```
334 Если (DetailsView.IsValid())
336   Вызывает DetailsView->SetObjects(InObjects)
```

<a id="sym-1101520"></a>

## FSkeletonEditor::HandleObjectSelected

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 340 · function

```
void FSkeletonEditor::HandleObjectSelected(UObject * InObject)
```

AST · строки 340–346

```
342 Если (DetailsView.IsValid())
344   Вызывает DetailsView->SetObject(InObject)
```

<a id="sym-1101521"></a>

## FSkeletonEditor::HandleSelectionChanged

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 348 · function

```
void FSkeletonEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 348–358

```
350 Вызывает RouteTreeSelectionToModeManager(InSelectedItems)
352 Если (DetailsView.IsValid())
354   Объявляет — TArray<UObject*> Objects;
355   Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); })
356   Вызывает DetailsView->SetObjects(Objects)
```

<a id="sym-1101522"></a>

## FSkeletonEditor::HandleSelectionChanged::__anon88b83f7d0402

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 355 · function

```
FSkeletonEditor::HandleSelectionChanged::__anon88b83f7d0402(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1101522)

<a id="sym-1101523"></a>

## FSkeletonEditor::HandleSelectionChanged::__anon88b83f7d0502

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 355 · function

```
FSkeletonEditor::HandleSelectionChanged::__anon88b83f7d0502(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1101523)

<a id="sym-1101524"></a>

## FSkeletonEditor::PostUndo

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 360 · function

```
void FSkeletonEditor::PostUndo(bool bSuccess)
```

Передаёт управление OnPostUndo.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1101525"></a>

## FSkeletonEditor::PostRedo

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 365 · function

```
void FSkeletonEditor::PostRedo(bool bSuccess)
```

Передаёт управление OnPostUndo.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает OnPostUndo.Broadcast()
```

<a id="sym-1101526"></a>

## FSkeletonEditor::Tick

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 370 · function

```
void FSkeletonEditor::Tick(float DeltaTime)
```

AST · строки 370–373

```
372 Вызывает GetPersonaToolkit()->GetPreviewScene()->InvalidateViews()
```

<a id="sym-1101527"></a>

## FSkeletonEditor::GetStatId

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 375 · function

```
TStatId FSkeletonEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSkeletonEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSkeletonEditor, STATGROUP_Tickables)
```

<a id="sym-1101528"></a>

## FSkeletonEditor::CanRemoveBones

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 380 · function

```
bool FSkeletonEditor::CanRemoveBones() const
```

AST · строки 380–384

```
382 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
383 Возвращает PreviewMeshComponent && PreviewMeshComponent->GetSkeletalMeshAsset()
```

<a id="sym-1101529"></a>

## FSkeletonEditor::RemoveUnusedBones

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 386 · function

```
void FSkeletonEditor::RemoveUnusedBones()
```

AST · строки 386–389

```
388 Вызывает GetSkeletonTree()->GetEditableSkeleton()->RemoveUnusedBones()
```

<a id="sym-1101530"></a>

## FSkeletonEditor::TestSkeletonCurveMetaDataForUse

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 391 · function

```
void FSkeletonEditor::TestSkeletonCurveMetaDataForUse() const
```

AST · строки 391–395

```
393 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
394 Вызывает PersonaModule.TestSkeletonCurveMetaDataForUse(GetSkeletonTree()->GetEditableSkeleton())
```

<a id="sym-1101531"></a>

## FSkeletonEditor::UpdateSkeletonRefPose

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 397 · function

```
void FSkeletonEditor::UpdateSkeletonRefPose()
```

AST · строки 397–403

```
399 Если (PersonaToolkit->GetPreviewMeshComponent()->GetSkeletalMeshAsset())
401   Вызывает GetSkeletonTree()->GetEditableSkeleton()->UpdateSkeletonReferencePose(PersonaToolkit->GetPreviewMeshComponent()->GetSkeletalMeshAsset())
```

<a id="sym-1101532"></a>

## FSkeletonEditor::OnAnimNotifyWindow

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 405 · function

```
void FSkeletonEditor::OnAnimNotifyWindow()
```

Передаёт управление InvokeTab с аргументами SkeletonEditorTabs::AnimNotifiesTab. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает InvokeTab(SkeletonEditorTabs::AnimNotifiesTab)
```

<a id="sym-1101533"></a>

## FSkeletonEditor::OnRetargetManager

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 410 · function

```
void FSkeletonEditor::OnRetargetManager()
```

Передаёт управление InvokeTab с аргументами SkeletonEditorTabs::RetargetManagerTab. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает InvokeTab(SkeletonEditorTabs::RetargetManagerTab)
```

<a id="sym-1101534"></a>

## FSkeletonEditor::OnImportAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 415 · function

```
void FSkeletonEditor::OnImportAsset()
```

AST · строки 415–419

```
417 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
418 Вызывает PersonaModule.ImportNewAsset(Skeleton, FBXIT_SkeletalMesh)
```

<a id="sym-1101535"></a>

## FSkeletonEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 421 · function

```
void FSkeletonEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder)
```

Передаёт управление DetailBuilder.HideCategory с аргументами "Animation Blueprint". Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает DetailBuilder.HideCategory("Animation Blueprint")
```

<a id="sym-1101536"></a>

## FSkeletonEditor::HandleDetailsCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 426 · function

```
void FSkeletonEditor::HandleDetailsCreated(const TSharedRef<IDetailsView> & InDetailsView)
```

Выполняет присваивание DetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 426–429

```
428 Записывает в DetailsView значение InDetailsView
```

<a id="sym-1101537"></a>

## FSkeletonEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 431 · function

```
void FSkeletonEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<IAnimationSequenceBrowser> & InSequenceBrowser)
```

Выполняет присваивание SequenceBrowser из InSequenceBrowser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в SequenceBrowser значение InSequenceBrowser
```

<a id="sym-1101538"></a>

## FSkeletonEditor::HandleViewportCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 436 · function

```
void FSkeletonEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InViewport)
```

AST · строки 436–442

```
438 Записывает в Viewport значение InViewport
441 Вызывает InViewport->GetViewportClient().ReceivedFocus(InViewport->GetViewportClient().Viewport)
```

<a id="sym-1101539"></a>

## FSkeletonEditor::AddViewportOverlayWidget

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 444 · function

```
void FSkeletonEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 444–450

```
446 Если (Viewport.IsValid())
448   Вызывает Viewport->AddOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-1101540"></a>

## FSkeletonEditor::RemoveViewportOverlayWidget

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 452 · function

```
void FSkeletonEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

AST · строки 452–458

```
454 Если (Viewport.IsValid())
456   Вызывает Viewport->RemoveOverlayWidget(InOverlaidWidget)
```

<a id="sym-1101541"></a>

## FSkeletonEditor::GetAssetBrowser

Source/Editor/SkeletonEditor/Private/SkeletonEditor.cpp, строка 460 · function

```
IAnimationSequenceBrowser * FSkeletonEditor::GetAssetBrowser() const
```

AST · строки 460–463

```
462 Возвращает SequenceBrowser.Pin().Get()
```

<a id="sym-1101542"></a>

## FSkeletonEditor::FSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 49 · prototype

```
FSkeletonEditor::FSkeletonEditor()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101499)

<a id="sym-1101543"></a>

## FSkeletonEditor::~FSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 51 · prototype

```
FSkeletonEditor::~FSkeletonEditor()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101500)

<a id="sym-1101544"></a>

## FSkeletonEditor::InitSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 54 · prototype

```
void FSkeletonEditor::InitSkeletonEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101504)

Комментарий исходника

```
Edits the specified Skeleton object
```

<a id="sym-1101545"></a>

## FSkeletonEditor::GetPersonaToolkit

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 57 · function

```
TSharedRef<class IPersonaToolkit> FSkeletonEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-1101546"></a>

## FSkeletonEditor::RegisterTabSpawners

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 60 · prototype

```
void FSkeletonEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101502)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1101547"></a>

## FSkeletonEditor::UnregisterTabSpawners

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 61 · prototype

```
void FSkeletonEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101503)

<a id="sym-1101548"></a>

## FSkeletonEditor::GetToolkitFName

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 62 · prototype

```
FName FSkeletonEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101506)

<a id="sym-1101549"></a>

## FSkeletonEditor::GetBaseToolkitName

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 63 · prototype

```
FText FSkeletonEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101507)

<a id="sym-1101550"></a>

## FSkeletonEditor::GetWorldCentricTabPrefix

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 64 · prototype

```
FString FSkeletonEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101508)

<a id="sym-1101551"></a>

## FSkeletonEditor::GetWorldCentricTabColorScale

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 65 · prototype

```
FLinearColor FSkeletonEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101509)

<a id="sym-1101552"></a>

## FSkeletonEditor::InitToolMenuContext

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 66 · prototype

```
void FSkeletonEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101510)

<a id="sym-1101553"></a>

## FSkeletonEditor::GetAssetBrowser

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 68 · prototype

```
IAnimationSequenceBrowser * FSkeletonEditor::GetAssetBrowser() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101541)

<a id="sym-1101554"></a>

## FSkeletonEditor::HandleOpenNewAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 71 · prototype

```
void FSkeletonEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101501)

Комментарий исходника

```
Handle opening a new asset from the asset browser
```

<a id="sym-1101555"></a>

## FSkeletonEditor::PostUndo

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 74 · prototype

```
void FSkeletonEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101524)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1101556"></a>

## FSkeletonEditor::PostRedo

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 75 · prototype

```
void FSkeletonEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101525)

<a id="sym-1101557"></a>

## FSkeletonEditor::Tick

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 78 · prototype

```
void FSkeletonEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101526)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-1101558"></a>

## FSkeletonEditor::GetStatId

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 79 · prototype

```
TStatId FSkeletonEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101527)

<a id="sym-1101559"></a>

## FSkeletonEditor::GetTickableTickType

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 80 · function

```
ETickableTickType FSkeletonEditor::GetTickableTickType() const
```

AST · строки 80–80

```
80 Возвращает ETickableTickType::Always
```

<a id="sym-1101560"></a>

## FSkeletonEditor::GetDocumentationLink

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 83 · function

```
FString FSkeletonEditor::GetDocumentationLink() const
```

AST · строки 83–86

```
85 Возвращает FString(TEXT("AnimatingObjects/SkeletalMeshAnimation/Persona/Modes/Skeleton"))
```

<a id="sym-1101561"></a>

## FSkeletonEditor::GetSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 89 · function

```
TSharedRef<class ISkeletonTree> FSkeletonEditor::GetSkeletonTree() const
```

Возвращает результат SkeletonTree.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает SkeletonTree.ToSharedRef()
```

<a id="sym-1101562"></a>

## FSkeletonEditor::HandleGetAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 91 · prototype

```
UObject * FSkeletonEditor::HandleGetAsset()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101518)

<a id="sym-1101563"></a>

## FSkeletonEditor::HandleObjectsSelected

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 94 · prototype

```
void FSkeletonEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101519)

<a id="sym-1101564"></a>

## FSkeletonEditor::HandleObjectSelected

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 96 · prototype

```
void FSkeletonEditor::HandleObjectSelected(UObject * InObject)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101520)

<a id="sym-1101565"></a>

## FSkeletonEditor::HandleSelectionChanged

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 98 · prototype

```
void FSkeletonEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101521)

<a id="sym-1101566"></a>

## FSkeletonEditor::HandleDetailsCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 100 · prototype

```
void FSkeletonEditor::HandleDetailsCreated(const TSharedRef<class IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101536)

<a id="sym-1101567"></a>

## FSkeletonEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 102 · prototype

```
void FSkeletonEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<class IAnimationSequenceBrowser> & InSequenceBrowser)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101537)

<a id="sym-1101568"></a>

## FSkeletonEditor::HandleViewportCreated

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 104 · prototype

```
void FSkeletonEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InViewport)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101538)

<a id="sym-1101569"></a>

## FSkeletonEditor::AddViewportOverlayWidget

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 107 · prototype

```
void FSkeletonEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101539)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1101570"></a>

## FSkeletonEditor::RemoveViewportOverlayWidget

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 108 · prototype

```
void FSkeletonEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101540)

<a id="sym-1101571"></a>

## FSkeletonEditor::ExtendMenu

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 111 · prototype

```
void FSkeletonEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101516)

<a id="sym-1101572"></a>

## FSkeletonEditor::ExtendToolbar

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 113 · prototype

```
void FSkeletonEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101513)

<a id="sym-1101573"></a>

## FSkeletonEditor::BindCommands

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 115 · prototype

```
void FSkeletonEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101511)

<a id="sym-1101574"></a>

## FSkeletonEditor::CanRemoveBones

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 117 · prototype

```
bool FSkeletonEditor::CanRemoveBones() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101528)

<a id="sym-1101575"></a>

## FSkeletonEditor::RemoveUnusedBones

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 119 · prototype

```
void FSkeletonEditor::RemoveUnusedBones()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101529)

<a id="sym-1101576"></a>

## FSkeletonEditor::TestSkeletonCurveMetaDataForUse

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 121 · prototype

```
void FSkeletonEditor::TestSkeletonCurveMetaDataForUse() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101530)

<a id="sym-1101577"></a>

## FSkeletonEditor::UpdateSkeletonRefPose

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 123 · prototype

```
void FSkeletonEditor::UpdateSkeletonRefPose()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101531)

<a id="sym-1101578"></a>

## FSkeletonEditor::OnAnimNotifyWindow

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 125 · prototype

```
void FSkeletonEditor::OnAnimNotifyWindow()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101532)

<a id="sym-1101579"></a>

## FSkeletonEditor::OnRetargetManager

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 127 · prototype

```
void FSkeletonEditor::OnRetargetManager()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101533)

<a id="sym-1101580"></a>

## FSkeletonEditor::OnImportAsset

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 129 · prototype

```
void FSkeletonEditor::OnImportAsset()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101534)

<a id="sym-1101581"></a>

## FSkeletonEditor::HandleOnPreviewSceneSettingsCustomized

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 131 · prototype

```
void FSkeletonEditor::HandleOnPreviewSceneSettingsCustomized(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101535)

<a id="sym-1101582"></a>

## FSkeletonEditor::GetSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditor.h, строка 133 · prototype

```
TSharedPtr<FSkeletonEditor> FSkeletonEditor::GetSkeletonEditor(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101512)

<a id="sym-1101583"></a>

## FSkeletonEditorCommands::RegisterCommands

Source/Editor/SkeletonEditor/Private/SkeletonEditorCommands.cpp, строка 11 · function

```
void FSkeletonEditorCommands::RegisterCommands()
```

AST · строки 11–22

```
14 Вызывает UI_COMMAND(ChangeSkeletonPreviewMesh, "Set Preview Mesh as Default", "Changes the skeletons default preview mesh to the current open preview mesh. The skeleton will require saving after this action.", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(RemoveUnusedBones, "Remove Unused Bones from Skeleton", "Removes any bones from the skeleton that are not used by any of its meshes. The skeleton and associated animations will require saving after this action.", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(TestSkeletonCurveMetaDataForUse, "Test Skeleton Curve Metadata for Use", "Iterates over all Animations and Meshes for this skeleton to look for unused morph/material curves", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(AnimNotifyWindow, "Anim Notifies", "You can manage animation notifies that belong to the skeleton.", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(Retargeting, "Retargeting", "Edit Compatible Skeletons and Retarget Sources for skeletal meshes using this skeleton. ", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(ImportMesh, "Import Mesh", "Import new mesh for this skeleton. ", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(UpdateSkeletonRefPose, "Update Skeleton RefPose", "Update Skeleton ref pose based on current preview mesh", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1101584"></a>

## FSkeletonEditorCommands::FSkeletonEditorCommands

Source/Editor/SkeletonEditor/Private/SkeletonEditorCommands.h, строка 18 · function

```
FSkeletonEditorCommands::FSkeletonEditorCommands()
```

AST · строки 18–21

```
19 Инициализирует — : TCommands<FSkeletonEditorCommands>(TEXT("SkeletonEditor"), NSLOCTEXT("Contexts", "SkeletonEditor", "Skeleton Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-1101585"></a>

## FSkeletonEditorCommands::RegisterCommands

Source/Editor/SkeletonEditor/Private/SkeletonEditorCommands.h, строка 23 · prototype

```
void FSkeletonEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101583)

<a id="sym-1101586"></a>

## FSkeletonEditorMode::FSkeletonEditorMode

Source/Editor/SkeletonEditor/Private/SkeletonEditorMode.cpp, строка 14 · function

```
FSkeletonEditorMode::FSkeletonEditorMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<ISkeletonTree> InSkeletonTree)
```

AST · строки 14–116

```
15 Инициализирует — : FApplicationMode(SkeletonEditorModes::SkeletonEditorMode)
17 Объявляет — FWorkflowAllowedTabSet& TabFactories = ApplicationModeTabFactories;
19 Объявляет — TSharedRef<FSkeletonEditor> SkeletonEditor = StaticCastSharedRef<FSkeletonEditor>(InHostingApp);
21 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
22 Вызывает TabFactories.RegisterFactory(SkeletonEditorModule.CreateSkeletonTreeTabFactory(InHostingApp, InSkeletonTree))
24 Объявляет — FOnObjectsSelected OnObjectsSelected = FOnObjectsSelected::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleObjectsSelected);
25 Объявляет — FOnObjectSelected OnObjectSelected = FOnObjectSelected::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleObjectSelected);
26 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
27 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleDetailsCreated)))
29 Объявляет — FPersonaViewportArgs ViewportArgs(SkeletonEditor->GetPersonaToolkit()->GetPreviewScene());
30 Записывает в ViewportArgs.ContextName значение TEXT("SkeletonEditor.Viewport")
31 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleViewportCreated)
33 Вызывает PersonaModule.RegisterPersonaViewportTabFactories(TabFactories, InHostingApp, ViewportArgs)
35 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimNotifiesTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), OnObjectsSelected))
36 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, SkeletonEditor->GetPersonaToolkit()->GetPreviewScene()))
37 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateRetargetSourcesTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), SkeletonEditor->OnPostUndo))
38 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateCurveMetadataEditorTabFactory(InHostingApp, SkeletonEditor->HandleGetAsset(), SkeletonEditor->GetPersonaToolkit()->GetPreviewScene(), OnObjectsSelected))
39 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateSkeletonSlotNamesTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), OnObjectSelected))
40 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAssetDetailsTabFactory(InHostingApp, FOnGetAsset::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleGetAsset), FOnDetailsCreated()))
41 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimationAssetBrowserTabFactory(InHostingApp, SkeletonEditor->GetPersonaToolkit(), FOnOpenNewAsset::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleOpenNewAsset), FOnAnimationSequenceBrowserCreated::CreateSP(&SkeletonEditor.Get(), &FSkeletonEditor::HandleAnimationSequenceBrowserCreated), true))
42 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimAssetFindReplaceTabFactory(InHostingApp, FAnimAssetFindReplaceConfig()))
43 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateCurveViewerTabFactory(InHostingApp, InSkeletonTree->GetEditableSkeleton(), SkeletonEditor->GetPersonaToolkit()->GetPreviewScene(), OnObjectsSelected))
45 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_SkeletonEditor_Layout_v1.5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(SkeletonEditorTabs::SkeletonTreeTab, ETabState::OpenedTab) ->AddTab(SkeletonEditorTabs::RetargetManagerTab, ETabState::ClosedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.6f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(SkeletonEditorTabs::ViewportTab, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletonEditorTabs::FindReplaceTab, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletonEditorTabs::DetailsTab, ETabState::OpenedTab) ->AddTab(SkeletonEditorTabs::CurveDebuggerTab, ETabState::ClosedTab) ->AddTab(SkeletonEditorTabs::AdvancedPreviewTab, ETabState::OpenedTab) ->SetForegroundTab(SkeletonEditorTabs::DetailsTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(false) ->AddTab(SkeletonEditorTabs::AnimNotifiesTab, ETabState::OpenedTab) ->AddTab(SkeletonEditorTabs::AssetBrowserTab, ETabState::OpenedTab) ->AddTab(SkeletonEditorTabs::CurveMetadataTab, ETabState::OpenedTab) ->AddTab(SkeletonEditorTabs::SlotNamesTab, ETabState::ClosedTab) ) ) ) )
112 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
113 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
114 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
115 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-1101587"></a>

## FSkeletonEditorMode::RegisterTabFactories

Source/Editor/SkeletonEditor/Private/SkeletonEditorMode.cpp, строка 118 · function

```
void FSkeletonEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 118–126

```
120 Если (TSharedPtr<FWorkflowCentricApplication> HostingApp = GetHost())
122   Объявляет — TSharedRef<FTabManager> TabManager = InTabManager.ToSharedRef();
123   Вызывает HostingApp->RegisterTabSpawners(TabManager)
124   Вызывает RegisterTabFactoriesWithAppAndManager(HostingApp.Get(), TabManager)
```

<a id="sym-1101588"></a>

## FSkeletonEditorMode::FSkeletonEditorMode

Source/Editor/SkeletonEditor/Private/SkeletonEditorMode.h, строка 13 · prototype

```
FSkeletonEditorMode::FSkeletonEditorMode(TSharedRef<class FWorkflowCentricApplication> InHostingApp,TSharedRef<class ISkeletonTree> InSkeletonTree)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101586)

<a id="sym-1101589"></a>

## FSkeletonEditorMode::RegisterTabFactories

Source/Editor/SkeletonEditor/Private/SkeletonEditorMode.h, строка 16 · prototype

```
void FSkeletonEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101587)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1101590"></a>

## FSkeletonEditorModule::FSkeletonEditorModule

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 24 · function

```
FSkeletonEditorModule::FSkeletonEditorModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1101591"></a>

## FSkeletonEditorModule::StartupModule

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 29 · function

```
void FSkeletonEditorModule::StartupModule()
```

AST · строки 29–36

```
31 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
32 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
34 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Вызывает PropertyModule.RegisterCustomClassLayout(UBoneProxy::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FBoneProxyDetailsCustomization::MakeInstance))
```

<a id="sym-1101592"></a>

## FSkeletonEditorModule::ShutdownModule

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 39 · function

```
void FSkeletonEditorModule::ShutdownModule()
```

AST · строки 39–53

```
41 Вызывает MenuExtensibilityManager.Reset()
42 Вызывает ToolBarExtensibilityManager.Reset()
44 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
46   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
48   Если (UObjectInitialized())
50     Вызывает PropertyModule.UnregisterCustomClassLayout(UBoneProxy::StaticClass()->GetFName())
```

<a id="sym-1101593"></a>

## FSkeletonEditorModule::CreateSkeletonEditor

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 55 · function

```
TSharedRef<ISkeletonEditor> FSkeletonEditorModule::CreateSkeletonEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USkeleton * InSkeleton)
```

AST · строки 55–60

```
57 Объявляет — TSharedRef<FSkeletonEditor> SkeletonEditor(new FSkeletonEditor());
58 Вызывает SkeletonEditor->InitSkeletonEditor(Mode, InitToolkitHost, InSkeleton)
59 Возвращает SkeletonEditor
```

<a id="sym-1101594"></a>

## FSkeletonEditorModule::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 62 · function

```
TSharedRef<ISkeletonTree> FSkeletonEditorModule::CreateSkeletonTree(USkeleton * InSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 62–65

```
64 Возвращает FSkeletonTreeManager::Get().CreateSkeletonTree(InSkeleton, InSkeletonTreeArgs)
```

<a id="sym-1101595"></a>

## FSkeletonEditorModule::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 67 · function

```
TSharedRef<ISkeletonTree> FSkeletonEditorModule::CreateSkeletonTree(const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 67–70

```
69 Возвращает FSkeletonTreeManager::Get().CreateSkeletonTree(InEditableSkeleton, InSkeletonTreeArgs)
```

<a id="sym-1101596"></a>

## FSkeletonEditorModule::CreateSkeletonTreeTabFactory

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 72 · function

```
TSharedRef<class FWorkflowTabFactory> FSkeletonEditorModule::CreateSkeletonTreeTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<ISkeletonTree> & InSkeletonTree)
```

AST · строки 72–75

```
74 Возвращает MakeShareable(new FSkeletonTreeSummoner(InHostingApp, InSkeletonTree))
```

<a id="sym-1101597"></a>

## FSkeletonEditorModule::CreateEditableSkeleton

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 77 · function

```
TSharedRef<IEditableSkeleton> FSkeletonEditorModule::CreateEditableSkeleton(USkeleton * InSkeleton)
```

AST · строки 77–80

```
79 Возвращает FSkeletonTreeManager::Get().CreateEditableSkeleton(InSkeleton)
```

<a id="sym-1101598"></a>

## FSkeletonEditorModule::CreateBlendProfilePicker

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 82 · function

```
TSharedRef<SWidget> FSkeletonEditorModule::CreateBlendProfilePicker(USkeleton * InSkeleton,const FBlendProfilePickerArgs & InArgs)
```

AST · строки 82–86

```
84 Объявляет — TSharedRef<FEditableSkeleton> EditableSkeleton = FSkeletonTreeManager::Get().CreateEditableSkeleton(InSkeleton);
85 Возвращает EditableSkeleton->CreateBlendProfilePicker(InArgs)
```

<a id="sym-1101599"></a>

## FSkeletonEditorModule::GetAllSkeletonEditorToolbarExtenders

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 88 · function

```
TArray<FSkeletonEditorToolbarExtender> & FSkeletonEditorModule::GetAllSkeletonEditorToolbarExtenders()
```

Границы Ctags · строки 88–88

```
88 Возвращает SkeletonEditorToolbarExtenders
```

<a id="sym-1101600"></a>

## FSkeletonEditorModule::GetMenuExtensibilityManager

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 91 · function

```
TSharedPtr<FExtensibilityManager> FSkeletonEditorModule::GetMenuExtensibilityManager()
```

AST · строки 91–91

```
91 Возвращает MenuExtensibilityManager
```

<a id="sym-1101601"></a>

## FSkeletonEditorModule::GetToolBarExtensibilityManager

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 92 · function

```
TSharedPtr<FExtensibilityManager> FSkeletonEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 92–92

```
92 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1101602"></a>

## IMPLEMENT_MODULE

Source/Editor/SkeletonEditor/Private/SkeletonEditorModule.cpp, строка 102 · prototype

```
IMPLEMENT_MODULE(FSkeletonEditorModule,SkeletonEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1101603"></a>

## FSkeletonTreeAttachedAssetItem::FSkeletonTreeAttachedAssetItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 21 · function

```
FSkeletonTreeAttachedAssetItem::FSkeletonTreeAttachedAssetItem(UObject * InAsset,const FName & InAttachedTo,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 21–27

```
22 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , AttachedTo(InAttachedTo) , Asset(InAsset)
26 Записывает в AssetComponent значение PersonaUtils::GetComponentForAttachedObject(InSkeletonTree->GetPreviewScene()->GetPreviewMeshComponent(), InAsset, InAttachedTo)
```

<a id="sym-1101604"></a>

## FSkeletonTreeAttachedAssetItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 29 · function

```
void FSkeletonTreeAttachedAssetItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 29–65

```
31 Объявляет — UActorFactory* ActorFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject( Asset );
32 Объявляет — const FSlateBrush* IconBrush = ActorFactory ? FSlateIconFinder::FindIconBrushForClass(ActorFactory->GetDefaultActorClass(FAssetData())) : nullptr;
34 Операция — Box->AddSlot() .Padding(FMargin(0.0f, 2.0f)) .AutoWidth() [ SNew( SImage ) .Image( IconBrush ) ]
42 Объявляет — const FSlateFontInfo TextFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
43 Объявляет — const FLinearColor TextColor = FLinearColor::White;
45 Операция — Box->AddSlot() .AutoWidth() [ SNew( STextBlock ) .ColorAndOpacity(TextColor) .Text( FText::FromString(Asset->GetName()) ) .HighlightText( FilterText ) .Font(TextFont) ]
55 Операция — Box->AddSlot() .AutoWidth() .Padding(5.0f,0.0f) [ SNew( STextBlock ) .ColorAndOpacity( FLinearColor::Gray ) .Text(LOCTEXT( "AttachedAssetPreviewText", "[Preview Only]" ) ) .Font(TextFont) .ToolTipText( LOCTEXT( "AttachedAssetPreviewText_ToolTip", "Attached assets in Persona are preview only and do not carry through to the game." ) ) ]
```

<a id="sym-1101605"></a>

## FSkeletonTreeAttachedAssetItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 67 · function

```
TSharedRef<SWidget> FSkeletonTreeAttachedAssetItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 67–90

```
69 Если (DataColumnName == ISkeletonTree::Columns::Retargeting)
71   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("TranslationCheckBoxToolTip", "Click to toggle visibility of this asset")) .OnCheckStateChanged(this, &FSkeletonTreeAttachedAssetItem::OnToggleAssetDisplayed) .IsChecked(this, &FSkeletonTreeAttachedAssetItem::IsAssetDisplayed) .Style(FAppStyle::Get(), "CheckboxLookToggleButtonCheckbox") [ SNew(SImage) .Image(this, &FSkeletonTreeAttachedAssetItem::OnGetAssetDisplayedButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
89 Возвращает SNullWidget::NullWidget
```

<a id="sym-1101606"></a>

## FSkeletonTreeAttachedAssetItem::IsAssetDisplayed

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 92 · function

```
ECheckBoxState FSkeletonTreeAttachedAssetItem::IsAssetDisplayed() const
```

AST · строки 92–99

```
94 Если (AssetComponent.IsValid())
96   Возвращает AssetComponent->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
98 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1101607"></a>

## FSkeletonTreeAttachedAssetItem::OnToggleAssetDisplayed

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 101 · function

```
void FSkeletonTreeAttachedAssetItem::OnToggleAssetDisplayed(ECheckBoxState InCheckboxState)
```

AST · строки 101–107

```
103 Если (AssetComponent.IsValid())
105   Вызывает AssetComponent->SetVisibility(InCheckboxState == ECheckBoxState::Checked)
```

<a id="sym-1101608"></a>

## FSkeletonTreeAttachedAssetItem::OnGetAssetDisplayedButtonImage

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 109 · function

```
const FSlateBrush * FSkeletonTreeAttachedAssetItem::OnGetAssetDisplayedButtonImage() const
```

AST · строки 109–114

```
111 Возвращает IsAssetDisplayed() == ECheckBoxState::Checked ? FAppStyle::GetBrush( "Kismet.VariableList.ExposeForInstance" ) : FAppStyle::GetBrush( "Kismet.VariableList.HideForInstance" )
```

<a id="sym-1101609"></a>

## FSkeletonTreeAttachedAssetItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.cpp, строка 116 · function

```
void FSkeletonTreeAttachedAssetItem::OnItemDoubleClicked()
```

AST · строки 116–123

```
118 Объявляет — TArray<UObject*> AssetsToSync;
119 Вызывает AssetsToSync.Add(Asset)
121 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
122 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets( AssetsToSync )
```

<a id="sym-1101610"></a>

## FSkeletonTreeAttachedAssetItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 16 · prototype

```
FSkeletonTreeAttachedAssetItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreeAttachedAssetItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1101611"></a>

## FSkeletonTreeAttachedAssetItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 21 · prototype

```
void FSkeletonTreeAttachedAssetItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101604)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1101612"></a>

## FSkeletonTreeAttachedAssetItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 22 · prototype

```
TSharedRef<SWidget> FSkeletonTreeAttachedAssetItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101605)

<a id="sym-1101613"></a>

## FSkeletonTreeAttachedAssetItem::GetRowItemName

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 23 · function

```
FName FSkeletonTreeAttachedAssetItem::GetRowItemName() const
```

Возвращает результат Asset->GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Asset->GetFName()
```

<a id="sym-1101614"></a>

## FSkeletonTreeAttachedAssetItem::GetAttachName

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 24 · function

```
FName FSkeletonTreeAttachedAssetItem::GetAttachName() const
```

Возвращает результат GetParentName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetParentName()
```

<a id="sym-1101615"></a>

## FSkeletonTreeAttachedAssetItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 25 · prototype

```
void FSkeletonTreeAttachedAssetItem::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101609)

<a id="sym-1101616"></a>

## FSkeletonTreeAttachedAssetItem::GetParentName

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 28 · function

```
const FName & FSkeletonTreeAttachedAssetItem::GetParentName() const
```

Границы Ctags · строки 28–28

```
28 Возвращает AttachedTo
```

<a id="sym-1101617"></a>

## FSkeletonTreeAttachedAssetItem::GetAsset

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 31 · function

```
UObject * FSkeletonTreeAttachedAssetItem::GetAsset() const
```

AST · строки 31–31

```
31 Возвращает Asset
```

<a id="sym-1101618"></a>

## FSkeletonTreeAttachedAssetItem::IsAssetDisplayed

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 35 · prototype

```
ECheckBoxState FSkeletonTreeAttachedAssetItem::IsAssetDisplayed() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101606)

Комментарий исходника

```
Accessor for SCheckBox *
```

<a id="sym-1101619"></a>

## FSkeletonTreeAttachedAssetItem::OnToggleAssetDisplayed

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 38 · prototype

```
void FSkeletonTreeAttachedAssetItem::OnToggleAssetDisplayed(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101607)

Комментарий исходника

```
Called when user toggles checkbox *
```

<a id="sym-1101620"></a>

## FSkeletonTreeAttachedAssetItem::OnGetAssetDisplayedButtonImage

Source/Editor/SkeletonEditor/Private/SkeletonTreeAttachedAssetItem.h, строка 41 · prototype

```
const FSlateBrush * FSkeletonTreeAttachedAssetItem::OnGetAssetDisplayedButtonImage() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101608)

Комментарий исходника

```
Called when we need to get the state-based-image to show for the asset displayed checkbox
```

<a id="sym-1101621"></a>

## FSkeletonTreeBoneItem::FSkeletonTreeBoneItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 30 · function

```
FSkeletonTreeBoneItem::FSkeletonTreeBoneItem(const FName & InBoneName,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 30–48

```
31 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , BoneName(InBoneName) , bWeightedBone(false) , bRequiredBone(false) , bBlendSliderStartedTransaction(false)
37 Объявляет — static const FString BoneProxyPrefix(TEXT("BONEPROXY_"));
39 Записывает в BoneProxy значение NewObject<UBoneProxy>(GetTransientPackage(), *(BoneProxyPrefix + FString::Printf(TEXT("%p"), &InSkeletonTree.Get()) + InBoneName.ToString()))
40 Вызывает BoneProxy->SetFlags(RF_Transactional)
41 Записывает в BoneProxy->BoneName значение InBoneName
42 Объявляет — const TSharedPtr<IPersonaPreviewScene> PreviewScene = InSkeletonTree->GetPreviewScene();
43 Если (PreviewScene.IsValid())
45   Записывает в BoneProxy->SkelMeshComponent значение PreviewScene->GetPreviewMeshComponent()
46   Записывает в BoneProxy->WeakPreviewScene значение PreviewScene.ToWeakPtr()
```

<a id="sym-1101622"></a>

## FSkeletonTreeBoneItem::GetLODIcon

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 50 · function

```
const FSlateBrush * FSkeletonTreeBoneItem::GetLODIcon() const
```

AST · строки 50–64

```
52 Если (!bRequiredBone)
54   Возвращает FAppStyle::Get().GetBrush("SkeletonTree.NonRequiredBone")
57 Иначе
57   Если (!bWeightedBone)
59     Возвращает FAppStyle::Get().GetBrush("SkeletonTree.BoneNonWeighted")
62 Возвращает FAppStyle::Get().GetBrush("SkeletonTree.Bone")
```

<a id="sym-1101623"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 66 · function

```
void FSkeletonTreeBoneItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 66–120

```
68 Объявляет — const FSlateBrush* LODIcon = FAppStyle::GetBrush("SkeletonTree.Bone");
70 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(this, &FSkeletonTreeBoneItem::GetBoneTextColor, InIsSelected) .Image(this, &FSkeletonTreeBoneItem::GetLODIcon) ]
81 Если (GetSkeletonTree()->GetPreviewScene().IsValid())
83   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent();
84   Вызывает CacheLODChange(PreviewComponent)
87 Объявляет — FText ToolTip = GetBoneToolTip();
88 Операция — Box->AddSlot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SNew( STextBlock ) .ColorAndOpacity(this, &FSkeletonTreeBoneItem::GetBoneTextColor, InIsSelected) .Text( FText::FromName(BoneName) ) .HighlightText( FilterText ) .Font(this, &FSkeletonTreeBoneItem::GetBoneTextFont) .ToolTipText( ToolTip ) ]
101 Операция — Box->AddSlot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SNew (STextBlock) .ColorAndOpacity(this, &FSkeletonTreeBoneItem::GetBoneTextColor, InIsSelected) .Text_Lambda( [BoneName=BoneName, EditableSkeleton=GetEditableSkeleton()]() -> FText { const int32 BoneIndex = EditableSkeleton->GetSkeleton().GetReferenceSkeleton().FindBoneIndex(BoneName); return FText::Format(LOCTEXT("BoneIndexValue", "<{0}>"), FText::AsNumber(BoneIndex)); }) .Font(this, &FSkeletonTreeBoneItem::GetBoneTextFont) .ToolTipText( LOCTEXT("BoneIndexTooltip", "The index of this bone in the reference skeleton's flat list of bones.") ) .Visibility_Lambda([]() -> EVisibility { return GetDefault<UPersonaOptions>()->bShowBoneIndexes ? EVisibility::Visible : EVisibility::Collapsed; }) ]
```

<a id="sym-1101624"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForNameColumn::__anon595775f90102

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 109 · function

```
FText FSkeletonTreeBoneItem::GenerateWidgetForNameColumn::__anon595775f90102()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [BoneName=BoneName, EditableSkeleton=GetEditableSkeleton()]
110 Объявляет — const int32 BoneIndex = EditableSkeleton->GetSkeleton().GetReferenceSkeleton().FindBoneIndex(BoneName);
111 Возвращает FText::Format(LOCTEXT("BoneIndexValue", "<{0}>"), FText::AsNumber(BoneIndex))
```

<a id="sym-1101625"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForNameColumn::__anon595775f90202

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 116 · function

```
EVisibility FSkeletonTreeBoneItem::GenerateWidgetForNameColumn::__anon595775f90202()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Возвращает GetDefault<UPersonaOptions>()->bShowBoneIndexes ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101626"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 122 · function

```
TSharedRef<SWidget> FSkeletonTreeBoneItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 122–176

```
124 Если (DataColumnName == ISkeletonTree::Columns::Retargeting)
126   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0.0f) [ SAssignNew(RetargetingComboButton, SComboButton) .ComboButtonStyle( &FAppStyle::Get().GetWidgetStyle< FComboButtonStyle >("SkeletonTree.RetargetingComboButton")) .ForegroundColor(this, &FSkeletonTreeBoneItem::GetBoneTextColor, InIsSelected) .ContentPadding(0.f) .OnGetMenuContent(this, &FSkeletonTreeBoneItem::CreateBoneTranslationRetargetingModeMenu) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("RetargetingToolTip", "Set bone translation retargeting mode"), nullptr, TEXT("Shared/Editors/Persona"), TEXT("TranslationRetargeting"))) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Text(this, &FSkeletonTreeBoneItem::GetTranslationRetargetingModeMenuTitle) ] ]
150 Иначе
150   Если (DataColumnName == ISkeletonTree::Columns::BlendProfile)
152     Возвращает SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Visibility(this, &FSkeletonTreeBoneItem::GetBoneBlendProfileVisibility) .Style(&FAppStyle::Get(), "SkeletonTree.HyperlinkSpinBox") .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ContentPadding(0.0f) .Delta(0.01f) .MinValue(0.0f) .MinSliderValue(this, &FSkeletonTreeBoneItem::GetBlendProfileMinSliderValue) .MaxSliderValue(this, &FSkeletonTreeBoneItem::GetBlendProfileMaxSliderValue) .Value(this, &FSkeletonTreeBoneItem::GetBoneBlendProfileScale) .OnValueCommitted(this, &FSkeletonTreeBoneItem::OnBlendSliderCommitted) .OnValueChanged(this, &FSkeletonTreeBoneItem::OnBlendSliderChanged) .OnBeginSliderMovement(this, &FSkeletonTreeBoneItem::OnBeginBlendSliderMovement) .OnEndSliderMovement(this, &FSkeletonTreeBoneItem::OnEndBlendSliderMovement) .ClearKeyboardFocusOnCommit(true) ]
175 Возвращает SNullWidget::NullWidget
```

<a id="sym-1101627"></a>

## FSkeletonTreeBoneItem::GetBoneBlendProfileVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 178 · function

```
EVisibility FSkeletonTreeBoneItem::GetBoneBlendProfileVisibility() const
```

AST · строки 178–181

```
180 Возвращает GetSkeletonTree()->GetSelectedBlendProfile() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101628"></a>

## FSkeletonTreeBoneItem::GetBoneBlendProfileScale

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 183 · function

```
float FSkeletonTreeBoneItem::GetBoneBlendProfileScale() const
```

AST · строки 183–191

```
185 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
187   Возвращает CurrentProfile->GetBoneBlendScale(BoneName)
190 Возвращает 0.0
```

<a id="sym-1101629"></a>

## FSkeletonTreeBoneItem::GetBlendProfileMaxSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 193 · function

```
TOptional<float> FSkeletonTreeBoneItem::GetBlendProfileMaxSliderValue() const
```

AST · строки 193–201

```
195 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
197   Возвращает (CurrentProfile->GetMode() == EBlendProfileMode::WeightFactor) ? 10.0f : 1.0f
200 Возвращает 1.0f
```

<a id="sym-1101630"></a>

## FSkeletonTreeBoneItem::GetBlendProfileMinSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 203 · function

```
TOptional<float> FSkeletonTreeBoneItem::GetBlendProfileMinSliderValue() const
```

AST · строки 203–211

```
205 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
207   Возвращает (CurrentProfile->GetMode() == EBlendProfileMode::WeightFactor) ? 1.0f : 0.0f
210 Возвращает 0.0f
```

<a id="sym-1101631"></a>

## FSkeletonTreeBoneItem::GetRetargetingComboButtonForegroundColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 213 · function

```
FSlateColor FSkeletonTreeBoneItem::GetRetargetingComboButtonForegroundColor() const
```

AST · строки 213–223

```
215 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
216 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
218 Если (RetargetingComboButton.IsValid())
220   Возвращает RetargetingComboButton->IsHovered() ? FAppStyle::GetSlateColor(InvertedForegroundName) : FAppStyle::GetSlateColor(DefaultForegroundName)
222 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1101632"></a>

## FSkeletonTreeBoneItem::CreateBoneTranslationRetargetingModeMenu

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 225 · function

```
TSharedRef<SWidget> FSkeletonTreeBoneItem::CreateBoneTranslationRetargetingModeMenu()
```

AST · строки 225–253

```
227 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
229 Вызывает MenuBuilder.BeginSection("BoneTranslationRetargetingMode", LOCTEXT( "BoneTranslationRetargetingModeMenuHeading", "Bone Translation Retargeting Mode" ) )
231 Объявляет — UEnum* const Enum = StaticEnum<EBoneTranslationRetargetingMode::Type>();
232 Вызывает check(Enum)
234 Объявляет — FUIAction ActionRetargetingAnimation = FUIAction(FExecuteAction::CreateSP(this, &FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode, EBoneTranslationRetargetingMode::Animation));
235 Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByValue(EBoneTranslationRetargetingMode::Animation), LOCTEXT( "BoneTranslationRetargetingAnimationToolTip", "Use translation from animation." ), FSlateIcon(), ActionRetargetingAnimation)
237 Объявляет — FUIAction ActionRetargetingSkeleton = FUIAction(FExecuteAction::CreateSP(this, &FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode, EBoneTranslationRetargetingMode::Skeleton));
238 Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByValue(EBoneTranslationRetargetingMode::Skeleton), LOCTEXT( "BoneTranslationRetargetingSkeletonToolTip", "Use translation from Skeleton." ), FSlateIcon(), ActionRetargetingSkeleton)
240 Объявляет — FUIAction ActionRetargetingLengthScale = FUIAction(FExecuteAction::CreateSP(this, &FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode, EBoneTranslationRetargetingMode::AnimationScaled));
241 Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByValue(EBoneTranslationRetargetingMode::AnimationScaled), LOCTEXT( "BoneTranslationRetargetingAnimationScaledToolTip", "Use translation from animation, scale length by Skeleton's proportions." ), FSlateIcon(), ActionRetargetingLengthScale)
243 Объявляет — FUIAction ActionRetargetingAnimationRelative = FUIAction(FExecuteAction::CreateSP(this, &FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode, EBoneTranslationRetargetingMode::AnimationRelative));
244 Вызывает MenuBuilder.AddMenuEntry( Enum->GetDisplayNameTextByValue(EBoneTranslationRetargetingMode::AnimationRelative), LOCTEXT("BoneTranslationRetargetingAnimationRelativeToolTip", "Use relative translation from animation similar to an additive animation."), FSlateIcon(), ActionRetargetingAnimationRelative)
246 Объявляет — FUIAction ActionRetargetingOrientAndScale = FUIAction(FExecuteAction::CreateSP(this, &FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode, EBoneTranslationRetargetingMode::OrientAndScale));
247 Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByValue(EBoneTranslationRetargetingMode::OrientAndScale), LOCTEXT("BoneTranslationRetargetingOrientAndScaleToolTip", "Orient And Scale Translation."), FSlateIcon(), ActionRetargetingOrientAndScale)
250 Вызывает MenuBuilder.EndSection()
252 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1101633"></a>

## FSkeletonTreeBoneItem::GetTranslationRetargetingModeMenuTitle

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 255 · function

```
FText FSkeletonTreeBoneItem::GetTranslationRetargetingModeMenuTitle() const
```

AST · строки 255–271

```
257 Объявляет — const USkeleton& Skeleton = GetEditableSkeleton()->GetSkeleton();
259 Объявляет — const int32 BoneIndex = Skeleton.GetReferenceSkeleton().FindBoneIndex( BoneName );
260 Если ( BoneIndex != INDEX_NONE )
262   Объявляет — const EBoneTranslationRetargetingMode::Type RetargetingMode = Skeleton.GetBoneTranslationRetargetingMode(BoneIndex);
263   Объявляет — UEnum* const Enum = StaticEnum<EBoneTranslationRetargetingMode::Type>();
264   Если (Enum)
266     Возвращает Enum->GetDisplayNameTextByValue(RetargetingMode)
270 Возвращает LOCTEXT("None", "None")
```

<a id="sym-1101634"></a>

## FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 273 · function

```
void FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode(EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

AST · строки 273–276

```
275 Вызывает GetEditableSkeleton()->SetBoneTranslationRetargetingMode(BoneName, NewRetargetingMode)
```

<a id="sym-1101635"></a>

## FSkeletonTreeBoneItem::GetBoneTextFont

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 278 · function

```
FSlateFontInfo FSkeletonTreeBoneItem::GetBoneTextFont() const
```

AST · строки 278–288

```
280 Если (!bRequiredBone)
282   Возвращает FAppStyle::GetWidgetStyle<FTextBlockStyle>("SkeletonTree.ItalicFont").Font
284 Иначе
286   Возвращает FAppStyle::GetWidgetStyle<FTextBlockStyle>("SkeletonTree.NormalFont").Font
```

<a id="sym-1101636"></a>

## FSkeletonTreeBoneItem::CacheLODChange

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 290 · function

```
void FSkeletonTreeBoneItem::CacheLODChange(UDebugSkelMeshComponent * PreviewComponent)
```

AST · строки 290–311

```
292 Записывает в bWeightedBone значение false
293 Записывает в bRequiredBone значение false
294 Если (PreviewComponent)
296   Объявляет — int32 BoneIndex = PreviewComponent->GetBoneIndex(BoneName);
298   Если (BoneIndex != INDEX_NONE)
300     Если (IsBoneWeighted(BoneIndex, PreviewComponent))
303       Записывает в bWeightedBone значение true
305     Если (IsBoneRequired(BoneIndex, PreviewComponent))
307       Записывает в bRequiredBone значение true
```

<a id="sym-1101637"></a>

## FSkeletonTreeBoneItem::EnableBoneProxyTick

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 313 · function

```
void FSkeletonTreeBoneItem::EnableBoneProxyTick(bool bEnable)
```

Выполняет присваивание BoneProxy->bIsTickable из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в BoneProxy->bIsTickable значение bEnable
```

<a id="sym-1101638"></a>

## FSkeletonTreeBoneItem::GetBoneTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 318 · function

```
FSlateColor FSkeletonTreeBoneItem::GetBoneTextColor(FIsSelected InIsSelected) const
```

AST · строки 318–338

```
320 Если (FilterResult == ESkeletonTreeFilterResult::ShownDescendant)
322   Возвращает FSlateColor(FLinearColor::Gray * 0.5f)
325 Объявляет — bool bIsSelected = InIsSelected.IsBound() ? InIsSelected.Execute() : false;
326 Если (bIsSelected)
328   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundInverted")
330 Иначе
330   Если (bRequiredBone && bWeightedBone)
332     Возвращает FSlateColor::UseForeground()
334   Иначе
336     Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-1101639"></a>

## FSkeletonTreeBoneItem::OnDragDetected

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 340 · function

```
FReply FSkeletonTreeBoneItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 340–348

```
342 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
344   Возвращает FReply::Handled().BeginDragDrop( FBoneDragDropOp::New(GetEditableSkeleton(), BoneName ) )
347 Возвращает FReply::Unhandled()
```

<a id="sym-1101640"></a>

## FSkeletonTreeBoneItem::GetBoneToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 350 · function

```
FText FSkeletonTreeBoneItem::GetBoneToolTip()
```

AST · строки 350–401

```
352 Объявляет — bool bIsMeshBone = false;
353 Объявляет — bool bIsWeightedBone = false;
354 Объявляет — bool bMeshExists = false;
356 Объявляет — FText ToolTip;
358 Если (GetSkeletonTree()->GetPreviewScene().IsValid())
360   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent();
362   Если (PreviewComponent && PreviewComponent->GetSkeletalMeshAsset())
364     Записывает в bMeshExists значение true
366     Объявляет — int32 BoneIndex = PreviewComponent->GetBoneIndex(BoneName);
368     Если (BoneIndex != INDEX_NONE)
370       Записывает в bIsMeshBone значение true
372       Записывает в bIsWeightedBone значение IsBoneWeighted(BoneIndex, PreviewComponent)
377 Если ( !bMeshExists )
379   Записывает в ToolTip значение LOCTEXT( "BoneToolTipNoMeshAvailable", "This bone exists only on the skeleton as there is no current mesh set" )
381 Иначе
383   Если ( !bIsMeshBone )
385     Записывает в ToolTip значение LOCTEXT( "BoneToolTipSkeletonOnly", "This bone exists only on the skeleton, but not on the current mesh" )
387   Иначе
389     Если ( !bIsWeightedBone )
391       Записывает в ToolTip значение LOCTEXT( "BoneToolTipSkeletonAndMesh", "This bone is used by the current mesh, but has no vertices weighted against it" )
393     Иначе
395       Записывает в ToolTip значение LOCTEXT( "BoneToolTipWeighted", "This bone (or one of its children) has vertices weighted against it" )
400 Возвращает ToolTip
```

<a id="sym-1101641"></a>

## FSkeletonTreeBoneItem::OnBeginBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 403 · function

```
void FSkeletonTreeBoneItem::OnBeginBlendSliderMovement()
```

AST · строки 403–419

```
405 Если (bBlendSliderStartedTransaction == false)
407   Записывает в bBlendSliderStartedTransaction значение true
408   Вызывает GEditor->BeginTransaction(LOCTEXT("BlendSliderTransation", "Modify Blend Profile Value"))
410   Объявляет — const FName& BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
411   Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
413   Если (BlendProfile)
415     Вызывает BlendProfile->SetFlags(RF_Transactional)
416     Вызывает BlendProfile->Modify()
```

<a id="sym-1101642"></a>

## FSkeletonTreeBoneItem::OnEndBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 420 · function

```
void FSkeletonTreeBoneItem::OnEndBlendSliderMovement(float NewValue)
```

AST · строки 420–427

```
422 Если (bBlendSliderStartedTransaction)
424   Вызывает GEditor->EndTransaction()
425   Записывает в bBlendSliderStartedTransaction значение false
```

<a id="sym-1101643"></a>

## FSkeletonTreeBoneItem::OnBlendSliderCommitted

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 429 · function

```
void FSkeletonTreeBoneItem::OnBlendSliderCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 429–442

```
431 Объявляет — FName BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
432 Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
434 Если (BlendProfile)
436   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendProfileValue", "Set Blend Profile Value"));
437   Вызывает BlendProfile->SetFlags(RF_Transactional)
438   Вызывает BlendProfile->Modify()
440   Вызывает BlendProfile->SetBoneBlendScale(BoneName, NewValue, false, true)
```

<a id="sym-1101644"></a>

## FSkeletonTreeBoneItem::OnBlendSliderChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 444 · function

```
void FSkeletonTreeBoneItem::OnBlendSliderChanged(float NewValue)
```

AST · строки 444–453

```
446 Объявляет — const FName& BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
447 Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
449 Если (BlendProfile)
451   Вызывает BlendProfile->SetBoneBlendScale(BoneName, NewValue, false, true)
```

<a id="sym-1101645"></a>

## FSkeletonTreeBoneItem::HandleDragEnter

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 455 · function

```
void FSkeletonTreeBoneItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 455–473

```
457 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
460 Если (DragConnectionOp.IsValid())
462   Если (BoneName != DragConnectionOp->GetSocketInfo().Socket->BoneName)
465     Вызывает DragConnectionOp->SetIcon( FAppStyle::GetBrush( TEXT( "Graph.ConnectorFeedback.Ok" ) ) )
467   Иначе
467     Если (DragConnectionOp->IsAltDrag())
470       Вызывает DragConnectionOp->SetIcon( FAppStyle::GetBrush( TEXT( "Graph.ConnectorFeedback.Ok" ) ) )
```

<a id="sym-1101646"></a>

## FSkeletonTreeBoneItem::HandleDragLeave

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 475 · function

```
void FSkeletonTreeBoneItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 475–483

```
477 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
478 Если (DragConnectionOp.IsValid())
481   Вызывает DragConnectionOp->SetIcon( FAppStyle::GetBrush( TEXT( "Graph.ConnectorFeedback.Error" ) ) )
```

<a id="sym-1101647"></a>

## FSkeletonTreeBoneItem::HandleDrop

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 485 · function

```
FReply FSkeletonTreeBoneItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 485–523

```
487 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
488 Если (DragConnectionOp.IsValid())
490   Объявляет — FSelectedSocketInfo SocketInfo = DragConnectionOp->GetSocketInfo();
492   Если (DragConnectionOp->IsAltDrag())
496     Вызывает GetSkeletonTree()->DuplicateAndSelectSocket( SocketInfo, BoneName)
498   Иначе
498     Если (BoneName != SocketInfo.Socket->BoneName)
501       Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletonTree()->GetPreviewScene().IsValid() ? ToRawPtr(GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
502       Объявляет — const bool bKeepAbsoluteLocation = DragConnectionOp->IsShiftDrag();
503       Вызывает GetEditableSkeleton()->SetSocketParent(SocketInfo.Socket->SocketName, BoneName, SkeletalMesh, bKeepAbsoluteLocation)
505       Возвращает FReply::Handled()
508 Иначе
510   Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
511   Если (DragDropOp.IsValid())
514     Если (DragDropOp->HasAssets())
516       Вызывает GetSkeletonTree()->AttachAssets(SharedThis(this), DragDropOp->GetAssets())
518     Возвращает FReply::Handled()
522 Возвращает FReply::Unhandled()
```

<a id="sym-1101648"></a>

## FSkeletonTreeBoneItem::IsBoneWeighted

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 525 · function

```
bool FSkeletonTreeBoneItem::IsBoneWeighted(int32 MeshBoneIndex,UDebugSkelMeshComponent * PreviewComponent)
```

AST · строки 525–548

```
528 Если (MeshBoneIndex == INDEX_NONE)
531   Возвращает false
534 Если (!PreviewComponent || !PreviewComponent->GetSkeletalMeshAsset() || !PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering() || !PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering()->LODRenderData.Num())
537   Возвращает false
541 Объявляет — const int32 LODIndex = FMath::Clamp(PreviewComponent->GetPredictedLODLevel(), 0, PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering()->LODRenderData.Num() - 1);
542 Объявляет — FSkeletalMeshLODRenderData& LODData = PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering()->LODRenderData[LODIndex];
545 Объявляет — int32 Index = LODData.ActiveBoneIndices.Find(IntCastChecked<FBoneIndexType>(MeshBoneIndex));
547 Возвращает Index != INDEX_NONE
```

<a id="sym-1101649"></a>

## FSkeletonTreeBoneItem::IsBoneRequired

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 550 · function

```
bool FSkeletonTreeBoneItem::IsBoneRequired(int32 MeshBoneIndex,UDebugSkelMeshComponent * PreviewComponent)
```

AST · строки 550–564

```
554 Если (!PreviewComponent || !PreviewComponent->GetSkeletalMeshAsset() || !PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering() || !PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering()->LODRenderData.Num())
557   Возвращает false
561 Объявляет — const int32 Index = PreviewComponent->RequiredBones.Find(IntCastChecked<FBoneIndexType>(MeshBoneIndex));
563 Возвращает Index != INDEX_NONE
```

<a id="sym-1101650"></a>

## FSkeletonTreeBoneItem::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.cpp, строка 566 · function

```
void FSkeletonTreeBoneItem::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BoneProxy. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает Collector.AddReferencedObject(BoneProxy)
```

<a id="sym-1101651"></a>

## FSkeletonTreeBoneItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 24 · prototype

```
FSkeletonTreeBoneItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreeBoneItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1101652"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 29 · prototype

```
void FSkeletonTreeBoneItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101623)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1101653"></a>

## FSkeletonTreeBoneItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 30 · prototype

```
TSharedRef<SWidget> FSkeletonTreeBoneItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101626)

<a id="sym-1101654"></a>

## FSkeletonTreeBoneItem::GetRowItemName

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 31 · function

```
FName FSkeletonTreeBoneItem::GetRowItemName() const
```

AST · строки 31–31

```
31 Возвращает BoneName
```

<a id="sym-1101655"></a>

## FSkeletonTreeBoneItem::HandleDragEnter

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 32 · prototype

```
void FSkeletonTreeBoneItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101645)

<a id="sym-1101656"></a>

## FSkeletonTreeBoneItem::HandleDragLeave

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 33 · prototype

```
void FSkeletonTreeBoneItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101646)

<a id="sym-1101657"></a>

## FSkeletonTreeBoneItem::HandleDrop

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 34 · prototype

```
FReply FSkeletonTreeBoneItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101647)

<a id="sym-1101658"></a>

## FSkeletonTreeBoneItem::OnDragDetected

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 35 · prototype

```
FReply FSkeletonTreeBoneItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101639)

<a id="sym-1101659"></a>

## FSkeletonTreeBoneItem::GetObject

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 36 · function

```
UObject * FSkeletonTreeBoneItem::GetObject() const
```

AST · строки 36–36

```
36 Возвращает BoneProxy
```

<a id="sym-1101660"></a>

## FSkeletonTreeBoneItem::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 39 · prototype

```
void FSkeletonTreeBoneItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101650)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1101661"></a>

## FSkeletonTreeBoneItem::GetReferencerName

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 40 · function

```
FString FSkeletonTreeBoneItem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSkeletonTreeBoneItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("FSkeletonTreeBoneItem")
```

<a id="sym-1101662"></a>

## FSkeletonTreeBoneItem::IsBoneWeighted

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 46 · prototype

```
bool FSkeletonTreeBoneItem::IsBoneWeighted(int32 MeshBoneIndex,UDebugSkelMeshComponent * PreviewComponent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101648)

Комментарий исходника

```
Check to see if the specified bone is weighted in the specified component
```

<a id="sym-1101663"></a>

## FSkeletonTreeBoneItem::IsBoneRequired

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 49 · prototype

```
bool FSkeletonTreeBoneItem::IsBoneRequired(int32 MeshBoneIndex,UDebugSkelMeshComponent * PreviewComponent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101649)

Комментарий исходника

```
Check to see if the specified bone is required in the specified component
```

<a id="sym-1101664"></a>

## FSkeletonTreeBoneItem::CacheLODChange

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 52 · prototype

```
void FSkeletonTreeBoneItem::CacheLODChange(UDebugSkelMeshComponent * PreviewComponent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101636)

Комментарий исходника

```
Cache to use Bold Font or not
```

<a id="sym-1101665"></a>

## FSkeletonTreeBoneItem::EnableBoneProxyTick

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 55 · prototype

```
void FSkeletonTreeBoneItem::EnableBoneProxyTick(bool bEnable)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101637)

Комментарий исходника

```
Enable and disable the bone proxy ticking
```

<a id="sym-1101666"></a>

## FSkeletonTreeBoneItem::GetBoneTextFont

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 59 · prototype

```
FSlateFontInfo FSkeletonTreeBoneItem::GetBoneTextFont() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101635)

Комментарий исходника

```
Gets the font for displaying bone text in the skeletal tree
```

<a id="sym-1101667"></a>

## FSkeletonTreeBoneItem::GetBoneTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 62 · prototype

```
FSlateColor FSkeletonTreeBoneItem::GetBoneTextColor(FIsSelected InIsSelected) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101638)

Комментарий исходника

```
Get the text color based on bone part of skeleton or part of mesh
```

<a id="sym-1101668"></a>

## FSkeletonTreeBoneItem::GetLODIcon

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 65 · prototype

```
const FSlateBrush * FSkeletonTreeBoneItem::GetLODIcon() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101622)

Комментарий исходника

```
Brush of the icon
```

<a id="sym-1101669"></a>

## FSkeletonTreeBoneItem::GetBoneToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 68 · prototype

```
FText FSkeletonTreeBoneItem::GetBoneToolTip()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101640)

Комментарий исходника

```
Function that returns the current tooltip for this bone, depending on how it's used by the mesh
```

<a id="sym-1101670"></a>

## FSkeletonTreeBoneItem::GetRetargetingComboButtonForegroundColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 71 · prototype

```
FSlateColor FSkeletonTreeBoneItem::GetRetargetingComboButtonForegroundColor() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101631)

Комментарий исходника

```
Vary the color of the combo based on hover state
```

<a id="sym-1101671"></a>

## FSkeletonTreeBoneItem::CreateBoneTranslationRetargetingModeMenu

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 74 · prototype

```
TSharedRef<SWidget> FSkeletonTreeBoneItem::CreateBoneTranslationRetargetingModeMenu()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101632)

Комментарий исходника

```
Create menu for Bone Translation Retargeting Mode.
```

<a id="sym-1101672"></a>

## FSkeletonTreeBoneItem::GetTranslationRetargetingModeMenuTitle

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 77 · prototype

```
FText FSkeletonTreeBoneItem::GetTranslationRetargetingModeMenuTitle() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101633)

Комментарий исходника

```
Get Title for Bone Translation Retargeting Mode menu.
```

<a id="sym-1101673"></a>

## FSkeletonTreeBoneItem::OnBlendSliderCommitted

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 80 · prototype

```
void FSkeletonTreeBoneItem::OnBlendSliderCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101643)

Комментарий исходника

```
Callback from a slider widget if the text entry is used
```

<a id="sym-1101674"></a>

## FSkeletonTreeBoneItem::OnBlendSliderChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 83 · prototype

```
void FSkeletonTreeBoneItem::OnBlendSliderChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101644)

Комментарий исходника

```
Callback from a slider widget if the slider is used
```

<a id="sym-1101675"></a>

## FSkeletonTreeBoneItem::OnBeginBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 86 · prototype

```
void FSkeletonTreeBoneItem::OnBeginBlendSliderMovement()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101641)

Комментарий исходника

```
Callback from a slider widget when the user begins sliding
```

<a id="sym-1101676"></a>

## FSkeletonTreeBoneItem::OnEndBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 89 · prototype

```
void FSkeletonTreeBoneItem::OnEndBlendSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101642)

Комментарий исходника

```
Callback from a slider widget when the user has finished sliding
```

<a id="sym-1101677"></a>

## FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 92 · prototype

```
void FSkeletonTreeBoneItem::SetBoneTranslationRetargetingMode(EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101634)

Комментарий исходника

```
Set Translation Retargeting Mode for this bone.
```

<a id="sym-1101678"></a>

## FSkeletonTreeBoneItem::GetBoneBlendProfileScale

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 95 · prototype

```
float FSkeletonTreeBoneItem::GetBoneBlendProfileScale() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101628)

Комментарий исходника

```
Get the current Blend Scale for this bone
```

<a id="sym-1101679"></a>

## FSkeletonTreeBoneItem::GetBlendProfileMaxSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 98 · prototype

```
TOptional<float> FSkeletonTreeBoneItem::GetBlendProfileMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101629)

Комментарий исходника

```
Get the max slider value supported by the selected blend profile's mode
```

<a id="sym-1101680"></a>

## FSkeletonTreeBoneItem::GetBlendProfileMinSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 101 · prototype

```
TOptional<float> FSkeletonTreeBoneItem::GetBlendProfileMinSliderValue() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101630)

Комментарий исходника

```
Get the min slider value supported by the selected blend profile's mode
```

<a id="sym-1101681"></a>

## FSkeletonTreeBoneItem::GetBoneBlendProfileVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeBoneItem.h, строка 104 · prototype

```
EVisibility FSkeletonTreeBoneItem::GetBoneBlendProfileVisibility() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101627)

Комментарий исходника

```
Used to hide the Bone Profile row widget if there is no current Blend Profile
```

<a id="sym-1101682"></a>

## FSkeletonTreeBuilderOutput::Add

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 13 · function

```
void FSkeletonTreeBuilderOutput::Add(const TSharedPtr<class ISkeletonTreeItem> & InItem,const FName & InParentName,const FName & InParentType,bool bAddToHead)
```

AST · строки 13–16

```
15 Вызывает Add(InItem, InParentName, TArray<FName, TInlineAllocator<1>>({ InParentType }), bAddToHead)
```

<a id="sym-1101683"></a>

## FSkeletonTreeBuilderOutput::Add

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 18 · function

```
void FSkeletonTreeBuilderOutput::Add(const TSharedPtr<class ISkeletonTreeItem> & InItem,const FName & InParentName,TArrayView<const FName> InParentTypes,bool bAddToHead)
```

AST · строки 18–47

```
20 Объявляет — TSharedPtr<ISkeletonTreeItem> ParentItem = Find(InParentName, InParentTypes);
21 Если (ParentItem.IsValid())
23   Вызывает InItem->SetParent(ParentItem)
25   Если (bAddToHead)
27     Вызывает ParentItem->GetChildren().Insert(InItem, 0)
29   Иначе
31     Вызывает ParentItem->GetChildren().Add(InItem)
34 Иначе
36   Если (bAddToHead)
38     Вызывает Items.Insert(InItem, 0)
40   Иначе
42     Вызывает Items.Add(InItem)
46 Вызывает LinearItems.Add(InItem)
```

<a id="sym-1101684"></a>

## FSkeletonTreeBuilderOutput::Find

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 49 · function

```
TSharedPtr<class ISkeletonTreeItem> FSkeletonTreeBuilderOutput::Find(const FName & InName,const FName & InType) const
```

AST · строки 49–52

```
51 Возвращает Find(InName, TArray<FName, TInlineAllocator<1>>({ InType }))
```

<a id="sym-1101685"></a>

## FSkeletonTreeBuilderOutput::Find

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 54 · function

```
TSharedPtr<class ISkeletonTreeItem> FSkeletonTreeBuilderOutput::Find(const FName & InName,TArrayView<const FName> InTypes) const
```

AST · строки 54–75

```
56 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : LinearItems)
58   Объявляет — bool bPassesType = (InTypes.Num() == 0);
59   Перебор — for (const FName& TypeName : InTypes)
61     Если (Item->IsOfTypeByName(TypeName))
63       Записывает в bPassesType значение true
64       Выходит из ближайшего цикла или switch — break;
68   Если (bPassesType && Item->GetAttachName() == InName)
70     Возвращает Item
74 Возвращает nullptr
```

<a id="sym-1101686"></a>

## FSkeletonTreeBuilder::FSkeletonTreeBuilder

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 77 · function

```
FSkeletonTreeBuilder::FSkeletonTreeBuilder(const FSkeletonTreeBuilderArgs & InBuilderArgs)
```

AST · строки 77–80

```
78 Инициализирует — : BuilderArgs(InBuilderArgs)
79 Пустое тело функции.
```

<a id="sym-1101687"></a>

## FSkeletonTreeBuilder::Initialize

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 82 · function

```
void FSkeletonTreeBuilder::Initialize(const TSharedRef<class ISkeletonTree> & InSkeletonTree,const TSharedPtr<class IPersonaPreviewScene> & InPreviewScene,FOnFilterSkeletonTreeItem InOnFilterSkeletonTreeItem)
```

AST · строки 82–88

```
84 Записывает в SkeletonTreePtr значение InSkeletonTree
85 Записывает в EditableSkeletonPtr значение InSkeletonTree->GetEditableSkeleton()
86 Записывает в PreviewScenePtr значение InPreviewScene
87 Записывает в OnFilterSkeletonTreeItem значение InOnFilterSkeletonTreeItem
```

<a id="sym-1101688"></a>

## FSkeletonTreeBuilder::Build

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 90 · function

```
void FSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 90–111

```
92 Если (BuilderArgs.bShowBones)
94   Вызывает AddBones(Output)
97 Если (BuilderArgs.bShowVirtualBones)
99   Вызывает AddVirtualBones(Output)
102 Если (BuilderArgs.bShowSockets)
104   Вызывает AddSockets(Output)
107 Если (BuilderArgs.bShowAttachedAssets)
109   Вызывает AddAttachedAssets(Output)
```

<a id="sym-1101689"></a>

## FSkeletonTreeBuilder::Filter

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 113 · function

```
void FSkeletonTreeBuilder::Filter(const FSkeletonTreeFilterArgs & InArgs,const TArray<TSharedPtr<ISkeletonTreeItem>> & InItems,TArray<TSharedPtr<ISkeletonTreeItem>> & OutFilteredItems)
```

AST · строки 113–134

```
115 Вызывает OutFilteredItems.Empty()
117 Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : InItems)
119   Если (InArgs.TextFilter.IsValid() && InArgs.bFlattenHierarchyOnFilter)
121     Вызывает FilterRecursive(InArgs, Item, OutFilteredItems)
123   Иначе
125     Объявляет — ESkeletonTreeFilterResult FilterResult = FilterRecursive(InArgs, Item, OutFilteredItems);
126     Если (FilterResult != ESkeletonTreeFilterResult::Hidden)
128       Вызывает OutFilteredItems.Add(Item)
131     Вызывает Item->SetFilterResult(FilterResult)
```

<a id="sym-1101690"></a>

## FSkeletonTreeBuilder::FilterRecursive

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 136 · function

```
ESkeletonTreeFilterResult FSkeletonTreeBuilder::FilterRecursive(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<ISkeletonTreeItem> & InItem,TArray<TSharedPtr<ISkeletonTreeItem>> & OutFilteredItems)
```

AST · строки 136–184

```
138 Объявляет — ESkeletonTreeFilterResult FilterResult = ESkeletonTreeFilterResult::Shown;
140 Вызывает InItem->GetFilteredChildren().Empty()
142 Если (InArgs.TextFilter.IsValid() && InArgs.bFlattenHierarchyOnFilter)
144   Записывает в FilterResult значение FilterItem(InArgs, InItem)
145   Вызывает InItem->SetFilterResult(FilterResult)
147   Если (FilterResult != ESkeletonTreeFilterResult::Hidden)
149     Вызывает OutFilteredItems.Add(InItem)
152   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : InItem->GetChildren())
154     Вызывает FilterRecursive(InArgs, Item, OutFilteredItems)
157 Иначе
160   Объявляет — ESkeletonTreeFilterResult DescendantsFilterResult = ESkeletonTreeFilterResult::Hidden;
161   Перебор — for (const TSharedPtr<ISkeletonTreeItem>& Item : InItem->GetChildren())
163     Объявляет — ESkeletonTreeFilterResult ChildResult = FilterRecursive(InArgs, Item, OutFilteredItems);
164     Если (ChildResult != ESkeletonTreeFilterResult::Hidden)
166       Вызывает InItem->GetFilteredChildren().Add(Item)
168     Если (ChildResult > DescendantsFilterResult)
170       Записывает в DescendantsFilterResult значение ChildResult
174   Записывает в FilterResult значение FilterItem(InArgs, InItem)
175   Если (DescendantsFilterResult > FilterResult)
177     Записывает в FilterResult значение ESkeletonTreeFilterResult::ShownDescendant
180   Вызывает InItem->SetFilterResult(FilterResult)
183 Возвращает FilterResult
```

<a id="sym-1101691"></a>

## FSkeletonTreeBuilder::FilterItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 186 · function

```
ESkeletonTreeFilterResult FSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

Возвращает результат OnFilterSkeletonTreeItem.Execute с аргументами InArgs, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает OnFilterSkeletonTreeItem.Execute(InArgs, InItem)
```

<a id="sym-1101692"></a>

## FSkeletonTreeBuilder::IsShowingBones

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 191 · function

```
bool FSkeletonTreeBuilder::IsShowingBones() const
```

AST · строки 191–194

```
193 Возвращает BuilderArgs.bShowBones
```

<a id="sym-1101693"></a>

## FSkeletonTreeBuilder::IsShowingSockets

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 196 · function

```
bool FSkeletonTreeBuilder::IsShowingSockets() const
```

AST · строки 196–199

```
198 Возвращает BuilderArgs.bShowSockets
```

<a id="sym-1101694"></a>

## FSkeletonTreeBuilder::IsShowingAttachedAssets

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 201 · function

```
bool FSkeletonTreeBuilder::IsShowingAttachedAssets() const
```

AST · строки 201–204

```
203 Возвращает BuilderArgs.bShowAttachedAssets
```

<a id="sym-1101695"></a>

## FSkeletonTreeBuilder::AddBones

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 206 · function

```
void FSkeletonTreeBuilder::AddBones(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 206–300

```
208 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
209 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
211   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
212   Завершает вызов без значения
215 Объявляет — const USkeleton& Skeleton = EditableSkeleton->GetSkeleton();
216 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.GetReferenceSkeleton();
218 Операция — struct FBoneInfo { FBoneInfo(const FName& InBoneName, const FName& InParentName, int32 InDepth) : BoneName(InBoneName) , ParentName(InParentName) , Depth(InDepth) { SortString = BoneName.ToString(); SortNumber = 0; SortLength = SortString.Len(); // Split the bone name into string prefix and numeric suffix for sorting (different from FName to support leading zeros in the numeric suffix) int32 Index = SortLength - 1; for (int32 PlaceValue = 1; Index >= 0 && FChar::IsDigit(SortString[Index]); --Index, PlaceValue *= 10) { SortNumber += static_cast<int32>(SortString[Index] - '0') * PlaceValue; } SortString.LeftInline(Index + 1, EAllowShrinking::No); } bool operator<(const FBoneInfo& RHS) { // Sort parents before children if (Depth != RHS.Depth) { return Depth < RHS.Depth; } // Sort alphabetically by string prefix if (int32 SplitNameComparison = SortString.Compare(RHS.SortString)) { return SplitNameComparison < 0; } // Sort by number if the string prefixes match if (SortNumber != RHS.SortNumber) { return SortNumber < RHS.SortNumber; } // Sort by length to give us the equivalent to alphabetical sorting if the numbers match (which gives us the following sort order: bone_, bone_0, bone_00, bone_000, bone_001, bone_01, bone_1, etc) return (SortNumber == 0) ? SortLength < RHS.SortLength : SortLength > RHS.SortLength; } FName BoneName = NAME_None; FName ParentName = NAME_None; int32 Depth = 0; FString SortString; int32 SortNumber = 0; int32 SortLength = 0; }
271 Объявляет — TArray<FBoneInfo> Bones;
272 Вызывает Bones.Reserve(RefSkeleton.GetRawBoneNum())
275 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
277   Объявляет — const FName& BoneName = RefSkeleton.GetBoneName(BoneIndex);
279   Объявляет — FName ParentName = NAME_None;
280   Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
281   Объявляет — int32 Depth = 0;
282   Если (ParentIndex != INDEX_NONE)
284     Записывает в ParentName значение RefSkeleton.GetBoneName(ParentIndex)
285     Записывает в Depth значение Bones[ParentIndex].Depth + 1
288   Вызывает Bones.Emplace(BoneName, ParentName, Depth)
292 Вызывает Algo::Sort(Bones)
295 Перебор — for (const FBoneInfo& Bone : Bones)
297   Объявляет — TSharedRef<ISkeletonTreeItem> DisplayBone = CreateBoneTreeItem(Bone.BoneName);
298   Вызывает Output.Add(DisplayBone, Bone.ParentName, FSkeletonTreeBoneItem::GetTypeId())
```

<a id="sym-1101696"></a>

## FSkeletonTreeBuilder::AddBones::FBoneInfo::FBoneInfo

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 220 · function

```
FSkeletonTreeBuilder::AddBones::FBoneInfo::FBoneInfo(const FName & InBoneName,const FName & InParentName,int32 InDepth)
```

AST · строки 220–236

```
221 Инициализирует — : BoneName(InBoneName) , ParentName(InParentName) , Depth(InDepth)
225 Записывает в SortString значение BoneName.ToString()
226 Записывает в SortNumber значение 0
227 Записывает в SortLength значение SortString.Len()
230 Объявляет — int32 Index = SortLength - 1;
231 Цикл — for (int32 PlaceValue = 1; Index >= 0 && FChar::IsDigit(SortString[Index]); --Index, PlaceValue *= 10)
233   Обновляет SortNumber операцией += с static_cast<int32>(SortString[Index] - '0') * PlaceValue
235 Вызывает SortString.LeftInline(Index + 1, EAllowShrinking::No)
```

<a id="sym-1101697"></a>

## FSkeletonTreeBuilder::AddBones::FBoneInfo::operator <

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 238 · function

```
bool FSkeletonTreeBuilder::AddBones::FBoneInfo::operator <(const FBoneInfo & RHS)
```

AST · строки 238–260

```
241 Если (Depth != RHS.Depth)
243   Возвращает Depth < RHS.Depth
247 Если (int32 SplitNameComparison = SortString.Compare(RHS.SortString))
249   Возвращает SplitNameComparison < 0
253 Если (SortNumber != RHS.SortNumber)
255   Возвращает SortNumber < RHS.SortNumber
259 Возвращает (SortNumber == 0) ? SortLength < RHS.SortLength : SortLength > RHS.SortLength
```

<a id="sym-1101698"></a>

## FSkeletonTreeBuilder::AddSockets

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 302 · function

```
void FSkeletonTreeBuilder::AddSockets(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 302–324

```
304 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
305 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
307   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
308   Завершает вызов без значения
310 Объявляет — const USkeleton& Skeleton = EditableSkeleton->GetSkeleton();
313 Вызывает AddSocketsFromData(Skeleton.Sockets, ESocketParentType::Skeleton, Output)
316 Если (PreviewScenePtr.IsValid())
318   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
319   Если (USkeletalMesh* const SkeletalMesh = PreviewMeshComponent->GetSkeletalMeshAsset())
321     Вызывает AddSocketsFromData(SkeletalMesh->GetMeshOnlySocketList(), ESocketParentType::Mesh, Output)
```

<a id="sym-1101699"></a>

## FSkeletonTreeBuilder::AddAttachedAssets

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 326 · function

```
void FSkeletonTreeBuilder::AddAttachedAssets(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 326–349

```
328 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
329 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
331   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
332   Завершает вызов без значения
335 Объявляет — const USkeleton& Skeleton = EditableSkeleton->GetSkeleton();
338 Если (PreviewScenePtr.IsValid())
340   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
341   Если (USkeletalMesh* const SkeletalMesh = PreviewMeshComponent->GetSkeletalMeshAsset())
343     Вызывает AddAttachedAssetContainer(SkeletalMesh->GetPreviewAttachedAssetContainer(), Output)
348 Вызывает AddAttachedAssetContainer(Skeleton.PreviewAttachedAssetContainer, Output)
```

<a id="sym-1101700"></a>

## FSkeletonTreeBuilder::AddSocketsFromData

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 351 · function

```
void FSkeletonTreeBuilder::AddSocketsFromData(const TArray<USkeletalMeshSocket * > & SocketArray,ESocketParentType ParentType,FSkeletonTreeBuilderOutput & Output)
```

AST · строки 351–386

```
353 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
354 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
356   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
357   Завершает вызов без значения
360 Объявляет — const USkeleton& Skeleton = EditableSkeleton->GetSkeleton();
362 Цикл — for (auto SocketIt = SocketArray.CreateConstIterator(); SocketIt; ++SocketIt)
364   Объявляет — USkeletalMeshSocket* Socket = *(SocketIt);
366   Объявляет — bool bIsCustomized = false;
368   Если (ParentType == ESocketParentType::Mesh)
370     Записывает в bIsCustomized значение EditableSkeleton->DoesSocketAlreadyExist(nullptr, FText::FromName(Socket->SocketName), ESocketParentType::Skeleton, nullptr)
372   Иначе
374     Если (PreviewScenePtr.IsValid())
376       Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
377       Если (USkeletalMesh* const SkeletalMesh = PreviewMeshComponent->GetSkeletalMeshAsset())
379         Записывает в bIsCustomized значение EditableSkeleton->DoesSocketAlreadyExist(nullptr, FText::FromName(Socket->SocketName), ESocketParentType::Mesh, SkeletalMesh)
384   Вызывает Output.Add(CreateSocketTreeItem(Socket, ParentType, bIsCustomized), Socket->BoneName, { FSkeletonTreeBoneItem::GetTypeId(), FSkeletonTreeVirtualBoneItem::GetTypeId() }, /*bAddToHead*/ true)
```

<a id="sym-1101701"></a>

## FSkeletonTreeBuilder::AddAttachedAssetContainer

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 388 · function

```
void FSkeletonTreeBuilder::AddAttachedAssetContainer(const FPreviewAssetAttachContainer & AttachedObjects,FSkeletonTreeBuilderOutput & Output)
```

AST · строки 388–396

```
390 Цикл — for (auto Iter = AttachedObjects.CreateConstIterator(); Iter; ++Iter)
392   Объявляет — const FPreviewAttachedObjectPair& Pair = (*Iter);
394   Вызывает Output.Add(CreateAttachedAssetTreeItem(Pair.GetAttachedObject(), Pair.AttachedTo), Pair.AttachedTo, { FSkeletonTreeBoneItem::GetTypeId(), FSkeletonTreeSocketItem::GetTypeId() }, /*bAddToHead*/ true)
```

<a id="sym-1101702"></a>

## FSkeletonTreeBuilder::AddVirtualBones

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 398 · function

```
void FSkeletonTreeBuilder::AddVirtualBones(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 398–412

```
400 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin();
401 Если (!EditableSkeleton || !EditableSkeleton->IsSkeletonValid())
403   Вызывает UE_LOGF(LogAnimation, Warning, "Skeleton tree builder - skeleton is invalid")
404   Завершает вызов без значения
407 Объявляет — const TArray<FVirtualBone>& VirtualBones = EditableSkeleton->GetSkeleton().GetVirtualBones();
408 Перебор — for (const FVirtualBone& VirtualBone : VirtualBones)
410   Вызывает Output.Add(CreateVirtualBoneTreeItem(VirtualBone.VirtualBoneName), VirtualBone.SourceBoneName, { FSkeletonTreeBoneItem::GetTypeId(), FSkeletonTreeVirtualBoneItem::GetTypeId() }, /*bAddToHead*/ true)
```

<a id="sym-1101703"></a>

## FSkeletonTreeBuilder::CreateBoneTreeItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 414 · function

```
TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateBoneTreeItem(const FName & InBoneName)
```

AST · строки 414–417

```
416 Возвращает MakeShareable(new FSkeletonTreeBoneItem(InBoneName, SkeletonTreePtr.Pin().ToSharedRef()))
```

<a id="sym-1101704"></a>

## FSkeletonTreeBuilder::CreateSocketTreeItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 419 · function

```
TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateSocketTreeItem(USkeletalMeshSocket * InSocket,ESocketParentType InParentType,bool bInIsCustomized)
```

AST · строки 419–422

```
421 Возвращает MakeShareable(new FSkeletonTreeSocketItem(InSocket, InParentType, bInIsCustomized, SkeletonTreePtr.Pin().ToSharedRef()))
```

<a id="sym-1101705"></a>

## FSkeletonTreeBuilder::CreateAttachedAssetTreeItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 424 · function

```
TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateAttachedAssetTreeItem(UObject * InAsset,const FName & InAttachedTo)
```

AST · строки 424–427

```
426 Возвращает MakeShareable(new FSkeletonTreeAttachedAssetItem(InAsset, InAttachedTo, SkeletonTreePtr.Pin().ToSharedRef()))
```

<a id="sym-1101706"></a>

## FSkeletonTreeBuilder::CreateVirtualBoneTreeItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeBuilder.cpp, строка 429 · function

```
TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateVirtualBoneTreeItem(const FName & InBoneName)
```

AST · строки 429–432

```
431 Возвращает MakeShareable(new FSkeletonTreeVirtualBoneItem(InBoneName, SkeletonTreePtr.Pin().ToSharedRef()))
```

<a id="sym-1101707"></a>

## FSkeletonTreeCommands::RegisterCommands

Source/Editor/SkeletonEditor/Private/SkeletonTreeCommands.cpp, строка 12 · function

```
void FSkeletonTreeCommands::RegisterCommands()
```

AST · строки 12–53

```
14 Вызывает UI_COMMAND( ShowAllBones, "Show All Bones", "Show every bone in the skeleton", EUserInterfaceActionType::RadioButton, FInputChord() )
15 Вызывает UI_COMMAND( ShowMeshBones, "Show Mesh Bones", "Show bones that are used in the mesh", EUserInterfaceActionType::RadioButton, FInputChord() )
16 Вызывает UI_COMMAND( ShowLODBones, "Show LOD Bones", "Show bones that are used in the LOD displayed", EUserInterfaceActionType::RadioButton, FInputChord())
17 Вызывает UI_COMMAND( ShowWeightedBones, "Show Weighted Bones", "Show bones that have vertices weighted to them", EUserInterfaceActionType::RadioButton, FInputChord() )
18 Вызывает UI_COMMAND( HideBones, "Hide Bones", "Hides all bones (sockets and attached assets will still be listed)", EUserInterfaceActionType::RadioButton, FInputChord() )
19 Вызывает UI_COMMAND( ShowRetargeting, "Show Retargeting Options", "Show retargeting options for each bone.", EUserInterfaceActionType::ToggleButton, FInputChord())
20 Вызывает UI_COMMAND( ShowDebugVisualization, "Show Debug Visualization Options", "Show debug visualization options for objects in the viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND( FilteringFlattensHierarchy, "Filtering Flattens Hierarchy", "Whether to keep the hierarchy or flatten it when searching for tree items", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND( HideParentsWhenFiltering, "Hide Parents When Filtering", "Whether to show parent items grayed out, or hide them entirely when filtering", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND( ShowBoneIndex, "Show Bone Index", "Show the index of the bone as stored in the reference skeleton", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND( CopyBoneNames, "Copy Bone Names", "Copy selected bone names to clipboard", EUserInterfaceActionType::Button, FInputChord() )
26 Вызывает UI_COMMAND( ResetBoneTransforms, "Reset Bone Transforms", "Reset the transforms of the selected bones", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control) )
27 Вызывает UI_COMMAND( ResetAllBonesTransforms, "Reset All Bones Transforms", "Reset the transforms of all the bones", EUserInterfaceActionType::Button, FInputChord(EKeys::I, EModifierKey::Control | EModifierKey::Shift) )
28 Вызывает UI_COMMAND( CopySockets, "Copy Selected Sockets", "Copy selected sockets to clipboard", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Control, EKeys::C ) )
29 Вызывает UI_COMMAND( PasteSockets, "Paste Sockets", "Paste sockets from clipboard (try to add them to the original copy bone or root if that bone is not available)", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Control, EKeys::V ) )
30 Вызывает UI_COMMAND( PasteSocketsToSelectedBone, "Paste Sockets To Selected Bone", "Paste sockets from clipboard to selected bone", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::V))
32 Вызывает UI_COMMAND( AddSocket, "Add Socket", "Add a socket to this bone in the skeleton (disabled when socket filter is set to \"Mesh Sockets\" or \"Sockets Hidden\" mode)", EUserInterfaceActionType::Button, FInputChord() )
33 Вызывает UI_COMMAND( CreateMeshSocket, "Create Mesh Socket", "Duplicate this socket from skeleton to the current mesh and modify the socket data for it", EUserInterfaceActionType::Button, FInputChord() )
34 Вызывает UI_COMMAND( RemoveMeshSocket, "Remove Mesh Socket", "Remove duplicated version of this socket for the current mesh (reverts to the socket in the skeleton)", EUserInterfaceActionType::Button, FInputChord() )
35 Вызывает UI_COMMAND( PromoteSocketToSkeleton, "Promote Socket To Skeleton", "Makes this socket available for all meshes that use the same skeleton (copies the socket from this mesh to the skeleton)", EUserInterfaceActionType::Button, FInputChord() )
37 Вызывает UI_COMMAND(DeleteSelectedRows, "Delete", "Delete all selected items in the tree", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
39 Вызывает UI_COMMAND( ShowActiveSockets, "Show Active Sockets", "Show mesh and skeleton sockets, hiding the skeleton sockets that have a customized mesh socket", EUserInterfaceActionType::RadioButton, FInputChord() )
40 Вызывает UI_COMMAND( ShowAllSockets, "Show All Sockets", "Show all sockets that are in the mesh and skeleton", EUserInterfaceActionType::RadioButton, FInputChord() )
41 Вызывает UI_COMMAND( ShowMeshSockets, "Show Mesh Sockets", "Show sockets that are in the mesh only", EUserInterfaceActionType::RadioButton, FInputChord() )
42 Вызывает UI_COMMAND( ShowSkeletonSockets, "Show Skeleton Sockets", "Show sockets that are in the skeleton only", EUserInterfaceActionType::RadioButton, FInputChord() )
43 Вызывает UI_COMMAND( HideSockets, "Hide Sockets", "Show no sockets", EUserInterfaceActionType::RadioButton, FInputChord() )
45 Вызывает UI_COMMAND( FocusCamera, "Focus Camera", "Focus the camera on the current selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F) )
47 Вызывает UI_COMMAND( CreateTimeBlendProfile, "Add Time Blend Profile", "Add a new time blend profile for this skeleton", EUserInterfaceActionType::Button, FInputChord() )
48 Вызывает UI_COMMAND( CreateWeightBlendProfile, "Add Weight Blend Profile", "Add a new weight blend profile for this skeleton", EUserInterfaceActionType::Button, FInputChord() )
49 Вызывает UI_COMMAND( CreateBlendMask, "Add Blend Mask", "Add a new blend mask for this skeleton", EUserInterfaceActionType::Button, FInputChord() )
50 Вызывает UI_COMMAND( DeleteCurrentBlendProfile, "Delete the Current Blend Profile", "Delete the active blend profile for this skeleton", EUserInterfaceActionType::Button, FInputChord() )
51 Вызывает UI_COMMAND( RenameBlendProfile, "Rename the Current Blend Profile", "Rename the active blend profile for this skeleton", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1101708"></a>

## FSkeletonTreeCommands::FSkeletonTreeCommands

Source/Editor/SkeletonEditor/Private/SkeletonTreeCommands.h, строка 21 · function

```
FSkeletonTreeCommands::FSkeletonTreeCommands()
```

AST · строки 21–31

```
22 Инициализирует — : TCommands<FSkeletonTreeCommands> ( TEXT("SkeletonTree"), // Context name for fast lookup NSLOCTEXT("Contexts", "SkelTree", "Skeleton Tree"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1101709"></a>

## FSkeletonTreeCommands::RegisterCommands

Source/Editor/SkeletonEditor/Private/SkeletonTreeCommands.h, строка 34 · prototype

```
void FSkeletonTreeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101707)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1101710"></a>

## FSkeletonTreeItem::MakeTreeRowWidget

Source/Editor/SkeletonEditor/Private/SkeletonTreeItem.cpp, строка 15 · function

```
TSharedRef<ITableRow> FSkeletonTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

AST · строки 15–21

```
17 Возвращает SNew(SSkeletonTreeRow, InOwnerTable) .FilterText(InFilterText) .Item(SharedThis(this)) .OnDraggingItem(this, &FSkeletonTreeItem::OnDragDetected)
```

<a id="sym-1101711"></a>

## FSkeletonTreeManager::Get

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.cpp, строка 7 · function

```
FSkeletonTreeManager & FSkeletonTreeManager::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FSkeletonTreeManager TheManager;
10 Возвращает TheManager
```

<a id="sym-1101712"></a>

## FSkeletonTreeManager::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.cpp, строка 13 · function

```
TSharedRef<ISkeletonTree> FSkeletonTreeManager::CreateSkeletonTree(const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 13–36

```
15 Объявляет — TSharedPtr<ISkeletonTree> SkeletonTree = StaticCastSharedRef<FEditableSkeleton>(InEditableSkeleton)->CreateSkeletonTree(InSkeletonTreeArgs);
18 Объявляет — bool bRemoved = false;
19 Тело цикла — do
21   Записывает в bRemoved значение false
22   Цикл — for (auto Iter = EditableSkeletons.CreateIterator(); Iter; ++Iter)
24     Объявляет — TSharedPtr<FEditableSkeleton> CompactionCandidate = Iter.Value().Pin();
25     Если (!CompactionCandidate.IsValid() || !CompactionCandidate->IsEdited())
27       Вызывает Iter.RemoveCurrent()
28       Записывает в bRemoved значение true
29       Выходит из ближайшего цикла или switch — break;
19 Условие продолжения — (bRemoved)
35 Возвращает SkeletonTree.ToSharedRef()
```

<a id="sym-1101713"></a>

## FSkeletonTreeManager::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.cpp, строка 38 · function

```
TSharedRef<ISkeletonTree> FSkeletonTreeManager::CreateSkeletonTree(class USkeleton * InSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

AST · строки 38–41

```
40 Возвращает CreateSkeletonTree(CreateEditableSkeleton(InSkeleton), InSkeletonTreeArgs)
```

<a id="sym-1101714"></a>

## FSkeletonTreeManager::CreateEditableSkeleton

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.cpp, строка 43 · function

```
TSharedRef<FEditableSkeleton> FSkeletonTreeManager::CreateEditableSkeleton(class USkeleton * InSkeleton)
```

AST · строки 43–58

```
45 Вызывает check(InSkeleton)
47 Объявляет — TWeakPtr<FEditableSkeleton>* EditableSkeletonPtr = EditableSkeletons.Find(InSkeleton);
48 Если (EditableSkeletonPtr == nullptr || !(*EditableSkeletonPtr).IsValid())
50   Объявляет — TSharedRef<FEditableSkeleton> NewEditableSkeleton = MakeShareable(new FEditableSkeleton(InSkeleton));
51   Вызывает EditableSkeletons.Add(InSkeleton, NewEditableSkeleton)
52   Возвращает NewEditableSkeleton
54 Иначе
56   Возвращает (*EditableSkeletonPtr).Pin().ToSharedRef()
```

<a id="sym-1101715"></a>

## FSkeletonTreeManager::Get

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.h, строка 18 · prototype

```
FSkeletonTreeManager & FSkeletonTreeManager::Get()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101711)

Комментарий исходника

```
Singleton access
```

<a id="sym-1101716"></a>

## FSkeletonTreeManager::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.h, строка 21 · prototype

```
TSharedRef<ISkeletonTree> FSkeletonTreeManager::CreateSkeletonTree(const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101712)

Комментарий исходника

```
Create a skeleton tree for the given an already-existing editable skeleton
```

<a id="sym-1101717"></a>

## FSkeletonTreeManager::CreateSkeletonTree

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.h, строка 24 · prototype

```
TSharedRef<ISkeletonTree> FSkeletonTreeManager::CreateSkeletonTree(USkeleton * InSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101713)

Комментарий исходника

```
Create a skeleton tree for the requested skeleton
```

<a id="sym-1101718"></a>

## FSkeletonTreeManager::CreateEditableSkeleton

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.h, строка 27 · prototype

```
TSharedRef<FEditableSkeleton> FSkeletonTreeManager::CreateEditableSkeleton(USkeleton * InSkeleton)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101714)

Комментарий исходника

```
Edit a USkeleton via FEditableSkeleton
```

<a id="sym-1101719"></a>

## FSkeletonTreeManager::FSkeletonTreeManager

Source/Editor/SkeletonEditor/Private/SkeletonTreeManager.h, строка 31 · function

```
FSkeletonTreeManager::FSkeletonTreeManager()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1101720"></a>

## FSkeletonTreeSocketItem::FSkeletonTreeSocketItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 21 · function

```
FSkeletonTreeSocketItem::FSkeletonTreeSocketItem(USkeletalMeshSocket * InSocket,ESocketParentType InParentType,bool bInIsCustomized,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 21–44

```
26 Инициализирует — : FSkeletonTreeItem(InSkeletonTree), Socket(InSocket), ParentType(InParentType), bIsCustomized(bInIsCustomized), bInlineEditorExpanded(false)
33 Записывает в OnSocketChangedDelegate значение InSocket->OnPropertyChanged().AddLambda( [SkeletonTree=InSkeletonTree.ToWeakPtr()](const USkeletalMeshSocket*, const FProperty* InProperty) { if (InProperty->GetName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshSocket, BoneName)) { if (TSharedPtr<ISkeletonTree> Tree = SkeletonTree.Pin()) { Tree->Refresh(); } } })
```

<a id="sym-1101721"></a>

## FSkeletonTreeSocketItem::FSkeletonTreeSocketItem::__anon37b07ebe0102

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 35 · function

```
FSkeletonTreeSocketItem::FSkeletonTreeSocketItem::__anon37b07ebe0102(const USkeletalMeshSocket*, const FProperty* InProperty)
```

Лямбда AST · строки 35–43

```
34 Захват лямбды — [SkeletonTree=InSkeletonTree.ToWeakPtr()]
36 Если (InProperty->GetName() == GET_MEMBER_NAME_CHECKED(USkeletalMeshSocket, BoneName))
38   Если (TSharedPtr<ISkeletonTree> Tree = SkeletonTree.Pin())
40     Вызывает Tree->Refresh()
```

<a id="sym-1101722"></a>

## FSkeletonTreeSocketItem::~FSkeletonTreeSocketItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 46 · function

```
FSkeletonTreeSocketItem::~FSkeletonTreeSocketItem()
```

AST · строки 46–49

```
48 Вызывает Socket->OnPropertyChanged().Remove(OnSocketChangedDelegate)
```

<a id="sym-1101723"></a>

## FSkeletonTreeSocketItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 51 · function

```
void FSkeletonTreeSocketItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 51–107

```
53 Объявляет — const FSlateBrush* SocketIcon = ( ParentType == ESocketParentType::Mesh ) ? FAppStyle::GetBrush( "SkeletonTree.MeshSocket" ) : FAppStyle::GetBrush( "SkeletonTree.SkeletonSocket" );
57 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SNew( SImage ) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( SocketIcon ) ]
66 Объявляет — const FSlateFontInfo TextFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
68 Объявляет — FText ToolTip = FText::Format(LOCTEXT("SocketMainTreeItemTooltip", "{0}\n\nHold Alt to duplicate the socket.\nHold Shift to keep the same absolute location on the new parent bone."), GetSocketToolTip());
71 Объявляет — TAttribute<FText> SocketNameAttr = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FSkeletonTreeSocketItem::GetSocketNameAsText));
72 Объявляет — TSharedPtr< SInlineEditableTextBlock > InlineWidget;
74 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) [ SAssignNew( InlineWidget, SInlineEditableTextBlock ) .ColorAndOpacity( this, &FSkeletonTreeSocketItem::GetTextColor ) .Text( SocketNameAttr ) .HighlightText( FilterText ) .Font( TextFont ) .ToolTipText( ToolTip ) .OnVerifyTextChanged( this, &FSkeletonTreeSocketItem::OnVerifySocketNameChanged ) .OnTextCommitted( this, &FSkeletonTreeSocketItem::OnCommitSocketName ) .IsSelected( InIsSelected ) ]
89 Вызывает OnRenameRequested.BindSP( InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
91 Если ( ParentType == ESocketParentType::Mesh )
93   Объявляет — FText SocketSuffix = IsSocketCustomized() ? LOCTEXT( "CustomizedSuffix", " [Mesh]" ) : LOCTEXT( "MeshSuffix", " [Mesh Only]" );
97   Операция — Box->AddSlot() .AutoWidth() [ SNew( STextBlock ) .ColorAndOpacity( FLinearColor::Gray ) .Text( SocketSuffix ) .Font(TextFont) .ToolTipText( ToolTip ) ]
```

<a id="sym-1101724"></a>

## FSkeletonTreeSocketItem::GenerateInlineEditWidget

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 109 · function

```
TSharedRef<SWidget> FSkeletonTreeSocketItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 109–151

```
111 Если (GetDefault<UPersonaOptions>()->bUseInlineSocketEditor)
113   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
114   Объявляет — FDetailsViewArgs DetailsViewArgs;
115   Записывает в DetailsViewArgs.bAllowSearch значение false
116   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
117   Записывает в DetailsViewArgs.bHideSelectionTip значение true
118   Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
119   Записывает в DetailsViewArgs.bShowScrollBar значение false
120   Объявляет — TSharedRef<IDetailsView> DetailsView = EditModule.CreateDetailView(DetailsViewArgs);
121   Вызывает DetailsView->SetObject(Socket)
123   Возвращает SNew(SOverlay) .Visibility_Lambda([this]() { return bInlineEditorExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) + SOverlay::Slot() .Padding(2.0f, 4.0f, 2.0f, 4.0f) [ DetailsView ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(FAppStyle::GetBrush("SkeletonTree.InlineEditorShadowTop")) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(FAppStyle::GetBrush("SkeletonTree.InlineEditorShadowBottom")) ]
147 Иначе
149   Возвращает SNullWidget::NullWidget
```

<a id="sym-1101725"></a>

## FSkeletonTreeSocketItem::GenerateInlineEditWidget::__anon37b07ebe0202

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 124 · function

```
FSkeletonTreeSocketItem::GenerateInlineEditWidget::__anon37b07ebe0202()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Возвращает bInlineEditorExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101726"></a>

## FSkeletonTreeSocketItem::GetTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 153 · function

```
FSlateColor FSkeletonTreeSocketItem::GetTextColor() const
```

AST · строки 153–163

```
155 Если (ParentType == ESocketParentType::Skeleton && bIsCustomized)
157   Возвращает FSlateColor::UseSubduedForeground()
159 Иначе
161   Возвращает FSlateColor::UseForeground()
```

<a id="sym-1101727"></a>

## FSkeletonTreeSocketItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 165 · function

```
TSharedRef<SWidget> FSkeletonTreeSocketItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 165–168

```
167 Возвращает SNullWidget::NullWidget
```

<a id="sym-1101728"></a>

## FSkeletonTreeSocketItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 170 · function

```
void FSkeletonTreeSocketItem::OnItemDoubleClicked()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1101729"></a>

## FSkeletonTreeSocketItem::CanCustomizeSocket

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 175 · function

```
bool FSkeletonTreeSocketItem::CanCustomizeSocket() const
```

AST · строки 175–185

```
179 Если (GetSkeletonTree()->GetPreviewScene().IsValid())
181   Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent();
182   Возвращает PreviewComponent && PreviewComponent->GetSkeletalMeshAsset() && !IsSocketCustomized()
184 Возвращает false
```

<a id="sym-1101730"></a>

## FSkeletonTreeSocketItem::RequestRename

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 187 · function

```
void FSkeletonTreeSocketItem::RequestRename()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1101731"></a>

## FSkeletonTreeSocketItem::OnVerifySocketNameChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 192 · function

```
bool FSkeletonTreeSocketItem::OnVerifySocketNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 192–220

```
196 Объявляет — bool bVerifyName = true;
198 Объявляет — FText NewText = FText::TrimPrecedingAndTrailing(InText);
200 Если (NewText.IsEmpty())
202   Записывает в OutErrorMessage значение LOCTEXT( "EmptySocketName_Error", "Sockets must have a name!")
203   Записывает в bVerifyName значение false
205 Иначе
207   Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletonTree()->GetPreviewScene().IsValid() ? ToRawPtr(GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
208   Записывает в bVerifyName значение !GetEditableSkeleton()->DoesSocketAlreadyExist( Socket, NewText, ParentType, SkeletalMesh )
211   Если ( !bVerifyName )
215     Записывает в OutErrorMessage значение LOCTEXT( "DuplicateSocket_Error", "Socket name in use!")
219 Возвращает bVerifyName
```

<a id="sym-1101732"></a>

## FSkeletonTreeSocketItem::OnCommitSocketName

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 222 · function

```
void FSkeletonTreeSocketItem::OnCommitSocketName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 222–229

```
224 Объявляет — FText NewText = FText::TrimPrecedingAndTrailing(InText);
227 Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletonTree()->GetPreviewScene().IsValid() ? ToRawPtr(GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset()) : nullptr;
228 Вызывает GetEditableSkeleton()->RenameSocket(Socket->SocketName, FName(*NewText.ToString()), SkeletalMesh)
```

<a id="sym-1101733"></a>

## FSkeletonTreeSocketItem::OnDragDetected

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 231 · function

```
FReply FSkeletonTreeSocketItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 231–241

```
233 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
235   Объявляет — FSelectedSocketInfo SocketInfo( Socket, ParentType == ESocketParentType::Skeleton );
237   Возвращает FReply::Handled().BeginDragDrop( FSocketDragDropOp::New( SocketInfo, MouseEvent.GetModifierKeys() ) )
240 Возвращает FReply::Unhandled()
```

<a id="sym-1101734"></a>

## FSkeletonTreeSocketItem::GetSocketToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.cpp, строка 243 · function

```
FText FSkeletonTreeSocketItem::GetSocketToolTip() const
```

AST · строки 243–265

```
245 Объявляет — FText ToolTip;
247 Если ( ParentType == ESocketParentType::Skeleton && bIsCustomized == false )
249   Записывает в ToolTip значение LOCTEXT( "SocketToolTipSkeletonOnly", "This socket is on the skeleton only. It is shared with all meshes that use this skeleton" )
251 Иначе
251   Если ( ParentType == ESocketParentType::Mesh && bIsCustomized == false )
253     Записывает в ToolTip значение LOCTEXT( "SocketToolTipMeshOnly", "This socket is on the current mesh only" )
255   Иначе
255     Если ( ParentType == ESocketParentType::Skeleton )
257       Записывает в ToolTip значение LOCTEXT( "SocketToolTipSkeleton", "This socket is on the skeleton (shared with all meshes that use the skeleton), and the current mesh has duplicated version of it" )
259     Иначе
261       Записывает в ToolTip значение LOCTEXT( "SocketToolTipCustomized", "This socket is on the current mesh, customizing the socket of the same name on the skeleton" )
264 Возвращает ToolTip
```

<a id="sym-1101735"></a>

## FSkeletonTreeSocketItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 21 · prototype

```
FSkeletonTreeSocketItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreeSocketItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1101736"></a>

## FSkeletonTreeSocketItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 28 · prototype

```
void FSkeletonTreeSocketItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101723)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1101737"></a>

## FSkeletonTreeSocketItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 29 · prototype

```
TSharedRef<SWidget> FSkeletonTreeSocketItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101727)

<a id="sym-1101738"></a>

## FSkeletonTreeSocketItem::GenerateInlineEditWidget

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 30 · prototype

```
TSharedRef<SWidget> FSkeletonTreeSocketItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101724)

<a id="sym-1101739"></a>

## FSkeletonTreeSocketItem::HasInlineEditor

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 31 · function

```
bool FSkeletonTreeSocketItem::HasInlineEditor() const
```

AST · строки 31–31

```
31 Возвращает GetDefault<UPersonaOptions>()->bUseInlineSocketEditor
```

<a id="sym-1101740"></a>

## FSkeletonTreeSocketItem::ToggleInlineEditorExpansion

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 32 · function

```
void FSkeletonTreeSocketItem::ToggleInlineEditorExpansion()
```

AST · строки 32–32

```
32 Записывает в bInlineEditorExpanded значение !bInlineEditorExpanded
```

<a id="sym-1101741"></a>

## FSkeletonTreeSocketItem::IsInlineEditorExpanded

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 33 · function

```
bool FSkeletonTreeSocketItem::IsInlineEditorExpanded() const
```

AST · строки 33–33

```
33 Возвращает bInlineEditorExpanded
```

<a id="sym-1101742"></a>

## FSkeletonTreeSocketItem::GetRowItemName

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 34 · function

```
FName FSkeletonTreeSocketItem::GetRowItemName() const
```

AST · строки 34–34

```
34 Возвращает Socket->SocketName
```

<a id="sym-1101743"></a>

## FSkeletonTreeSocketItem::CanRenameItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 35 · function

```
bool FSkeletonTreeSocketItem::CanRenameItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1101744"></a>

## FSkeletonTreeSocketItem::RequestRename

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 36 · prototype

```
void FSkeletonTreeSocketItem::RequestRename()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101730)

<a id="sym-1101745"></a>

## FSkeletonTreeSocketItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 37 · prototype

```
void FSkeletonTreeSocketItem::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101728)

<a id="sym-1101746"></a>

## FSkeletonTreeSocketItem::OnDragDetected

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 38 · prototype

```
FReply FSkeletonTreeSocketItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101733)

<a id="sym-1101747"></a>

## FSkeletonTreeSocketItem::GetObject

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 39 · function

```
UObject * FSkeletonTreeSocketItem::GetObject() const
```

AST · строки 39–39

```
39 Возвращает Socket
```

<a id="sym-1101748"></a>

## FSkeletonTreeSocketItem::GetParentType

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 42 · function

```
ESocketParentType FSkeletonTreeSocketItem::GetParentType() const
```

AST · строки 42–42

```
42 Возвращает ParentType
```

<a id="sym-1101749"></a>

## FSkeletonTreeSocketItem::IsSocketCustomized

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 45 · function

```
bool FSkeletonTreeSocketItem::IsSocketCustomized() const
```

AST · строки 45–45

```
45 Возвращает bIsCustomized
```

<a id="sym-1101750"></a>

## FSkeletonTreeSocketItem::CanCustomizeSocket

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 48 · prototype

```
bool FSkeletonTreeSocketItem::CanCustomizeSocket() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101729)

Комментарий исходника

```
Can we customize this socket?
```

<a id="sym-1101751"></a>

## FSkeletonTreeSocketItem::GetSocket

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 51 · function

```
USkeletalMeshSocket * FSkeletonTreeSocketItem::GetSocket() const
```

AST · строки 51–51

```
51 Возвращает Socket
```

<a id="sym-1101752"></a>

## FSkeletonTreeSocketItem::OnVerifySocketNameChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 55 · prototype

```
bool FSkeletonTreeSocketItem::OnVerifySocketNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101731)

Комментарий исходника

```
Called when user is renaming a socket to verify the name *
```

<a id="sym-1101753"></a>

## FSkeletonTreeSocketItem::OnCommitSocketName

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 58 · prototype

```
void FSkeletonTreeSocketItem::OnCommitSocketName(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101732)

Комментарий исходника

```
Called when user renames a socket *
```

<a id="sym-1101754"></a>

## FSkeletonTreeSocketItem::GetSocketToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 61 · prototype

```
FText FSkeletonTreeSocketItem::GetSocketToolTip() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101734)

Комментарий исходника

```
Function that returns the current tooltip for this socket
```

<a id="sym-1101755"></a>

## FSkeletonTreeSocketItem::GetTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 64 · prototype

```
FSlateColor FSkeletonTreeSocketItem::GetTextColor() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101726)

Комментарий исходника

```
Get the color to display for the socket name
```

<a id="sym-1101756"></a>

## FSkeletonTreeSocketItem::GetSocketNameAsText

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 67 · function

```
FText FSkeletonTreeSocketItem::GetSocketNameAsText() const
```

Возвращает результат FText::FromName с аргументами Socket->SocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FText::FromName(Socket->SocketName)
```

<a id="sym-1101757"></a>

## FSkeletonTreeSocketItem::DECLARE_DELEGATE

Source/Editor/SkeletonEditor/Private/SkeletonTreeSocketItem.h, строка 83 · prototype

```
FSkeletonTreeSocketItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1101758"></a>

## FSkeletonTreeSummoner::FSkeletonTreeSummoner

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.cpp, строка 10 · function

```
FSkeletonTreeSummoner::FSkeletonTreeSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,TSharedRef<ISkeletonTree> InSkeletonTree)
```

AST · строки 10–22

```
11 Инициализирует — : FWorkflowTabFactory(SkeletonEditorTabs::SkeletonTreeTab, InHostingApp) , SkeletonTreePtr(InSkeletonTree)
14 Записывает в TabLabel значение LOCTEXT("SkeletonTreeTabTitle", "Skeleton Tree")
15 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.SkeletonTree")
17 Вызывает EnableTabPadding()
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("SkeletonTreeView", "Skeleton Tree")
21 Записывает в ViewMenuTooltip значение LOCTEXT("SkeletonTreeView_ToolTip", "Shows the skeleton tree")
```

<a id="sym-1101759"></a>

## FSkeletonTreeSummoner::CreateTabToolTipWidget

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.cpp, строка 24 · function

```
TSharedPtr<SToolTip> FSkeletonTreeSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–27

```
26 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("SkeletonTreeTooltip", "The Skeleton Tree tab lets you see and select bones (and sockets) in the skeleton hierarchy."), NULL, TEXT("Shared/Editors/Persona"), TEXT("SkeletonTree_Window"))
```

<a id="sym-1101760"></a>

## FSkeletonTreeSummoner::CreateTabBody

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> FSkeletonTreeSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–39

```
31 Если (SkeletonTreePtr.IsValid())
33   Возвращает SkeletonTreePtr.Pin().ToSharedRef()
35 Иначе
37   Возвращает SNullWidget::NullWidget
```

<a id="sym-1101761"></a>

## FSkeletonTreeSummoner::FSkeletonTreeSummoner

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.h, строка 16 · prototype

```
FSkeletonTreeSummoner::FSkeletonTreeSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,TSharedRef<class ISkeletonTree> InSkeletonTree)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101758)

<a id="sym-1101762"></a>

## FSkeletonTreeSummoner::CreateTabBody

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.h, строка 19 · prototype

```
TSharedRef<SWidget> FSkeletonTreeSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101760)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1101763"></a>

## FSkeletonTreeSummoner::CreateTabToolTipWidget

Source/Editor/SkeletonEditor/Private/SkeletonTreeSummoner.h, строка 20 · prototype

```
TSharedPtr<SToolTip> FSkeletonTreeSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101759)

<a id="sym-1101764"></a>

## FSkeletonTreeVirtualBoneItem::FSkeletonTreeVirtualBoneItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 23 · function

```
FSkeletonTreeVirtualBoneItem::FSkeletonTreeVirtualBoneItem(const FName & InBoneName,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 23–39

```
24 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , BoneName(InBoneName)
27 Объявляет — static const FString BoneProxyPrefix(TEXT("VIRTUALBONEPROXY_"));
29 Записывает в BoneProxy значение NewObject<UBoneProxy>(GetTransientPackage(), *(BoneProxyPrefix + FString::Printf(TEXT("%p"), &InSkeletonTree.Get()) + InBoneName.ToString()))
30 Вызывает BoneProxy->SetFlags(RF_Transactional)
31 Записывает в BoneProxy->BoneName значение InBoneName
32 Записывает в BoneProxy->bIsTransformEditable значение false
33 Объявляет — TSharedPtr<IPersonaPreviewScene> PreviewScene = InSkeletonTree->GetPreviewScene();
34 Если (PreviewScene.IsValid())
36   Записывает в BoneProxy->SkelMeshComponent значение PreviewScene->GetPreviewMeshComponent()
37   Записывает в BoneProxy->WeakPreviewScene значение PreviewScene.ToWeakPtr()
```

<a id="sym-1101765"></a>

## FSkeletonTreeVirtualBoneItem::GetLODIconVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 41 · function

```
EVisibility FSkeletonTreeVirtualBoneItem::GetLODIconVisibility() const
```

AST · строки 41–44

```
43 Возвращает EVisibility::Visible
```

<a id="sym-1101766"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 46 · function

```
void FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 46–116

```
48 Объявляет — const FSlateBrush* LODIcon = FAppStyle::Get().GetBrush("SkeletonTree.Bone");
50 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextColor, InIsSelected) .Image(LODIcon) .Visibility(this, &FSkeletonTreeVirtualBoneItem::GetLODIconVisibility) ]
62 Объявляет — FText ToolTip = GetBoneToolTip();
64 Объявляет — TAttribute<FText> NameAttr = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FSkeletonTreeVirtualBoneItem::GetVirtualBoneNameAsText));
66 Записывает в InlineWidget значение SNew(SInlineEditableTextBlock) .ColorAndOpacity(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextColor, InIsSelected) .Text(NameAttr) .HighlightText(FilterText) .Font(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextFont) .ToolTipText(ToolTip) .OnEnterEditingMode(this, &FSkeletonTreeVirtualBoneItem::OnVirtualBoneNameEditing) .OnVerifyTextChanged(this, &FSkeletonTreeVirtualBoneItem::OnVerifyBoneNameChanged) .OnTextCommitted(this, &FSkeletonTreeVirtualBoneItem::OnCommitVirtualBoneName) .IsSelected(InIsSelected)
77 Вызывает OnRenameRequested.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
79 Операция — Box->AddSlot() .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextColor, InIsSelected) .Text(FText::FromString(VirtualBoneNameHelpers::VirtualBonePrefix)) .Font(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextFont) .Visibility(this, &FSkeletonTreeVirtualBoneItem::GetVirtualBonePrefixVisibility) ]
90 Операция — Box->AddSlot() .Padding(4, 0, 0, 0) .AutoWidth() [ InlineWidget.ToSharedRef() ]
97 Операция — Box->AddSlot() .AutoWidth() .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SNew (STextBlock) .ColorAndOpacity(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextColor, InIsSelected) .Text_Lambda( [BoneName=BoneName, EditableSkeleton=GetEditableSkeleton()]() -> FText { const int32 BoneIndex = EditableSkeleton->GetSkeleton().GetReferenceSkeleton().FindBoneIndex(BoneName); return FText::Format(LOCTEXT("VirtualBoneIndexValue", "<{0}>"), FText::AsNumber(BoneIndex)); }) .Font(this, &FSkeletonTreeVirtualBoneItem::GetBoneTextFont) .ToolTipText( LOCTEXT("VirtualBoneIndexTooltip", "The index of this virtual bone in the reference skeleton's flat list of bones.") ) .Visibility_Lambda([]() -> EVisibility { return GetDefault<UPersonaOptions>()->bShowBoneIndexes ? EVisibility::Visible : EVisibility::Collapsed; }) ]
```

<a id="sym-1101767"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn::__anon2e7ee1c00102

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 105 · function

```
FText FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn::__anon2e7ee1c00102()
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [BoneName=BoneName, EditableSkeleton=GetEditableSkeleton()]
106 Объявляет — const int32 BoneIndex = EditableSkeleton->GetSkeleton().GetReferenceSkeleton().FindBoneIndex(BoneName);
107 Возвращает FText::Format(LOCTEXT("VirtualBoneIndexValue", "<{0}>"), FText::AsNumber(BoneIndex))
```

<a id="sym-1101768"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn::__anon2e7ee1c00202

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 112 · function

```
EVisibility FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn::__anon2e7ee1c00202()
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — []
113 Возвращает GetDefault<UPersonaOptions>()->bShowBoneIndexes ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101769"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 118 · function

```
TSharedRef<SWidget> FSkeletonTreeVirtualBoneItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 118–146

```
120 Если (DataColumnName == ISkeletonTree::Columns::BlendProfile)
122   Возвращает SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .Visibility(this, &FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileVisibility) .Style(&FAppStyle::Get(), "SkeletonTree.HyperlinkSpinBox") .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ContentPadding(0.0f) .Delta(0.01f) .MinValue(0.0f) .MinSliderValue(this, &FSkeletonTreeVirtualBoneItem::GetBlendProfileMinSliderValue) .MaxSliderValue(this, &FSkeletonTreeVirtualBoneItem::GetBlendProfileMaxSliderValue) .Value(this, &FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileScale) .OnValueCommitted(this, &FSkeletonTreeVirtualBoneItem::OnBlendSliderCommitted) .OnValueChanged(this, &FSkeletonTreeVirtualBoneItem::OnBlendSliderChanged) .OnBeginSliderMovement(this, &FSkeletonTreeVirtualBoneItem::OnBeginBlendSliderMovement) .OnEndSliderMovement(this, &FSkeletonTreeVirtualBoneItem::OnEndBlendSliderMovement) .ClearKeyboardFocusOnCommit(true) ]
145 Возвращает SNullWidget::NullWidget
```

<a id="sym-1101770"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 148 · function

```
EVisibility FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileVisibility() const
```

AST · строки 148–151

```
150 Возвращает GetSkeletonTree()->GetSelectedBlendProfile() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101771"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileScale

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 153 · function

```
float FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileScale() const
```

AST · строки 153–161

```
155 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
157   Возвращает CurrentProfile->GetBoneBlendScale(BoneName)
160 Возвращает 0.0
```

<a id="sym-1101772"></a>

## FSkeletonTreeVirtualBoneItem::GetBlendProfileMaxSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 163 · function

```
TOptional<float> FSkeletonTreeVirtualBoneItem::GetBlendProfileMaxSliderValue() const
```

AST · строки 163–171

```
165 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
167   Возвращает (CurrentProfile->GetMode() == EBlendProfileMode::WeightFactor) ? 10.0f : 1.0f
170 Возвращает 1.0f
```

<a id="sym-1101773"></a>

## FSkeletonTreeVirtualBoneItem::GetBlendProfileMinSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 173 · function

```
TOptional<float> FSkeletonTreeVirtualBoneItem::GetBlendProfileMinSliderValue() const
```

AST · строки 173–181

```
175 Если (UBlendProfile* CurrentProfile = GetSkeletonTree()->GetSelectedBlendProfile())
177   Возвращает (CurrentProfile->GetMode() == EBlendProfileMode::WeightFactor) ? 1.0f : 0.0f
180 Возвращает 0.0f
```

<a id="sym-1101774"></a>

## FSkeletonTreeVirtualBoneItem::OnBeginBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 183 · function

```
void FSkeletonTreeVirtualBoneItem::OnBeginBlendSliderMovement()
```

AST · строки 183–199

```
185 Если (bBlendSliderStartedTransaction == false)
187   Записывает в bBlendSliderStartedTransaction значение true
188   Вызывает GEditor->BeginTransaction(LOCTEXT("BlendSliderTransation", "Set Blend Profile Value"))
190   Объявляет — const FName& BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
191   Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
193   Если (BlendProfile)
195     Вызывает BlendProfile->SetFlags(RF_Transactional)
196     Вызывает BlendProfile->Modify()
```

<a id="sym-1101775"></a>

## FSkeletonTreeVirtualBoneItem::OnEndBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 201 · function

```
void FSkeletonTreeVirtualBoneItem::OnEndBlendSliderMovement(float NewValue)
```

AST · строки 201–208

```
203 Если (bBlendSliderStartedTransaction)
205   Вызывает GEditor->EndTransaction()
206   Записывает в bBlendSliderStartedTransaction значение false
```

<a id="sym-1101776"></a>

## FSkeletonTreeVirtualBoneItem::OnBlendSliderCommitted

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 210 · function

```
void FSkeletonTreeVirtualBoneItem::OnBlendSliderCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 210–223

```
212 Объявляет — FName BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
213 Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
215 Если (BlendProfile)
217   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBlendProfileValue", "Set Blend Profile Value"));
218   Вызывает BlendProfile->SetFlags(RF_Transactional)
219   Вызывает BlendProfile->Modify()
221   Вызывает BlendProfile->SetBoneBlendScale(BoneName, NewValue, false, true)
```

<a id="sym-1101777"></a>

## FSkeletonTreeVirtualBoneItem::OnBlendSliderChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 225 · function

```
void FSkeletonTreeVirtualBoneItem::OnBlendSliderChanged(float NewValue)
```

AST · строки 225–234

```
227 Объявляет — const FName& BlendProfileName = GetSkeletonTree()->GetSelectedBlendProfile()->GetFName();
228 Объявляет — UBlendProfile* BlendProfile = GetEditableSkeleton()->GetBlendProfile(BlendProfileName);
230 Если (BlendProfile)
232   Вызывает BlendProfile->SetBoneBlendScale(BoneName, NewValue, false, true)
```

<a id="sym-1101778"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneTextFont

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 236 · function

```
FSlateFontInfo FSkeletonTreeVirtualBoneItem::GetBoneTextFont() const
```

AST · строки 236–239

```
238 Возвращает FAppStyle::GetWidgetStyle<FTextBlockStyle>("SkeletonTree.NormalFont").Font
```

<a id="sym-1101779"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 241 · function

```
FSlateColor FSkeletonTreeVirtualBoneItem::GetBoneTextColor(FIsSelected InIsSelected) const
```

AST · строки 241–257

```
243 Объявляет — bool bIsSelected = false;
244 Если (InIsSelected.IsBound())
246   Записывает в bIsSelected значение InIsSelected.Execute()
249 Если (bIsSelected)
251   Возвращает FSlateColor::UseForeground()
253 Иначе
255   Возвращает FSlateColor(FLinearColor(0.4f, 0.4f, 1.f))
```

<a id="sym-1101780"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 259 · function

```
FText FSkeletonTreeVirtualBoneItem::GetBoneToolTip()
```

Возвращает результат LOCTEXT с аргументами "VirtualBone_ToolTip", "Virtual Bones are added in editor and allow space switching between two different bones in the skeleton.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает LOCTEXT("VirtualBone_ToolTip", "Virtual Bones are added in editor and allow space switching between two different bones in the skeleton.")
```

<a id="sym-1101781"></a>

## FSkeletonTreeVirtualBoneItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 264 · function

```
void FSkeletonTreeVirtualBoneItem::OnItemDoubleClicked()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1101782"></a>

## FSkeletonTreeVirtualBoneItem::HandleDragEnter

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 269 · function

```
void FSkeletonTreeVirtualBoneItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 269–287

```
271 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
274 Если (DragConnectionOp.IsValid())
276   Если (BoneName != DragConnectionOp->GetSocketInfo().Socket->BoneName)
279     Вызывает DragConnectionOp->SetIcon(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok")))
281   Иначе
281     Если (DragConnectionOp->IsAltDrag())
284       Вызывает DragConnectionOp->SetIcon(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Ok")))
```

<a id="sym-1101783"></a>

## FSkeletonTreeVirtualBoneItem::HandleDragLeave

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 289 · function

```
void FSkeletonTreeVirtualBoneItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 289–297

```
291 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
292 Если (DragConnectionOp.IsValid())
295   Вызывает DragConnectionOp->SetIcon(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
```

<a id="sym-1101784"></a>

## FSkeletonTreeVirtualBoneItem::HandleDrop

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 299 · function

```
FReply FSkeletonTreeVirtualBoneItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 299–323

```
301 Объявляет — TSharedPtr<FSocketDragDropOp> DragConnectionOp = DragDropEvent.GetOperationAs<FSocketDragDropOp>();
302 Если (DragConnectionOp.IsValid())
304   Объявляет — FSelectedSocketInfo SocketInfo = DragConnectionOp->GetSocketInfo();
306   Если (DragConnectionOp->IsAltDrag())
310     Вызывает GetSkeletonTree()->DuplicateAndSelectSocket(SocketInfo, BoneName)
312   Иначе
312     Если (BoneName != SocketInfo.Socket->BoneName)
315       Объявляет — USkeletalMesh* SkeletalMesh = GetSkeletonTree()->GetPreviewScene().IsValid() ? GetSkeletonTree()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset() : nullptr;
316       Вызывает GetEditableSkeleton()->SetSocketParent(SocketInfo.Socket->SocketName, BoneName, SkeletalMesh)
318       Возвращает FReply::Handled()
322 Возвращает FReply::Unhandled()
```

<a id="sym-1101785"></a>

## FSkeletonTreeVirtualBoneItem::RequestRename

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 325 · function

```
void FSkeletonTreeVirtualBoneItem::RequestRename()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1101786"></a>

## FSkeletonTreeVirtualBoneItem::OnVirtualBoneNameEditing

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 330 · function

```
void FSkeletonTreeVirtualBoneItem::OnVirtualBoneNameEditing()
```

AST · строки 330–334

```
332 Записывает в CachedBoneNameForRename значение BoneName
333 Записывает в BoneName значение VirtualBoneNameHelpers::RemoveVirtualBonePrefix(BoneName.ToString())
```

<a id="sym-1101787"></a>

## FSkeletonTreeVirtualBoneItem::OnVerifyBoneNameChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 336 · function

```
bool FSkeletonTreeVirtualBoneItem::OnVerifyBoneNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 336–367

```
338 Объявляет — bool bVerifyName = true;
340 Объявляет — FString InTextTrimmed = FText::TrimPrecedingAndTrailing(InText).ToString();
342 Объявляет — FString NewName = VirtualBoneNameHelpers::AddVirtualBonePrefix(InTextTrimmed);
344 Если (InTextTrimmed.IsEmpty())
346   Записывает в OutErrorMessage значение LOCTEXT("EmptyVirtualBoneName_Error", "Virtual bones must have a name!")
347   Записывает в bVerifyName значение false
349 Иначе
351   Если (InTextTrimmed != BoneName.ToString())
353     Записывает в bVerifyName значение !GetEditableSkeleton()->DoesVirtualBoneAlreadyExist(NewName)
356     Если (!bVerifyName)
360       Записывает в OutErrorMessage значение LOCTEXT("DuplicateVirtualBone_Error", "Name in use!")
361       Записывает в bVerifyName значение false
366 Возвращает bVerifyName
```

<a id="sym-1101788"></a>

## FSkeletonTreeVirtualBoneItem::OnCommitVirtualBoneName

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 369 · function

```
void FSkeletonTreeVirtualBoneItem::OnCommitVirtualBoneName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 369–377

```
371 Объявляет — FString NewNameString = VirtualBoneNameHelpers::AddVirtualBonePrefix(FText::TrimPrecedingAndTrailing(InText).ToString());
372 Объявляет — FName NewName(*NewNameString);
375 Вызывает GetEditableSkeleton()->RenameVirtualBone(CachedBoneNameForRename, NewName)
376 Записывает в BoneName значение NewName
```

<a id="sym-1101789"></a>

## FSkeletonTreeVirtualBoneItem::GetVirtualBonePrefixVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 379 · function

```
EVisibility FSkeletonTreeVirtualBoneItem::GetVirtualBonePrefixVisibility() const
```

AST · строки 379–382

```
381 Возвращает InlineWidget->IsInEditMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1101790"></a>

## FSkeletonTreeVirtualBoneItem::EnableBoneProxyTick

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 384 · function

```
void FSkeletonTreeVirtualBoneItem::EnableBoneProxyTick(bool bEnable)
```

Выполняет присваивание BoneProxy->bIsTickable из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в BoneProxy->bIsTickable значение bEnable
```

<a id="sym-1101791"></a>

## FSkeletonTreeVirtualBoneItem::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.cpp, строка 389 · function

```
void FSkeletonTreeVirtualBoneItem::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BoneProxy. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает Collector.AddReferencedObject(BoneProxy)
```

<a id="sym-1101792"></a>

## FSkeletonTreeVirtualBoneItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 23 · prototype

```
FSkeletonTreeVirtualBoneItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreeVirtualBoneItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1101793"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 28 · prototype

```
void FSkeletonTreeVirtualBoneItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101766)

Комментарий исходника

```
Builds the table row widget to display this info
```

<a id="sym-1101794"></a>

## FSkeletonTreeVirtualBoneItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 29 · prototype

```
TSharedRef<SWidget> FSkeletonTreeVirtualBoneItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101769)

<a id="sym-1101795"></a>

## FSkeletonTreeVirtualBoneItem::GetRowItemName

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 30 · function

```
FName FSkeletonTreeVirtualBoneItem::GetRowItemName() const
```

AST · строки 30–30

```
30 Возвращает BoneName
```

<a id="sym-1101796"></a>

## FSkeletonTreeVirtualBoneItem::CanRenameItem

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 31 · function

```
bool FSkeletonTreeVirtualBoneItem::CanRenameItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1101797"></a>

## FSkeletonTreeVirtualBoneItem::RequestRename

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 32 · prototype

```
void FSkeletonTreeVirtualBoneItem::RequestRename()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101785)

<a id="sym-1101798"></a>

## FSkeletonTreeVirtualBoneItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 33 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101781)

<a id="sym-1101799"></a>

## FSkeletonTreeVirtualBoneItem::HandleDragEnter

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 34 · prototype

```
void FSkeletonTreeVirtualBoneItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101782)

<a id="sym-1101800"></a>

## FSkeletonTreeVirtualBoneItem::HandleDragLeave

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 35 · prototype

```
void FSkeletonTreeVirtualBoneItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101783)

<a id="sym-1101801"></a>

## FSkeletonTreeVirtualBoneItem::HandleDrop

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 36 · prototype

```
FReply FSkeletonTreeVirtualBoneItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101784)

<a id="sym-1101802"></a>

## FSkeletonTreeVirtualBoneItem::GetObject

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 37 · function

```
UObject * FSkeletonTreeVirtualBoneItem::GetObject() const
```

AST · строки 37–37

```
37 Возвращает BoneProxy
```

<a id="sym-1101803"></a>

## FSkeletonTreeVirtualBoneItem::AddReferencedObjects

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 40 · prototype

```
void FSkeletonTreeVirtualBoneItem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101791)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1101804"></a>

## FSkeletonTreeVirtualBoneItem::GetReferencerName

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 41 · function

```
FString FSkeletonTreeVirtualBoneItem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSkeletonTreeVirtualBoneItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("FSkeletonTreeVirtualBoneItem")
```

<a id="sym-1101805"></a>

## FSkeletonTreeVirtualBoneItem::GetVirtualBoneNameAsText

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 47 · function

```
FText FSkeletonTreeVirtualBoneItem::GetVirtualBoneNameAsText() const
```

Возвращает результат FText::FromName с аргументами BoneName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FText::FromName(BoneName)
```

<a id="sym-1101806"></a>

## FSkeletonTreeVirtualBoneItem::EnableBoneProxyTick

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 50 · prototype

```
void FSkeletonTreeVirtualBoneItem::EnableBoneProxyTick(bool bEnable)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101790)

Комментарий исходника

```
Enable and disable the bone proxy ticking
```

<a id="sym-1101807"></a>

## FSkeletonTreeVirtualBoneItem::OnBlendSliderCommitted

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 55 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnBlendSliderCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101776)

Комментарий исходника

```
Callback from a slider widget if the text entry is used
```

<a id="sym-1101808"></a>

## FSkeletonTreeVirtualBoneItem::OnBlendSliderChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 58 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnBlendSliderChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101777)

Комментарий исходника

```
Callback from a slider widget if the slider is used
```

<a id="sym-1101809"></a>

## FSkeletonTreeVirtualBoneItem::OnBeginBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 61 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnBeginBlendSliderMovement()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101774)

Комментарий исходника

```
Callback from a slider widget when the user begins sliding
```

<a id="sym-1101810"></a>

## FSkeletonTreeVirtualBoneItem::OnEndBlendSliderMovement

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 64 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnEndBlendSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101775)

Комментарий исходника

```
Callback from a slider widget when the user has finished sliding
```

<a id="sym-1101811"></a>

## FSkeletonTreeVirtualBoneItem::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 67 · prototype

```
void FSkeletonTreeVirtualBoneItem::SetBoneTranslationRetargetingMode(EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

Комментарий исходника

```
Set Translation Retargeting Mode for this bone.
```

<a id="sym-1101812"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileScale

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 70 · prototype

```
float FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileScale() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101771)

Комментарий исходника

```
Get the current Blend Scale for this bone
```

<a id="sym-1101813"></a>

## FSkeletonTreeVirtualBoneItem::GetBlendProfileMaxSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 73 · prototype

```
TOptional<float> FSkeletonTreeVirtualBoneItem::GetBlendProfileMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101772)

Комментарий исходника

```
Get the max slider value supported by the selected blend profile's mode
```

<a id="sym-1101814"></a>

## FSkeletonTreeVirtualBoneItem::GetBlendProfileMinSliderValue

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 76 · prototype

```
TOptional<float> FSkeletonTreeVirtualBoneItem::GetBlendProfileMinSliderValue() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101773)

Комментарий исходника

```
Get the min slider value supported by the selected blend profile's mode
```

<a id="sym-1101815"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 79 · prototype

```
EVisibility FSkeletonTreeVirtualBoneItem::GetBoneBlendProfileVisibility() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101770)

Комментарий исходника

```
Used to hide the Bone Profile row widget if there is no current Blend Profile
```

<a id="sym-1101816"></a>

## FSkeletonTreeVirtualBoneItem::OnVirtualBoneNameEditing

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 82 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnVirtualBoneNameEditing()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101786)

Комментарий исходника

```
Called when we are about to rename a virtual bone
```

<a id="sym-1101817"></a>

## FSkeletonTreeVirtualBoneItem::OnVerifyBoneNameChanged

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 85 · prototype

```
bool FSkeletonTreeVirtualBoneItem::OnVerifyBoneNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101787)

Комментарий исходника

```
Called when user is renaming this bone to verify the name *
```

<a id="sym-1101818"></a>

## FSkeletonTreeVirtualBoneItem::OnCommitVirtualBoneName

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 88 · prototype

```
void FSkeletonTreeVirtualBoneItem::OnCommitVirtualBoneName(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101788)

Комментарий исходника

```
Called when user renames this bone *
```

<a id="sym-1101819"></a>

## FSkeletonTreeVirtualBoneItem::GetVirtualBonePrefixVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 91 · prototype

```
EVisibility FSkeletonTreeVirtualBoneItem::GetVirtualBonePrefixVisibility() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101789)

Комментарий исходника

```
Called to get the visibility of the Prefix label during rename
```

<a id="sym-1101820"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneTextFont

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 94 · prototype

```
FSlateFontInfo FSkeletonTreeVirtualBoneItem::GetBoneTextFont() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101778)

Комментарий исходника

```
Gets the font for displaying bone text in the skeletal tree
```

<a id="sym-1101821"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneTextColor

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 97 · prototype

```
FSlateColor FSkeletonTreeVirtualBoneItem::GetBoneTextColor(FIsSelected InIsSelected) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101779)

Комментарий исходника

```
Get the text color based on bone part of skeleton or part of mesh
```

<a id="sym-1101822"></a>

## FSkeletonTreeVirtualBoneItem::GetLODIconVisibility

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 100 · prototype

```
EVisibility FSkeletonTreeVirtualBoneItem::GetLODIconVisibility() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101765)

Комментарий исходника

```
visibility of the icon
```

<a id="sym-1101823"></a>

## FSkeletonTreeVirtualBoneItem::GetBoneToolTip

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 103 · prototype

```
FText FSkeletonTreeVirtualBoneItem::GetBoneToolTip()
```

[Разбор связанной реализации](symbols-1102.md#sym-1101780)

Комментарий исходника

```
Function that returns the current tooltip for this bone, depending on how it's used by the mesh
```

<a id="sym-1101824"></a>

## FSkeletonTreeVirtualBoneItem::DECLARE_DELEGATE

Source/Editor/SkeletonEditor/Private/SkeletonTreeVirtualBoneItem.h, строка 116 · prototype

```
FSkeletonTreeVirtualBoneItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1101825"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SkeletonEditor/Public/BlendProfilePicker.h, строка 9 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBlendProfileSelected,UBlendProfile *)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBlendProfileSelected,UBlendProfile *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1101826"></a>

## ENUM_CLASS_FLAGS

Source/Editor/SkeletonEditor/Public/BlendProfilePicker.h, строка 17 · prototype

```
ENUM_CLASS_FLAGS(EBlendProfilePickerMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1101827"></a>

## FBlendProfilePickerArgs::FBlendProfilePickerArgs

Source/Editor/SkeletonEditor/Public/BlendProfilePicker.h, строка 43 · function

```
FBlendProfilePickerArgs::FBlendProfilePickerArgs()
```

AST · строки 43–51

```
44 Инициализирует — : InitialProfile(nullptr) , OnBlendProfileSelected() , bAllowNew(false) , bAllowClear(false) , bAllowModify(false) , SupportedBlendProfileModes(EBlendProfilePickerMode::AllModes) , PropertyHandle(nullptr)
51 Пустое тело функции.
```

<a id="sym-1101828"></a>

## UBoneProxy::UBoneProxy

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 29 · prototype

```
UE_API UBoneProxy::UBoneProxy()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100973)

<a id="sym-1101829"></a>

## UBoneProxy::PreEditChange

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 46 · prototype

```
UE_API void UBoneProxy::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100987)

Комментарий исходника

```
UObject interface
```

<a id="sym-1101830"></a>

## UBoneProxy::PostEditChangeProperty

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 47 · prototype

```
UE_API void UBoneProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100988)

<a id="sym-1101831"></a>

## UBoneProxy::OnPreEditChange

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 50 · prototype

```
UE_API void UBoneProxy::OnPreEditChange(FName PropertyName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100989)

Комментарий исходника

```
overload based on a property name
```

<a id="sym-1101832"></a>

## UBoneProxy::OnPostEditChangeProperty

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 51 · prototype

```
UE_API void UBoneProxy::OnPostEditChangeProperty(FName PropertyName)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100990)

<a id="sym-1101833"></a>

## UBoneProxy::Tick

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 54 · prototype

```
UE_API void UBoneProxy::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100975)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-1101834"></a>

## UBoneProxy::IsTickable

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 55 · prototype

```
UE_API bool UBoneProxy::IsTickable() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100976)

<a id="sym-1101835"></a>

## UBoneProxy::GetStatId

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 56 · prototype

```
UE_API TStatId UBoneProxy::GetStatId() const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100977)

<a id="sym-1101836"></a>

## UBoneProxy::GetNumericValue

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 128 · prototype

```
UE_API TOptional<FVector::FReal> UBoneProxy::GetNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,ETransformType TransformType) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100978)

Комментарий исходника

```
Method to react to retrieval of numeric values for the widget
```

<a id="sym-1101837"></a>

## UBoneProxy::GetMultiNumericValue

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 135 · prototype

```
UE_API TOptional<FVector::FReal> UBoneProxy::GetMultiNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,ETransformType TransformType,TArrayView<UBoneProxy * > BoneProxies)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100979)

Комментарий исходника

```
Static method to retrieve a value for a list of proxies
```

<a id="sym-1101838"></a>

## UBoneProxy::OnNumericValueChanged

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 143 · prototype

```
UE_API void UBoneProxy::OnNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETransformType TransformType)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100980)

Комментарий исходника

```
Method to react to changes of numeric values in the widget
```

<a id="sym-1101839"></a>

## UBoneProxy::OnSliderMovementStateChanged

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 150 · prototype

```
UE_API void UBoneProxy::OnSliderMovementStateChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ESliderMovementState SliderMovementState,TArrayView<UBoneProxy * > BoneProxies)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100981)

<a id="sym-1101840"></a>

## UBoneProxy::OnMultiNumericValueChanged

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 159 · prototype

```
UE_API void UBoneProxy::OnMultiNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FVector::FReal Value,ETextCommit::Type InCommitType,bool bInTransactional,ETransformType TransformType,TArrayView<UBoneProxy * > BoneProxies)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100982)

Комментарий исходника

```
Method to react to changes of numeric values in the widget
```

<a id="sym-1101841"></a>

## UBoneProxy::DiffersFromDefault

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 170 · prototype

```
UE_API bool UBoneProxy::DiffersFromDefault(ESlateTransformComponent::Type Component,ETransformType TransformType) const
```

[Разбор связанной реализации](symbols-1101.md#sym-1100983)

Комментарий исходника

```
Returns true if a given transform component differs from the reference
```

<a id="sym-1101842"></a>

## UBoneProxy::ResetToDefault

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 173 · prototype

```
UE_API void UBoneProxy::ResetToDefault(ESlateTransformComponent::Type InComponent,ETransformType TransformType)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100984)

Комментарий исходника

```
Resets the bone transform's component to its reference
```

<a id="sym-1101843"></a>

## UBoneProxy::BeginSetValueTransaction

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 176 · prototype

```
UE_API void UBoneProxy::BeginSetValueTransaction(ESlateTransformComponent::Type InComponent,TArrayView<UBoneProxy * > BoneProxies)
```

[Разбор связанной реализации](symbols-1101.md#sym-1100985)

<a id="sym-1101844"></a>

## UBoneProxy::EndTransaction

Source/Editor/SkeletonEditor/Public/BoneProxy.h, строка 177 · prototype

```
UE_API void UBoneProxy::EndTransaction()
```

[Разбор связанной реализации](symbols-1101.md#sym-1100986)

<a id="sym-1101845"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSmartNameChanged,const FName &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSmartNameChanged,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1101846"></a>

## IEditableSkeleton::GetSkeleton

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 28 · prototype

```
const class USkeleton & IEditableSkeleton::GetSkeleton() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101847"></a>

## IEditableSkeleton::IsSkeletonValid

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 31 · prototype

```
bool IEditableSkeleton::IsSkeletonValid() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101848"></a>

## IEditableSkeleton::GetBlendProfiles

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 34 · prototype

```
const TArray<class UBlendProfile * > & IEditableSkeleton::GetBlendProfiles() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101849"></a>

## IEditableSkeleton::GetBlendProfile

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 37 · prototype

```
class:UBlendProfile * IEditableSkeleton::GetBlendProfile(const FName & InBlendProfileName)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101850"></a>

## IEditableSkeleton::CreateNewBlendProfile

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 40 · prototype

```
class:UBlendProfile * IEditableSkeleton::CreateNewBlendProfile(const FName & InBlendProfileName)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101851"></a>

## IEditableSkeleton::RemoveBlendProfile

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 43 · prototype

```
void IEditableSkeleton::RemoveBlendProfile(UBlendProfile * InBlendProfile)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101852"></a>

## IEditableSkeleton::RenameBlendProfile

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 46 · prototype

```
class:UBlendProfile * IEditableSkeleton::RenameBlendProfile(const FName & InBlendProfileName,const FName & InNewBlendProfileName)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101853"></a>

## IEditableSkeleton::SetBlendProfileScale

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 49 · prototype

```
void IEditableSkeleton::SetBlendProfileScale(const FName & InBlendProfileName,const FName & InBoneName,float InNewScale,bool bInRecurse)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101854"></a>

## IEditableSkeleton::SetBlendProfileMode

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 52 · prototype

```
void IEditableSkeleton::SetBlendProfileMode(FName InBlendProfileName,EBlendProfileMode ProfileMode)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101855"></a>

## IEditableSkeleton::AddSocket

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 55 · prototype

```
USkeletalMeshSocket * IEditableSkeleton::AddSocket(const FName & InBoneName)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101856"></a>

## IEditableSkeleton::DuplicateSocket

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 58 · prototype

```
class:USkeletalMeshSocket * IEditableSkeleton::DuplicateSocket(const struct FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName,USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101857"></a>

## IEditableSkeleton::RenameSocket

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 61 · prototype

```
void IEditableSkeleton::RenameSocket(const FName OldSocketName,const FName NewSocketName,USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101858"></a>

## IEditableSkeleton::SetSocketParent

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 64 · prototype

```
void IEditableSkeleton::SetSocketParent(const FName & SocketName,const FName & NewParentName,USkeletalMesh * InSkeletalMesh,bool bKeepAbsoluteLocation=false)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101859"></a>

## IEditableSkeleton::DoesSocketAlreadyExist

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 67 · prototype

```
bool IEditableSkeleton::DoesSocketAlreadyExist(const class USkeletalMeshSocket * InSocket,const FText & InSocketName,ESocketParentType SocketParentType,USkeletalMesh * InSkeletalMesh) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101860"></a>

## IEditableSkeleton::ValidatePreviewAttachedObjects

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 74 · prototype

```
int32 IEditableSkeleton::ValidatePreviewAttachedObjects()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101861"></a>

## IEditableSkeleton::RecreateBoneTree

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 85 · prototype

```
void IEditableSkeleton::RecreateBoneTree(class USkeletalMesh * NewPreviewMesh)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101862"></a>

## IEditableSkeleton::DeleteAnimNotifies

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 91 · prototype

```
int32 IEditableSkeleton::DeleteAnimNotifies(const TArray<FName> & InotifyNames,bool bDeleteFromAnimations=true)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101863"></a>

## IEditableSkeleton::DeleteSyncMarkers

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 97 · prototype

```
int32 IEditableSkeleton::DeleteSyncMarkers(const TArray<FName> & ISyncMarkerNames,bool bDeleteFromAnimations=true)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101864"></a>

## IEditableSkeleton::AddNotify

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 102 · prototype

```
void IEditableSkeleton::AddNotify(FName NewName)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101865"></a>

## IEditableSkeleton::RenameNotify

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 108 · prototype

```
int32 IEditableSkeleton::RenameNotify(const FName NewName,const FName OldName,bool bRenameInAnimations=true)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101866"></a>

## IEditableSkeleton::AddSyncMarker

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 113 · prototype

```
void IEditableSkeleton::AddSyncMarker(FName NewName)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101867"></a>

## IEditableSkeleton::RenameSyncMarker

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 119 · prototype

```
int32 IEditableSkeleton::RenameSyncMarker(FName NewName,const FName OldName,bool bRenameInAnimations=true)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101868"></a>

## IEditableSkeleton::BroadcastNotifyChanged

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 122 · prototype

```
void IEditableSkeleton::BroadcastNotifyChanged()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101869"></a>

## IEditableSkeleton::GetCompatibleAnimSequences

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 125 · prototype

```
void IEditableSkeleton::GetCompatibleAnimSequences(TArray<struct FAssetData> & OutAssets)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101870"></a>

## IEditableSkeleton::SetPreviewMesh

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 128 · prototype

```
void IEditableSkeleton::SetPreviewMesh(class USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101871"></a>

## IEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 131 · prototype

```
void IEditableSkeleton::LoadAdditionalPreviewSkeletalMeshes()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101872"></a>

## IEditableSkeleton::SetAdditionalPreviewSkeletalMeshes

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 134 · prototype

```
void IEditableSkeleton::SetAdditionalPreviewSkeletalMeshes(class UDataAsset * InPreviewCollectionAsset)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101873"></a>

## IEditableSkeleton::RenameRetargetSource

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 137 · prototype

```
void IEditableSkeleton::RenameRetargetSource(const FName InOldName,const FName InNewName)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101874"></a>

## IEditableSkeleton::AddRetargetSource

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 140 · prototype

```
void IEditableSkeleton::AddRetargetSource(const FName & InName,USkeletalMesh * InReferenceMesh)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101875"></a>

## IEditableSkeleton::DeleteRetargetSources

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 143 · prototype

```
void IEditableSkeleton::DeleteRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101876"></a>

## IEditableSkeleton::RefreshRetargetSources

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 146 · prototype

```
void IEditableSkeleton::RefreshRetargetSources(const TArray<FName> & InRetargetSourceNames)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101877"></a>

## IEditableSkeleton::AddCompatibleSkeleton

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 149 · prototype

```
void IEditableSkeleton::AddCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101878"></a>

## IEditableSkeleton::RemoveCompatibleSkeleton

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 152 · prototype

```
void IEditableSkeleton::RemoveCompatibleSkeleton(const USkeleton * InCompatibleSkeleton)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101879"></a>

## IEditableSkeleton::RemoveUnusedBones

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 155 · prototype

```
void IEditableSkeleton::RemoveUnusedBones()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101880"></a>

## IEditableSkeleton::FindUnusedBones

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 158 · prototype

```
void IEditableSkeleton::FindUnusedBones(TArray<FName> & OutUnusedBones,bool bSilent=false)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101881"></a>

## IEditableSkeleton::UpdateSkeletonReferencePose

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 161 · prototype

```
void IEditableSkeleton::UpdateSkeletonReferencePose(class USkeletalMesh * InSkeletalMesh)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101882"></a>

## IEditableSkeleton::RegisterSlotNode

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 164 · prototype

```
void IEditableSkeleton::RegisterSlotNode(const FName & InSlotName)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101883"></a>

## IEditableSkeleton::AddSlotGroupName

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 167 · prototype

```
bool IEditableSkeleton::AddSlotGroupName(const FName & InSlotName)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101884"></a>

## IEditableSkeleton::SetSlotGroupName

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 170 · prototype

```
void IEditableSkeleton::SetSlotGroupName(const FName & InSlotName,const FName & InGroupName)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101885"></a>

## IEditableSkeleton::DeleteSlotName

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 173 · prototype

```
void IEditableSkeleton::DeleteSlotName(const FName & InSlotName)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101886"></a>

## IEditableSkeleton::DeleteSlotGroup

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 176 · prototype

```
void IEditableSkeleton::DeleteSlotGroup(const FName & InGroupName)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101887"></a>

## IEditableSkeleton::RenameSlotName

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 179 · prototype

```
void IEditableSkeleton::RenameSlotName(const FName InOldSlotName,const FName InNewSlotName)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101888"></a>

## IEditableSkeleton::RegisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 182 · prototype

```
void IEditableSkeleton::RegisterOnNotifiesChanged(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101889"></a>

## IEditableSkeleton::UnregisterOnNotifiesChanged

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 185 · prototype

```
void IEditableSkeleton::UnregisterOnNotifiesChanged(FDelegateUserObject Thing)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101890"></a>

## IEditableSkeleton::RegisterOnSlotsChanged

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 188 · prototype

```
FDelegateHandle IEditableSkeleton::RegisterOnSlotsChanged(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101891"></a>

## IEditableSkeleton::UnregisterOnSlotsChanged

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 191 · prototype

```
void IEditableSkeleton::UnregisterOnSlotsChanged(FDelegateHandle InHandle)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101892"></a>

## IEditableSkeleton::SetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 194 · prototype

```
void IEditableSkeleton::SetBoneTranslationRetargetingMode(FName InBoneName,EBoneTranslationRetargetingMode::Type NewRetargetingMode)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101893"></a>

## IEditableSkeleton::GetBoneTranslationRetargetingMode

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 197 · prototype

```
EBoneTranslationRetargetingMode::Type IEditableSkeleton::GetBoneTranslationRetargetingMode(FName InBoneName) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101894"></a>

## IEditableSkeleton::DoesVirtualBoneAlreadyExist

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 200 · prototype

```
bool IEditableSkeleton::DoesVirtualBoneAlreadyExist(const FString & InVBName) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101895"></a>

## IEditableSkeleton::RenameVirtualBone

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 203 · prototype

```
void IEditableSkeleton::RenameVirtualBone(const FName OriginalName,const FName InVBName)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101896"></a>

## IEditableSkeleton::RefreshBoneTree

Source/Editor/SkeletonEditor/Public/IEditableSkeleton.h, строка 206 · prototype

```
void IEditableSkeleton::RefreshBoneTree()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101897"></a>

## ISkeletonEditor::GetAssetBrowser

Source/Editor/SkeletonEditor/Public/ISkeletonEditor.h, строка 15 · prototype

```
IAnimationSequenceBrowser * ISkeletonEditor::GetAssetBrowser() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101898"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletonEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1101899"></a>

## ISkeletonEditorModule::CreateSkeletonEditor

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 24 · prototype

```
TSharedRef<ISkeletonEditor> ISkeletonEditorModule::CreateSkeletonEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,class USkeleton * InSkeleton)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101900"></a>

## ISkeletonEditorModule::CreateSkeletonTree

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 27 · prototype

```
TSharedRef<ISkeletonTree> ISkeletonEditorModule::CreateSkeletonTree(USkeleton * InSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101901"></a>

## ISkeletonEditorModule::CreateSkeletonTree

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 30 · prototype

```
TSharedRef<ISkeletonTree> ISkeletonEditorModule::CreateSkeletonTree(const TSharedRef<IEditableSkeleton> & InEditableSkeleton,const FSkeletonTreeArgs & InSkeletonTreeArgs)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101902"></a>

## ISkeletonEditorModule::CreateSkeletonTreeTabFactory

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 33 · prototype

```
TSharedRef<class FWorkflowTabFactory> ISkeletonEditorModule::CreateSkeletonTreeTabFactory(const TSharedRef<class FWorkflowCentricApplication> & InHostingApp,const TSharedRef<ISkeletonTree> & InSkeletonTree)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101903"></a>

## ISkeletonEditorModule::CreateEditableSkeleton

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 36 · prototype

```
TSharedRef<IEditableSkeleton> ISkeletonEditorModule::CreateEditableSkeleton(USkeleton * InSkeleton)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101904"></a>

## ISkeletonEditorModule::CreateBlendProfilePicker

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 39 · prototype

```
TSharedRef<SWidget> ISkeletonEditorModule::CreateBlendProfilePicker(USkeleton * InSkeleton,const FBlendProfilePickerArgs & InArgs=FBlendProfilePickerArgs ())
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101905"></a>

## ISkeletonEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 42 · prototype

```
ISkeletonEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FSkeletonEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<ISkeletonEditor>)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FSkeletonEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<ISkeletonEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1101906"></a>

## ISkeletonEditorModule::GetAllSkeletonEditorToolbarExtenders

Source/Editor/SkeletonEditor/Public/ISkeletonEditorModule.h, строка 43 · prototype

```
TArray<FSkeletonEditorToolbarExtender> & ISkeletonEditorModule::GetAllSkeletonEditorToolbarExtenders()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101907"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSkeletonTreeSelectionChangedMulticast,const TArrayView<TSharedPtr<ISkeletonTreeItem>> &,ESelectInfo::Type)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSkeletonTreeSelectionChangedMulticast,const TArrayView<TSharedPtr<ISkeletonTreeItem>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1101908"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnObjectSelectedMulticast,UObject *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectSelectedMulticast,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1101909"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetFilterText,TArray<FText> &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetFilterText,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1101910"></a>

## FSkeletonTreeArgs::FSkeletonTreeArgs

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 46 · function

```
FSkeletonTreeArgs::FSkeletonTreeArgs()
```

AST · строки 46–56

```
47 Инициализирует — : Mode(ESkeletonTreeMode::Editor) , ContextName(TEXT("SkeletonTree")) , bShowBlendProfiles(true) , bShowFilterMenu(true) , bShowDebugVisualizationOptions(false) , bAllowMeshOperations(true) , bAllowSkeletonOperations(true) , bHideBonesByDefault(false) , bAllowInvisibleItemSelection(false)
56 Пустое тело функции.
```

<a id="sym-1101911"></a>

## ISkeletonTree::DebugVisualizationOptionsName

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 113 · function

```
const FName ISkeletonTree::DebugVisualizationOptionsName()
```

AST · строки 113–113

```
113 Возвращает Columns::DebugVisualization
```

<a id="sym-1101912"></a>

## ISkeletonTree::Refresh

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 116 · prototype

```
void ISkeletonTree::Refresh()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101913"></a>

## ISkeletonTree::RefreshFilter

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 119 · prototype

```
void ISkeletonTree::RefreshFilter()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101914"></a>

## ISkeletonTree::GetEditableSkeleton

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 122 · prototype

```
TSharedRef<class IEditableSkeleton> ISkeletonTree::GetEditableSkeleton() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101915"></a>

## ISkeletonTree::GetPreviewScene

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 125 · prototype

```
TSharedPtr<class IPersonaPreviewScene> ISkeletonTree::GetPreviewScene() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101916"></a>

## ISkeletonTree::SetSkeletalMesh

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 128 · prototype

```
void ISkeletonTree::SetSkeletalMesh(class USkeletalMesh * NewSkeletalMesh)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101917"></a>

## ISkeletonTree::SetSelectedSocket

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 131 · prototype

```
void ISkeletonTree::SetSelectedSocket(const struct FSelectedSocketInfo & InSocketInfo)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101918"></a>

## ISkeletonTree::SetSelectedBone

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 135 · function

```
void ISkeletonTree::SetSelectedBone(const FName & InBoneName)
```

Передаёт управление SetSelectedBone с аргументами InBoneName, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 135–135

```
135 Вызывает SetSelectedBone(InBoneName, ESelectInfo::Direct)
```

<a id="sym-1101919"></a>

## ISkeletonTree::SetSelectedBone

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 138 · prototype

```
void ISkeletonTree::SetSelectedBone(const FName & InBoneName,ESelectInfo::Type InSelectInfo)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101920"></a>

## ISkeletonTree::SetSelectedBones

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 141 · prototype

```
void ISkeletonTree::SetSelectedBones(const TArray<FName> & InBoneNames,ESelectInfo::Type InSelectInfo)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101921"></a>

## ISkeletonTree::DeselectAll

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 144 · prototype

```
void ISkeletonTree::DeselectAll()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101922"></a>

## ISkeletonTree::GetSelectedItems

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 147 · prototype

```
TArray<TSharedPtr<ISkeletonTreeItem>> ISkeletonTree::GetSelectedItems() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101923"></a>

## ISkeletonTree::SelectItemsBy

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 150 · prototype

```
void ISkeletonTree::SelectItemsBy(TFunctionRef<bool (const TSharedRef<ISkeletonTreeItem> &,bool &)> Predicate,const ESelectInfo::Type SelectInfo=ESelectInfo::Direct) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101924"></a>

## ISkeletonTree::DuplicateAndSelectSocket

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 153 · prototype

```
void ISkeletonTree::DuplicateAndSelectSocket(const FSelectedSocketInfo & SocketInfoToDuplicate,const FName & NewParentBoneName=FName ())
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101925"></a>

## ISkeletonTree::RegisterOnSelectionChanged

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 156 · prototype

```
FDelegateHandle ISkeletonTree::RegisterOnSelectionChanged(const FOnSkeletonTreeSelectionChanged & Delegate)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101926"></a>

## ISkeletonTree::UnregisterOnSelectionChanged

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 159 · prototype

```
void ISkeletonTree::UnregisterOnSelectionChanged(FDelegateHandle DelegateHandle)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101927"></a>

## ISkeletonTree::GetSelectedBlendProfile

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 162 · prototype

```
UBlendProfile * ISkeletonTree::GetSelectedBlendProfile()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101928"></a>

## ISkeletonTree::AttachAssets

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 165 · prototype

```
void ISkeletonTree::AttachAssets(const TSharedRef<class ISkeletonTreeItem> & TargetItem,const TArray<FAssetData> & AssetData)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101929"></a>

## ISkeletonTree::GetSearchWidget

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 168 · prototype

```
TSharedPtr<SWidget> ISkeletonTree::GetSearchWidget() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101930"></a>

## ISkeletonTree::GetPinnedCommandList

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 171 · prototype

```
TSharedPtr<IPinnedCommandList> ISkeletonTree::GetPinnedCommandList() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101931"></a>

## ISkeletonTree::ResetBoneTransforms

Source/Editor/SkeletonEditor/Public/ISkeletonTree.h, строка 174 · prototype

```
void ISkeletonTree::ResetBoneTransforms(const bool bSelectedOnly)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101932"></a>

## FSkeletonTreeBuilderOutput::FSkeletonTreeBuilderOutput

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 18 · function

```
FSkeletonTreeBuilderOutput::FSkeletonTreeBuilderOutput(TArray<TSharedPtr<class ISkeletonTreeItem>> & InItems,TArray<TSharedPtr<class ISkeletonTreeItem>> & InLinearItems)
```

AST · строки 18–21

```
19 Инициализирует — : Items(InItems) , LinearItems(InLinearItems)
21 Пустое тело функции.
```

<a id="sym-1101933"></a>

## FSkeletonTreeBuilderOutput::Add

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 30 · prototype

```
UE_API void FSkeletonTreeBuilderOutput::Add(const TSharedPtr<class ISkeletonTreeItem> & InItem,const FName & InParentName,TArrayView<const FName> InParentTypes,bool bAddToHead=false)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101683)

Комментарий исходника

```
Add an item to the output
@param	InItem			The item to add
@param	InParentName	The name of the item's parent
@param	InParentTypes	The types of items to search. If this is empty all items will be searched.
@param	bAddToHead		Whether to add the item to the start or end of the parent's children array
```

<a id="sym-1101934"></a>

## FSkeletonTreeBuilderOutput::Add

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 39 · function

```
void FSkeletonTreeBuilderOutput::Add(const TSharedPtr<class ISkeletonTreeItem> & InItem,const FName & InParentName,std::initializer_list<FName> InParentTypes,bool bAddToHead=false)
```

AST · строки 39–42

```
41 Вызывает Add(InItem, InParentName, MakeArrayView(InParentTypes), bAddToHead)
```

<a id="sym-1101935"></a>

## FSkeletonTreeBuilderOutput::Add

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 51 · prototype

```
UE_API void FSkeletonTreeBuilderOutput::Add(const TSharedPtr<class ISkeletonTreeItem> & InItem,const FName & InParentName,const FName & InParentType,bool bAddToHead=false)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101682)

Комментарий исходника

```
Add an item to the output
@param	InItem			The item to add
@param	InParentName	The name of the item's parent
@param	InParentType	The type of items to search. If this is NAME_None all items will be searched.
@param	bAddToHead		Whether to add the item to the start or end of the parent's children array
```

<a id="sym-1101936"></a>

## FSkeletonTreeBuilderOutput::Find

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 59 · prototype

```
UE_API TSharedPtr<class ISkeletonTreeItem> FSkeletonTreeBuilderOutput::Find(const FName & InName,TArrayView<const FName> InTypes) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101685)

Комментарий исходника

```
Find the item with the specified name
@param	InName	The item's name
@param	InTypes	The types of items to search. If this is empty all items will be searched.
@return the item found, or an invalid ptr if it was not found.
```

<a id="sym-1101937"></a>

## FSkeletonTreeBuilderOutput::Find

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 67 · function

```
TSharedPtr<class ISkeletonTreeItem> FSkeletonTreeBuilderOutput::Find(const FName & InName,std::initializer_list<FName> InTypes) const
```

AST · строки 67–70

```
69 Возвращает Find(InName, MakeArrayView(InTypes))
```

<a id="sym-1101938"></a>

## FSkeletonTreeBuilderOutput::Find

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 78 · prototype

```
UE_API TSharedPtr<class ISkeletonTreeItem> FSkeletonTreeBuilderOutput::Find(const FName & InName,const FName & InType) const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101684)

Комментарий исходника

```
Find the item with the specified name
@param	InName	The item's name
@param	InType	The type of items to search. If this is NAME_None all items will be searched.
@return the item found, or an invalid ptr if it was not found.
```

<a id="sym-1101939"></a>

## FSkeletonTreeFilterArgs::FSkeletonTreeFilterArgs

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 91 · function

```
FSkeletonTreeFilterArgs::FSkeletonTreeFilterArgs(TSharedPtr<FTextFilterExpressionEvaluator> InTextFilter)
```

AST · строки 91–94

```
92 Инициализирует — : TextFilter(InTextFilter) , bFlattenHierarchyOnFilter(true)
94 Пустое тело функции.
```

<a id="sym-1101940"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 104 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ESkeletonTreeFilterResult,FOnFilterSkeletonTreeItem,const FSkeletonTreeFilterArgs &,const TSharedPtr<class ISkeletonTreeItem> &)
```

Явное объявление · строки 104–104

```
Объявляет одноадресный делегат. Аргументы объявления — (ESkeletonTreeFilterResult,FOnFilterSkeletonTreeItem,const FSkeletonTreeFilterArgs &,const TSharedPtr<class ISkeletonTreeItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1101941"></a>

## ISkeletonTreeBuilder::~ISkeletonTreeBuilder

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 111 · prototype

```
ISkeletonTreeBuilder::~ISkeletonTreeBuilder()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1101942"></a>

## ISkeletonTreeBuilder::Initialize

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 114 · prototype

```
void ISkeletonTreeBuilder::Initialize(const TSharedRef<class ISkeletonTree> & InSkeletonTree,const TSharedPtr<class IPersonaPreviewScene> & InPreviewScene,FOnFilterSkeletonTreeItem InOnFilterSkeletonTreeItem)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101943"></a>

## ISkeletonTreeBuilder::Build

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 120 · prototype

```
void ISkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101944"></a>

## ISkeletonTreeBuilder::Filter

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 123 · prototype

```
void ISkeletonTreeBuilder::Filter(const FSkeletonTreeFilterArgs & InArgs,const TArray<TSharedPtr<class ISkeletonTreeItem>> & InItems,TArray<TSharedPtr<class ISkeletonTreeItem>> & OutFilteredItems)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101945"></a>

## ISkeletonTreeBuilder::FilterItem

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 126 · prototype

```
ESkeletonTreeFilterResult ISkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101946"></a>

## ISkeletonTreeBuilder::IsShowingBones

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 129 · prototype

```
bool ISkeletonTreeBuilder::IsShowingBones() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101947"></a>

## ISkeletonTreeBuilder::IsShowingSockets

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 132 · prototype

```
bool ISkeletonTreeBuilder::IsShowingSockets() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101948"></a>

## ISkeletonTreeBuilder::IsShowingAttachedAssets

Source/Editor/SkeletonEditor/Public/ISkeletonTreeBuilder.h, строка 135 · prototype

```
bool ISkeletonTreeBuilder::IsShowingAttachedAssets() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101949"></a>

## ISkeletonTreeItem::SKELETON_TREE_BASE_ITEM_TYPE

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 40 · function

```
ISkeletonTreeItem::SKELETON_TREE_BASE_ITEM_TYPE(ISkeletonTreeItem)
```

Границы Ctags · строки 40–46

```
45 Возвращает IsOfTypeByName(TType::GetTypeId())
```

<a id="sym-1101950"></a>

## ISkeletonTreeItem::~ISkeletonTreeItem

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 48 · prototype

```
ISkeletonTreeItem::~ISkeletonTreeItem()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1101951"></a>

## ISkeletonTreeItem::MakeTreeRowWidget

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 51 · prototype

```
TSharedRef<ITableRow> ISkeletonTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101952"></a>

## ISkeletonTreeItem::GenerateWidgetForNameColumn

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 54 · prototype

```
void ISkeletonTreeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101953"></a>

## ISkeletonTreeItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 57 · prototype

```
TSharedRef<SWidget> ISkeletonTreeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101954"></a>

## ISkeletonTreeItem::GenerateInlineEditWidget

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 60 · prototype

```
TSharedRef<SWidget> ISkeletonTreeItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101955"></a>

## ISkeletonTreeItem::HasInlineEditor

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 63 · prototype

```
bool ISkeletonTreeItem::HasInlineEditor() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101956"></a>

## ISkeletonTreeItem::ToggleInlineEditorExpansion

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 66 · prototype

```
void ISkeletonTreeItem::ToggleInlineEditorExpansion()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101957"></a>

## ISkeletonTreeItem::IsInlineEditorExpanded

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 69 · prototype

```
bool ISkeletonTreeItem::IsInlineEditorExpanded() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101958"></a>

## ISkeletonTreeItem::GetRowItemName

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 72 · prototype

```
FName ISkeletonTreeItem::GetRowItemName() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101959"></a>

## ISkeletonTreeItem::GetAttachName

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 75 · prototype

```
FName ISkeletonTreeItem::GetAttachName() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101960"></a>

## ISkeletonTreeItem::CanRenameItem

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 78 · prototype

```
bool ISkeletonTreeItem::CanRenameItem() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101961"></a>

## ISkeletonTreeItem::RequestRename

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 81 · prototype

```
void ISkeletonTreeItem::RequestRename()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101962"></a>

## ISkeletonTreeItem::OnItemDoubleClicked

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 84 · prototype

```
void ISkeletonTreeItem::OnItemDoubleClicked()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101963"></a>

## ISkeletonTreeItem::HandleDragEnter

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 87 · prototype

```
void ISkeletonTreeItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101964"></a>

## ISkeletonTreeItem::HandleDragLeave

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 90 · prototype

```
void ISkeletonTreeItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101965"></a>

## ISkeletonTreeItem::HandleDrop

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 93 · prototype

```
FReply ISkeletonTreeItem::HandleDrop(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101966"></a>

## ISkeletonTreeItem::GetParent

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 96 · prototype

```
TSharedPtr<ISkeletonTreeItem> ISkeletonTreeItem::GetParent() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101967"></a>

## ISkeletonTreeItem::SetParent

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 99 · prototype

```
void ISkeletonTreeItem::SetParent(TSharedPtr<ISkeletonTreeItem> InParent)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101968"></a>

## ISkeletonTreeItem::GetChildren

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 102 · prototype

```
TArray<TSharedPtr<ISkeletonTreeItem>> & ISkeletonTreeItem::GetChildren()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101969"></a>

## ISkeletonTreeItem::GetFilteredChildren

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 105 · prototype

```
TArray<TSharedPtr<ISkeletonTreeItem>> & ISkeletonTreeItem::GetFilteredChildren()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101970"></a>

## ISkeletonTreeItem::GetSkeletonTree

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 108 · prototype

```
TSharedRef<class ISkeletonTree> ISkeletonTreeItem::GetSkeletonTree() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101971"></a>

## ISkeletonTreeItem::GetEditableSkeleton

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 111 · prototype

```
TSharedRef<class IEditableSkeleton> ISkeletonTreeItem::GetEditableSkeleton() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101972"></a>

## ISkeletonTreeItem::GetFilterResult

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 114 · prototype

```
ESkeletonTreeFilterResult ISkeletonTreeItem::GetFilterResult() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101973"></a>

## ISkeletonTreeItem::SetFilterResult

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 117 · prototype

```
void ISkeletonTreeItem::SetFilterResult(ESkeletonTreeFilterResult InResult)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101974"></a>

## ISkeletonTreeItem::GetObject

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 120 · prototype

```
UObject * ISkeletonTreeItem::GetObject() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101975"></a>

## ISkeletonTreeItem::IsInitiallyExpanded

Source/Editor/SkeletonEditor/Public/ISkeletonTreeItem.h, строка 123 · prototype

```
bool ISkeletonTreeItem::IsInitiallyExpanded() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1101976"></a>

## FSkeletonTreeBuilderArgs::FSkeletonTreeBuilderArgs

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 19 · function

```
FSkeletonTreeBuilderArgs::FSkeletonTreeBuilderArgs(bool bInShowBones=true,bool bInShowSockets=true,bool bInShowAttachedAssets=true,bool bInShowVirtualBones=true)
```

AST · строки 19–24

```
20 Инициализирует — : bShowBones(bInShowBones) , bShowSockets(bInShowSockets) , bShowAttachedAssets(bInShowAttachedAssets) , bShowVirtualBones(bInShowVirtualBones)
24 Пустое тело функции.
```

<a id="sym-1101977"></a>

## FSkeletonTreeBuilder::FSkeletonTreeBuilder

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 64 · prototype

```
UE_API FSkeletonTreeBuilder::FSkeletonTreeBuilder(const FSkeletonTreeBuilderArgs & InBuilderArgs)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101686)

<a id="sym-1101978"></a>

## FSkeletonTreeBuilder::Initialize

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 67 · prototype

```
UE_API void FSkeletonTreeBuilder::Initialize(const TSharedRef<class ISkeletonTree> & InSkeletonTree,const TSharedPtr<class IPersonaPreviewScene> & InPreviewScene,FOnFilterSkeletonTreeItem InOnFilterSkeletonTreeItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101687)

Комментарий исходника

```
ISkeletonTreeBuilder interface
```

<a id="sym-1101979"></a>

## FSkeletonTreeBuilder::Build

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 68 · prototype

```
UE_API void FSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101688)

<a id="sym-1101980"></a>

## FSkeletonTreeBuilder::Filter

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 69 · prototype

```
UE_API void FSkeletonTreeBuilder::Filter(const FSkeletonTreeFilterArgs & InArgs,const TArray<TSharedPtr<class ISkeletonTreeItem>> & InItems,TArray<TSharedPtr<class ISkeletonTreeItem>> & OutFilteredItems)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101689)

<a id="sym-1101981"></a>

## FSkeletonTreeBuilder::FilterItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 70 · prototype

```
UE_API ESkeletonTreeFilterResult FSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101691)

<a id="sym-1101982"></a>

## FSkeletonTreeBuilder::IsShowingBones

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 71 · prototype

```
UE_API bool FSkeletonTreeBuilder::IsShowingBones() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101692)

<a id="sym-1101983"></a>

## FSkeletonTreeBuilder::IsShowingSockets

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 72 · prototype

```
UE_API bool FSkeletonTreeBuilder::IsShowingSockets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101693)

<a id="sym-1101984"></a>

## FSkeletonTreeBuilder::IsShowingAttachedAssets

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 73 · prototype

```
UE_API bool FSkeletonTreeBuilder::IsShowingAttachedAssets() const
```

[Разбор связанной реализации](symbols-1102.md#sym-1101694)

<a id="sym-1101985"></a>

## FSkeletonTreeBuilder::AddBones

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 77 · prototype

```
UE_API void FSkeletonTreeBuilder::AddBones(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101695)

Комментарий исходника

```
Add Bones
```

<a id="sym-1101986"></a>

## FSkeletonTreeBuilder::AddSockets

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 80 · prototype

```
UE_API void FSkeletonTreeBuilder::AddSockets(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101698)

Комментарий исходника

```
Add Sockets
```

<a id="sym-1101987"></a>

## FSkeletonTreeBuilder::AddAttachedAssets

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 82 · prototype

```
UE_API void FSkeletonTreeBuilder::AddAttachedAssets(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101699)

<a id="sym-1101988"></a>

## FSkeletonTreeBuilder::AddSocketsFromData

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 84 · prototype

```
UE_API void FSkeletonTreeBuilder::AddSocketsFromData(const TArray<USkeletalMeshSocket * > & SocketArray,ESocketParentType ParentType,FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101700)

<a id="sym-1101989"></a>

## FSkeletonTreeBuilder::AddAttachedAssetContainer

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 86 · prototype

```
UE_API void FSkeletonTreeBuilder::AddAttachedAssetContainer(const FPreviewAssetAttachContainer & AttachedObjects,FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101701)

<a id="sym-1101990"></a>

## FSkeletonTreeBuilder::AddVirtualBones

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 88 · prototype

```
UE_API void FSkeletonTreeBuilder::AddVirtualBones(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101702)

<a id="sym-1101991"></a>

## FSkeletonTreeBuilder::CreateBoneTreeItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 91 · prototype

```
UE_API TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateBoneTreeItem(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101703)

Комментарий исходника

```
Create an item for a bone
```

<a id="sym-1101992"></a>

## FSkeletonTreeBuilder::CreateSocketTreeItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 94 · prototype

```
UE_API TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateSocketTreeItem(USkeletalMeshSocket * InSocket,ESocketParentType ParentType,bool bIsCustomized)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101704)

Комментарий исходника

```
Create an item for a socket
```

<a id="sym-1101993"></a>

## FSkeletonTreeBuilder::CreateAttachedAssetTreeItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 97 · prototype

```
UE_API TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateAttachedAssetTreeItem(UObject * InAsset,const FName & InAttachedTo)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101705)

Комментарий исходника

```
Create an item for an attached asset
```

<a id="sym-1101994"></a>

## FSkeletonTreeBuilder::CreateVirtualBoneTreeItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 100 · prototype

```
UE_API TSharedRef<class ISkeletonTreeItem> FSkeletonTreeBuilder::CreateVirtualBoneTreeItem(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101706)

Комментарий исходника

```
Create an item for a virtual bone
```

<a id="sym-1101995"></a>

## FSkeletonTreeBuilder::FilterRecursive

Source/Editor/SkeletonEditor/Public/SkeletonTreeBuilder.h, строка 103 · prototype

```
UE_API ESkeletonTreeFilterResult FSkeletonTreeBuilder::FilterRecursive(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<ISkeletonTreeItem> & InItem,TArray<TSharedPtr<ISkeletonTreeItem>> & OutFilteredItems)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101690)

Комментарий исходника

```
Helper function for filtering
```

<a id="sym-1101996"></a>

## FSkeletonTreeItem::FSkeletonTreeItem

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 38 · function

```
FSkeletonTreeItem::FSkeletonTreeItem(const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 38–41

```
39 Инициализирует — : SkeletonTreePtr(InSkeletonTree) , FilterResult(ESkeletonTreeFilterResult::Shown)
41 Пустое тело функции.
```

<a id="sym-1101997"></a>

## FSkeletonTreeItem::MakeTreeRowWidget

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 44 · prototype

```
UE_API TSharedRef<ITableRow> FSkeletonTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

[Разбор связанной реализации](symbols-1102.md#sym-1101710)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1101998"></a>

## FSkeletonTreeItem::GenerateWidgetForDataColumn

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 45 · function

```
TSharedRef<SWidget> FSkeletonTreeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 45–45

```
45 Возвращает SNullWidget::NullWidget
```

<a id="sym-1101999"></a>

## FSkeletonTreeItem::GenerateInlineEditWidget

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 46 · function

```
TSharedRef<SWidget> FSkeletonTreeItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 46–46

```
46 Возвращает SNullWidget::NullWidget
```

<a id="sym-1102000"></a>

## FSkeletonTreeItem::HasInlineEditor

Source/Editor/SkeletonEditor/Public/SkeletonTreeItem.h, строка 47 · function

```
bool FSkeletonTreeItem::HasInlineEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

