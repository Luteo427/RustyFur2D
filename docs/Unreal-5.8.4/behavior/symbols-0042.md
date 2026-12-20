# Записи 41001–42000

[По модулям](README.md) · [Предыдущий том](symbols-0041.md) · [Следующий том](symbols-0043.md)

<a id="sym-41001"></a>

## FRigFloatArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 270 · function

```
bool FRigFloatArrayMetadata::SetValue(const TArray<float> & InValue)
```

AST · строки 270–270

```
270 Возвращает SetValueData(&InValue, sizeof(TArray<float>))
```

<a id="sym-41002"></a>

## FRigFloatArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 272 · function

```
bool FRigFloatArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 272–275

```
274 Возвращает InMetadata->GetType() == ERigMetadataType::FloatArray
```

<a id="sym-41003"></a>

## FRigInt32Metadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 289 · function

```
FRigInt32Metadata::DECLARE_RIG_METADATA_METHODS(FRigInt32Metadata)
```

Границы Ctags · строки 289–295

```
293 Вызывает Super::Serialize(Ar)
294 Операция — Ar << Value
```

<a id="sym-41004"></a>

## FRigInt32Metadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 296 · function

```
const int32 & FRigInt32Metadata::GetValue() const
```

Границы Ctags · строки 296–296

```
296 Возвращает Value
```

<a id="sym-41005"></a>

## FRigInt32Metadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 297 · function

```
int32 & FRigInt32Metadata::GetValue()
```

Границы Ctags · строки 297–297

```
297 Возвращает Value
```

<a id="sym-41006"></a>

## FRigInt32Metadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 298 · function

```
bool FRigInt32Metadata::SetValue(const int32 & InValue)
```

AST · строки 298–298

```
298 Возвращает SetValueData(&InValue, sizeof(int32))
```

<a id="sym-41007"></a>

## FRigInt32Metadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 300 · function

```
bool FRigInt32Metadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 300–303

```
302 Возвращает InMetadata->GetType() == ERigMetadataType::Int32
```

<a id="sym-41008"></a>

## FRigInt32ArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 317 · function

```
FRigInt32ArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigInt32ArrayMetadata)
```

Границы Ctags · строки 317–323

```
321 Вызывает Super::Serialize(Ar)
322 Операция — Ar << Value
```

<a id="sym-41009"></a>

## FRigInt32ArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 324 · function

```
const TArray<int32> & FRigInt32ArrayMetadata::GetValue() const
```

Границы Ctags · строки 324–324

```
324 Возвращает Value
```

<a id="sym-41010"></a>

## FRigInt32ArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 325 · function

```
TArray<int32> & FRigInt32ArrayMetadata::GetValue()
```

Границы Ctags · строки 325–325

```
325 Возвращает Value
```

<a id="sym-41011"></a>

## FRigInt32ArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 326 · function

```
bool FRigInt32ArrayMetadata::SetValue(const TArray<int32> & InValue)
```

AST · строки 326–326

```
326 Возвращает SetValueData(&InValue, sizeof(TArray<int32>))
```

<a id="sym-41012"></a>

## FRigInt32ArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 328 · function

```
bool FRigInt32ArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 328–331

```
330 Возвращает InMetadata->GetType() == ERigMetadataType::Int32Array
```

<a id="sym-41013"></a>

## FRigNameMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 345 · function

```
FRigNameMetadata::DECLARE_RIG_METADATA_METHODS(FRigNameMetadata)
```

Границы Ctags · строки 345–351

```
349 Вызывает Super::Serialize(Ar)
350 Операция — Ar << Value
```

<a id="sym-41014"></a>

## FRigNameMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 352 · function

```
const FName & FRigNameMetadata::GetValue() const
```

Границы Ctags · строки 352–352

```
352 Возвращает Value
```

<a id="sym-41015"></a>

## FRigNameMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 353 · function

```
FName & FRigNameMetadata::GetValue()
```

Границы Ctags · строки 353–353

```
353 Возвращает Value
```

<a id="sym-41016"></a>

## FRigNameMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 354 · function

```
bool FRigNameMetadata::SetValue(const FName & InValue)
```

AST · строки 354–354

```
354 Возвращает SetValueData(&InValue, sizeof(FName))
```

<a id="sym-41017"></a>

## FRigNameMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 356 · function

```
bool FRigNameMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 356–359

```
358 Возвращает InMetadata->GetType() == ERigMetadataType::Name
```

<a id="sym-41018"></a>

## FRigNameArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 373 · function

```
FRigNameArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigNameArrayMetadata)
```

Границы Ctags · строки 373–379

```
377 Вызывает Super::Serialize(Ar)
378 Операция — Ar << Value
```

<a id="sym-41019"></a>

## FRigNameArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 380 · function

```
const TArray<FName> & FRigNameArrayMetadata::GetValue() const
```

Границы Ctags · строки 380–380

```
380 Возвращает Value
```

<a id="sym-41020"></a>

## FRigNameArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 381 · function

```
TArray<FName> & FRigNameArrayMetadata::GetValue()
```

Границы Ctags · строки 381–381

```
381 Возвращает Value
```

<a id="sym-41021"></a>

## FRigNameArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 382 · function

```
bool FRigNameArrayMetadata::SetValue(const TArray<FName> & InValue)
```

AST · строки 382–382

```
382 Возвращает SetValueData(&InValue, sizeof(TArray<FName>))
```

<a id="sym-41022"></a>

## FRigNameArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 384 · function

```
bool FRigNameArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 384–387

```
386 Возвращает InMetadata->GetType() == ERigMetadataType::NameArray
```

<a id="sym-41023"></a>

## FRigVectorMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 401 · function

```
FRigVectorMetadata::DECLARE_RIG_METADATA_METHODS(FRigVectorMetadata)
```

Границы Ctags · строки 401–407

```
405 Вызывает Super::Serialize(Ar)
406 Операция — Ar << Value
```

<a id="sym-41024"></a>

## FRigVectorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 408 · function

```
const FVector & FRigVectorMetadata::GetValue() const
```

Границы Ctags · строки 408–408

```
408 Возвращает Value
```

<a id="sym-41025"></a>

## FRigVectorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 409 · function

```
FVector & FRigVectorMetadata::GetValue()
```

Границы Ctags · строки 409–409

```
409 Возвращает Value
```

<a id="sym-41026"></a>

## FRigVectorMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 410 · function

```
bool FRigVectorMetadata::SetValue(const FVector & InValue)
```

AST · строки 410–410

```
410 Возвращает SetValueData(&InValue, sizeof(FVector))
```

<a id="sym-41027"></a>

## FRigVectorMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 412 · function

```
bool FRigVectorMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 412–415

```
414 Возвращает InMetadata->GetType() == ERigMetadataType::Vector
```

<a id="sym-41028"></a>

## FRigVectorArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 429 · function

```
FRigVectorArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigVectorArrayMetadata)
```

Границы Ctags · строки 429–435

```
433 Вызывает Super::Serialize(Ar)
434 Операция — Ar << Value
```

<a id="sym-41029"></a>

## FRigVectorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 436 · function

```
const TArray<FVector> & FRigVectorArrayMetadata::GetValue() const
```

Границы Ctags · строки 436–436

```
436 Возвращает Value
```

<a id="sym-41030"></a>

## FRigVectorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 437 · function

```
TArray<FVector> & FRigVectorArrayMetadata::GetValue()
```

Границы Ctags · строки 437–437

```
437 Возвращает Value
```

<a id="sym-41031"></a>

## FRigVectorArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 438 · function

```
bool FRigVectorArrayMetadata::SetValue(const TArray<FVector> & InValue)
```

AST · строки 438–438

```
438 Возвращает SetValueData(&InValue, sizeof(TArray<FVector>))
```

<a id="sym-41032"></a>

## FRigVectorArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 440 · function

```
bool FRigVectorArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 440–443

```
442 Возвращает InMetadata->GetType() == ERigMetadataType::VectorArray
```

<a id="sym-41033"></a>

## FRigRotatorMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 457 · function

```
FRigRotatorMetadata::DECLARE_RIG_METADATA_METHODS(FRigRotatorMetadata)
```

Границы Ctags · строки 457–463

```
461 Вызывает Super::Serialize(Ar)
462 Операция — Ar << Value
```

<a id="sym-41034"></a>

## FRigRotatorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 464 · function

```
const FRotator & FRigRotatorMetadata::GetValue() const
```

Границы Ctags · строки 464–464

```
464 Возвращает Value
```

<a id="sym-41035"></a>

## FRigRotatorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 465 · function

```
FRotator & FRigRotatorMetadata::GetValue()
```

Границы Ctags · строки 465–465

```
465 Возвращает Value
```

<a id="sym-41036"></a>

## FRigRotatorMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 466 · function

```
bool FRigRotatorMetadata::SetValue(const FRotator & InValue)
```

AST · строки 466–466

```
466 Возвращает SetValueData(&InValue, sizeof(FRotator))
```

<a id="sym-41037"></a>

## FRigRotatorMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 468 · function

```
bool FRigRotatorMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 468–471

```
470 Возвращает InMetadata->GetType() == ERigMetadataType::Rotator
```

<a id="sym-41038"></a>

## FRigRotatorArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 485 · function

```
FRigRotatorArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigRotatorArrayMetadata)
```

Границы Ctags · строки 485–491

```
489 Вызывает Super::Serialize(Ar)
490 Операция — Ar << Value
```

<a id="sym-41039"></a>

## FRigRotatorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 492 · function

```
const TArray<FRotator> & FRigRotatorArrayMetadata::GetValue() const
```

Границы Ctags · строки 492–492

```
492 Возвращает Value
```

<a id="sym-41040"></a>

## FRigRotatorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 493 · function

```
TArray<FRotator> & FRigRotatorArrayMetadata::GetValue()
```

Границы Ctags · строки 493–493

```
493 Возвращает Value
```

<a id="sym-41041"></a>

## FRigRotatorArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 494 · function

```
bool FRigRotatorArrayMetadata::SetValue(const TArray<FRotator> & InValue)
```

AST · строки 494–494

```
494 Возвращает SetValueData(&InValue, sizeof(TArray<FRotator>))
```

<a id="sym-41042"></a>

## FRigRotatorArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 496 · function

```
bool FRigRotatorArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 496–499

```
498 Возвращает InMetadata->GetType() == ERigMetadataType::RotatorArray
```

<a id="sym-41043"></a>

## FRigQuatMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 513 · function

```
FRigQuatMetadata::DECLARE_RIG_METADATA_METHODS(FRigQuatMetadata)
```

Границы Ctags · строки 513–519

```
517 Вызывает Super::Serialize(Ar)
518 Операция — Ar << Value
```

<a id="sym-41044"></a>

## FRigQuatMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 520 · function

```
const FQuat & FRigQuatMetadata::GetValue() const
```

Границы Ctags · строки 520–520

```
520 Возвращает Value
```

<a id="sym-41045"></a>

## FRigQuatMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 521 · function

```
FQuat & FRigQuatMetadata::GetValue()
```

Границы Ctags · строки 521–521

```
521 Возвращает Value
```

<a id="sym-41046"></a>

## FRigQuatMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 522 · function

```
bool FRigQuatMetadata::SetValue(const FQuat & InValue)
```

AST · строки 522–522

```
522 Возвращает SetValueData(&InValue, sizeof(FQuat))
```

<a id="sym-41047"></a>

## FRigQuatMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 524 · function

```
bool FRigQuatMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 524–527

```
526 Возвращает InMetadata->GetType() == ERigMetadataType::Quat
```

<a id="sym-41048"></a>

## FRigQuatArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 541 · function

```
FRigQuatArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigQuatArrayMetadata)
```

Границы Ctags · строки 541–547

```
545 Вызывает Super::Serialize(Ar)
546 Операция — Ar << Value
```

<a id="sym-41049"></a>

## FRigQuatArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 548 · function

```
const TArray<FQuat> & FRigQuatArrayMetadata::GetValue() const
```

Границы Ctags · строки 548–548

```
548 Возвращает Value
```

<a id="sym-41050"></a>

## FRigQuatArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 549 · function

```
TArray<FQuat> & FRigQuatArrayMetadata::GetValue()
```

Границы Ctags · строки 549–549

```
549 Возвращает Value
```

<a id="sym-41051"></a>

## FRigQuatArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 550 · function

```
bool FRigQuatArrayMetadata::SetValue(const TArray<FQuat> & InValue)
```

AST · строки 550–550

```
550 Возвращает SetValueData(&InValue, sizeof(TArray<FQuat>))
```

<a id="sym-41052"></a>

## FRigQuatArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 552 · function

```
bool FRigQuatArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 552–555

```
554 Возвращает InMetadata->GetType() == ERigMetadataType::QuatArray
```

<a id="sym-41053"></a>

## FRigTransformMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 569 · function

```
FRigTransformMetadata::DECLARE_RIG_METADATA_METHODS(FRigTransformMetadata)
```

Границы Ctags · строки 569–575

```
573 Вызывает Super::Serialize(Ar)
574 Операция — Ar << Value
```

<a id="sym-41054"></a>

## FRigTransformMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 576 · function

```
const FTransform & FRigTransformMetadata::GetValue() const
```

Границы Ctags · строки 576–576

```
576 Возвращает Value
```

<a id="sym-41055"></a>

## FRigTransformMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 577 · function

```
FTransform & FRigTransformMetadata::GetValue()
```

Границы Ctags · строки 577–577

```
577 Возвращает Value
```

<a id="sym-41056"></a>

## FRigTransformMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 578 · function

```
bool FRigTransformMetadata::SetValue(const FTransform & InValue)
```

AST · строки 578–578

```
578 Возвращает SetValueData(&InValue, sizeof(FTransform))
```

<a id="sym-41057"></a>

## FRigTransformMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 580 · function

```
bool FRigTransformMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 580–583

```
582 Возвращает InMetadata->GetType() == ERigMetadataType::Transform
```

<a id="sym-41058"></a>

## FRigTransformArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 597 · function

```
FRigTransformArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigTransformArrayMetadata)
```

Границы Ctags · строки 597–603

```
601 Вызывает Super::Serialize(Ar)
602 Операция — Ar << Value
```

<a id="sym-41059"></a>

## FRigTransformArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 604 · function

```
const TArray<FTransform> & FRigTransformArrayMetadata::GetValue() const
```

Границы Ctags · строки 604–604

```
604 Возвращает Value
```

<a id="sym-41060"></a>

## FRigTransformArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 605 · function

```
TArray<FTransform> & FRigTransformArrayMetadata::GetValue()
```

Границы Ctags · строки 605–605

```
605 Возвращает Value
```

<a id="sym-41061"></a>

## FRigTransformArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 606 · function

```
bool FRigTransformArrayMetadata::SetValue(const TArray<FTransform> & InValue)
```

AST · строки 606–606

```
606 Возвращает SetValueData(&InValue, sizeof(TArray<FTransform>))
```

<a id="sym-41062"></a>

## FRigTransformArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 608 · function

```
bool FRigTransformArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 608–611

```
610 Возвращает InMetadata->GetType() == ERigMetadataType::TransformArray
```

<a id="sym-41063"></a>

## FRigLinearColorMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 625 · function

```
FRigLinearColorMetadata::DECLARE_RIG_METADATA_METHODS(FRigLinearColorMetadata)
```

Границы Ctags · строки 625–631

```
629 Вызывает Super::Serialize(Ar)
630 Операция — Ar << Value
```

<a id="sym-41064"></a>

## FRigLinearColorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 632 · function

```
const FLinearColor & FRigLinearColorMetadata::GetValue() const
```

Границы Ctags · строки 632–632

```
632 Возвращает Value
```

<a id="sym-41065"></a>

## FRigLinearColorMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 633 · function

```
FLinearColor & FRigLinearColorMetadata::GetValue()
```

Границы Ctags · строки 633–633

```
633 Возвращает Value
```

<a id="sym-41066"></a>

## FRigLinearColorMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 634 · function

```
bool FRigLinearColorMetadata::SetValue(const FLinearColor & InValue)
```

AST · строки 634–634

```
634 Возвращает SetValueData(&InValue, sizeof(FLinearColor))
```

<a id="sym-41067"></a>

## FRigLinearColorMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 636 · function

```
bool FRigLinearColorMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 636–639

```
638 Возвращает InMetadata->GetType() == ERigMetadataType::LinearColor
```

<a id="sym-41068"></a>

## FRigLinearColorArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 653 · function

```
FRigLinearColorArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigLinearColorArrayMetadata)
```

Границы Ctags · строки 653–659

```
657 Вызывает Super::Serialize(Ar)
658 Операция — Ar << Value
```

<a id="sym-41069"></a>

## FRigLinearColorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 660 · function

```
const TArray<FLinearColor> & FRigLinearColorArrayMetadata::GetValue() const
```

Границы Ctags · строки 660–660

```
660 Возвращает Value
```

<a id="sym-41070"></a>

## FRigLinearColorArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 661 · function

```
TArray<FLinearColor> & FRigLinearColorArrayMetadata::GetValue()
```

Границы Ctags · строки 661–661

```
661 Возвращает Value
```

<a id="sym-41071"></a>

## FRigLinearColorArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 662 · function

```
bool FRigLinearColorArrayMetadata::SetValue(const TArray<FLinearColor> & InValue)
```

AST · строки 662–662

```
662 Возвращает SetValueData(&InValue, sizeof(TArray<FLinearColor>))
```

<a id="sym-41072"></a>

## FRigLinearColorArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 664 · function

```
bool FRigLinearColorArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 664–667

```
666 Возвращает InMetadata->GetType() == ERigMetadataType::LinearColorArray
```

<a id="sym-41073"></a>

## FRigElementKeyMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 680 · function

```
FRigElementKeyMetadata::DECLARE_RIG_METADATA_METHODS(FRigElementKeyMetadata)
```

Границы Ctags · строки 680–686

```
684 Вызывает Super::Serialize(Ar)
685 Операция — Ar << Value
```

<a id="sym-41074"></a>

## FRigElementKeyMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 687 · function

```
const FRigElementKey & FRigElementKeyMetadata::GetValue() const
```

Границы Ctags · строки 687–687

```
687 Возвращает Value
```

<a id="sym-41075"></a>

## FRigElementKeyMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 688 · function

```
FRigElementKey & FRigElementKeyMetadata::GetValue()
```

Границы Ctags · строки 688–688

```
688 Возвращает Value
```

<a id="sym-41076"></a>

## FRigElementKeyMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 689 · function

```
bool FRigElementKeyMetadata::SetValue(const FRigElementKey & InValue)
```

AST · строки 689–689

```
689 Возвращает SetValueData(&InValue, sizeof(FRigElementKey))
```

<a id="sym-41077"></a>

## FRigElementKeyMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 691 · function

```
bool FRigElementKeyMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 691–694

```
693 Возвращает InMetadata->GetType() == ERigMetadataType::RigElementKey
```

<a id="sym-41078"></a>

## FRigElementKeyArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 708 · function

```
FRigElementKeyArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigElementKeyArrayMetadata)
```

Границы Ctags · строки 708–714

```
712 Вызывает Super::Serialize(Ar)
713 Операция — Ar << Value
```

<a id="sym-41079"></a>

## FRigElementKeyArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 715 · function

```
const TArray<FRigElementKey> & FRigElementKeyArrayMetadata::GetValue() const
```

Границы Ctags · строки 715–715

```
715 Возвращает Value
```

<a id="sym-41080"></a>

## FRigElementKeyArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 716 · function

```
TArray<FRigElementKey> & FRigElementKeyArrayMetadata::GetValue()
```

Границы Ctags · строки 716–716

```
716 Возвращает Value
```

<a id="sym-41081"></a>

## FRigElementKeyArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 717 · function

```
bool FRigElementKeyArrayMetadata::SetValue(const TArray<FRigElementKey> & InValue)
```

AST · строки 717–717

```
717 Возвращает SetValueData(&InValue, sizeof(TArray<FRigElementKey>))
```

<a id="sym-41082"></a>

## FRigElementKeyArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 719 · function

```
bool FRigElementKeyArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 719–722

```
721 Возвращает InMetadata->GetType() == ERigMetadataType::RigElementKeyArray
```

<a id="sym-41083"></a>

## FRigPoseElement::FRigPoseElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 19 · prototype

```
UE_API FRigPoseElement::FRigPoseElement()
```

[Разбор связанной реализации](symbols-0037.md#sym-36422)

<a id="sym-41084"></a>

## FRigPose::FRigPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 47 · function

```
FRigPose::FRigPose()
```

AST · строки 47–52

```
48 Инициализирует — : HierarchyTopologyVersion(INDEX_NONE) , PoseHash(INDEX_NONE) , CachedPoseHash(INDEX_NONE)
51 Пустое тело функции.
```

<a id="sym-41085"></a>

## FRigPose::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 54 · function

```
void FRigPose::Reset()
```

Передаёт управление Elements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает Elements.Reset()
```

<a id="sym-41086"></a>

## FRigPose::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 56 · function

```
int32 FRigPose::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Elements.Num()
```

<a id="sym-41087"></a>

## FRigPose::IsValidIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 57 · function

```
bool FRigPose::IsValidIndex(int32 InIndex) const
```

Возвращает результат Elements.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Elements.IsValidIndex(InIndex)
```

<a id="sym-41088"></a>

## FRigPose::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 59 · function

```
int32 FRigPose::GetIndex(const FRigElementKey & InKey) const
```

AST · строки 59–83

```
61 Если (CachedPoseHash != PoseHash)
63   Вызывает KeyToIndex.Reset()
64   Записывает в CachedPoseHash значение PoseHash
67 Если (const int32* IndexPtr = KeyToIndex.Find(InKey))
69   Возвращает *IndexPtr
72 Цикл — for(int32 Index=0;Index<Elements.Num();Index++)
74   Объявляет — const FRigElementKey& Key = Elements[Index].Index.GetKey();
76   Вызывает KeyToIndex.Add(Key, Index)
77   Если (Key == InKey)
79     Возвращает Index
82 Возвращает INDEX_NONE
```

<a id="sym-41089"></a>

## FRigPose::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 85 · function

```
bool FRigPose::Contains(const FRigElementKey & InKey) const
```

AST · строки 85–88

```
87 Возвращает GetIndex(InKey) != INDEX_NONE
```

<a id="sym-41090"></a>

## FRigPose::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 90 · function

```
const FRigPoseElement & FRigPose::operator [](int32 InIndex) const
```

Возвращает результат индексирования Elements значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 90–90

```
90 Возвращает Elements[InIndex]
```

<a id="sym-41091"></a>

## FRigPose::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 91 · function

```
FRigPoseElement & FRigPose::operator [](int32 InIndex)
```

Возвращает результат индексирования Elements значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 91–91

```
91 Возвращает Elements[InIndex]
```

<a id="sym-41092"></a>

## FRigPose::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 92 · function

```
TArray<FRigPoseElement>::RangedForIteratorType FRigPose::begin()
```

Возвращает результат Elements.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает Elements.begin()
```

<a id="sym-41093"></a>

## FRigPose::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 93 · function

```
TArray<FRigPoseElement>::RangedForConstIteratorType FRigPose::begin() const
```

Возвращает результат Elements.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает Elements.begin()
```

<a id="sym-41094"></a>

## FRigPose::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 94 · function

```
TArray<FRigPoseElement>::RangedForIteratorType FRigPose::end()
```

Возвращает результат Elements.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает Elements.end()
```

<a id="sym-41095"></a>

## FRigPose::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPose.h, строка 95 · function

```
TArray<FRigPoseElement>::RangedForConstIteratorType FRigPose::end() const
```

Возвращает результат Elements.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Elements.end()
```

<a id="sym-41096"></a>

## FRigHierarchyPoseAdapter::~FRigHierarchyPoseAdapter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 16 · prototype

```
FRigHierarchyPoseAdapter::~FRigHierarchyPoseAdapter()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41097"></a>

## FRigHierarchyPoseAdapter::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 20 · prototype

```
UE_API URigHierarchy * FRigHierarchyPoseAdapter::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36423)

<a id="sym-41098"></a>

## FRigHierarchyPoseAdapter::PostLinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 22 · prototype

```
UE_API void FRigHierarchyPoseAdapter::PostLinked(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36424)

<a id="sym-41099"></a>

## FRigHierarchyPoseAdapter::PreUnlinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 23 · prototype

```
UE_API void FRigHierarchyPoseAdapter::PreUnlinked(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36425)

<a id="sym-41100"></a>

## FRigHierarchyPoseAdapter::PostUnlinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 24 · prototype

```
UE_API void FRigHierarchyPoseAdapter::PostUnlinked(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36426)

<a id="sym-41101"></a>

## FRigHierarchyPoseAdapter::IsLinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 25 · function

```
bool FRigHierarchyPoseAdapter::IsLinked() const
```

AST · строки 25–25

```
25 Возвращает bLinked
```

<a id="sym-41102"></a>

## FRigHierarchyPoseAdapter::IsLinkedTo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 26 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::IsLinkedTo(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36427)

<a id="sym-41103"></a>

## FRigHierarchyPoseAdapter::IsUpdateToDate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 27 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::IsUpdateToDate(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36428)

<a id="sym-41104"></a>

## FRigHierarchyPoseAdapter::GetElementTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 29 · prototype

```
UE_API TTuple<FRigComputedTransform *,FRigTransformDirtyState * > FRigHierarchyPoseAdapter::GetElementTransformStorage(const FRigElementKeyAndIndex & InKeyAndIndex,ERigTransformType::Type InTransformType,ERigTransformStorageType::Type InStorageType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36429)

<a id="sym-41105"></a>

## FRigHierarchyPoseAdapter::RelinkTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 31 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RelinkTransformStorage(const FRigElementKeyAndIndex & InKeyAndIndex,ERigTransformType::Type InTransformType,ERigTransformStorageType::Type InStorageType,FTransform * InTransformStorage,bool * InDirtyFlagStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36430)

<a id="sym-41106"></a>

## FRigHierarchyPoseAdapter::RestoreTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 32 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RestoreTransformStorage(const FRigElementKeyAndIndex & InKeyAndIndex,ERigTransformType::Type InTransformType,ERigTransformStorageType::Type InStorageType,bool bUpdateElementStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36431)

<a id="sym-41107"></a>

## FRigHierarchyPoseAdapter::RelinkTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 33 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RelinkTransformStorage(const TArrayView<TTuple<FRigElementKeyAndIndex,ERigTransformType::Type,ERigTransformStorageType::Type,FTransform *,bool * >> & InData)
```

[Разбор связанной реализации](symbols-0037.md#sym-36432)

<a id="sym-41108"></a>

## FRigHierarchyPoseAdapter::RestoreTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 34 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RestoreTransformStorage(const TArrayView<TTuple<FRigElementKeyAndIndex,ERigTransformType::Type,ERigTransformStorageType::Type>> & InData,bool bUpdateElementStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36433)

<a id="sym-41109"></a>

## FRigHierarchyPoseAdapter::RelinkCurveStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 36 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RelinkCurveStorage(const FRigElementKeyAndIndex & InKeyAndIndex,float * InCurveStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36434)

<a id="sym-41110"></a>

## FRigHierarchyPoseAdapter::RestoreCurveStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 37 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RestoreCurveStorage(const FRigElementKeyAndIndex & InKeyAndIndex,bool bUpdateElementStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36435)

<a id="sym-41111"></a>

## FRigHierarchyPoseAdapter::RelinkCurveStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 38 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RelinkCurveStorage(const TArrayView<TTuple<FRigElementKeyAndIndex,float * >> & InData)
```

[Разбор связанной реализации](symbols-0037.md#sym-36436)

<a id="sym-41112"></a>

## FRigHierarchyPoseAdapter::RestoreCurveStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 39 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::RestoreCurveStorage(const TArrayView<FRigElementKeyAndIndex> & InData,bool bUpdateElementStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36437)

<a id="sym-41113"></a>

## FRigHierarchyPoseAdapter::SortHierarchyStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 41 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::SortHierarchyStorage()
```

[Разбор связанной реализации](symbols-0037.md#sym-36438)

<a id="sym-41114"></a>

## FRigHierarchyPoseAdapter::ShrinkHierarchyStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 42 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::ShrinkHierarchyStorage()
```

[Разбор связанной реализации](symbols-0037.md#sym-36439)

<a id="sym-41115"></a>

## FRigHierarchyPoseAdapter::UpdateHierarchyStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyPoseAdapter.h, строка 43 · prototype

```
UE_API bool FRigHierarchyPoseAdapter::UpdateHierarchyStorage()
```

[Разбор связанной реализации](symbols-0037.md#sym-36440)

<a id="sym-41116"></a>

## FRigInfluenceEntry::FRigInfluenceEntry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 16 · function

```
FRigInfluenceEntry::FRigInfluenceEntry()
```

AST · строки 16–20

```
17 Инициализирует — : Source() , AffectedList()
19 Пустое тело функции.
```

<a id="sym-41117"></a>

## FRigInfluenceEntry::GetSource

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 22 · function

```
const FRigElementKey & FRigInfluenceEntry::GetSource() const
```

Границы Ctags · строки 22–22

```
22 Возвращает Source
```

<a id="sym-41118"></a>

## FRigInfluenceEntry::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 24 · function

```
int32 FRigInfluenceEntry::Num() const
```

Возвращает результат AffectedList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает AffectedList.Num()
```

<a id="sym-41119"></a>

## FRigInfluenceEntry::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 25 · function

```
const FRigElementKey & FRigInfluenceEntry::operator [](int32 InIndex) const
```

Возвращает результат индексирования AffectedList значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AffectedList.

Границы Ctags · строки 25–25

```
25 Возвращает AffectedList[InIndex]
```

<a id="sym-41120"></a>

## FRigInfluenceEntry::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 26 · function

```
FRigElementKey & FRigInfluenceEntry::operator [](int32 InIndex)
```

Возвращает результат индексирования AffectedList значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AffectedList.

Границы Ctags · строки 26–26

```
26 Возвращает AffectedList[InIndex]
```

<a id="sym-41121"></a>

## FRigInfluenceEntry::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 28 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigInfluenceEntry::begin()
```

Возвращает результат AffectedList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает AffectedList.begin()
```

<a id="sym-41122"></a>

## FRigInfluenceEntry::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 29 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigInfluenceEntry::begin() const
```

Возвращает результат AffectedList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает AffectedList.begin()
```

<a id="sym-41123"></a>

## FRigInfluenceEntry::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 30 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigInfluenceEntry::end()
```

Возвращает результат AffectedList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает AffectedList.end()
```

<a id="sym-41124"></a>

## FRigInfluenceEntry::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 31 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigInfluenceEntry::end() const
```

Возвращает результат AffectedList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает AffectedList.end()
```

<a id="sym-41125"></a>

## FRigInfluenceEntry::AddUnique

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 33 · function

```
int32 FRigInfluenceEntry::AddUnique(const FRigElementKey & InKey)
```

Возвращает результат AffectedList.AddUnique с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает AffectedList.AddUnique(InKey)
```

<a id="sym-41126"></a>

## FRigInfluenceEntry::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 38 · function

```
void FRigInfluenceEntry::Remove(const FRigElementKey & InKey)
```

Передаёт управление AffectedList.Remove с аргументами InKey. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает AffectedList.Remove(InKey)
```

<a id="sym-41127"></a>

## FRigInfluenceEntry::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 43 · function

```
bool FRigInfluenceEntry::Contains(const FRigElementKey & InKey) const
```

Возвращает результат AffectedList.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает AffectedList.Contains(InKey)
```

<a id="sym-41128"></a>

## FRigInfluenceEntry::Merge

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 48 · function

```
bool FRigInfluenceEntry::Merge(const FRigInfluenceEntry & Other)
```

AST · строки 48–61

```
50 Если (Other.Source != Source)
52   Возвращает false
55 Перебор — for(const FRigElementKey& OtherAffected : Other)
57   Вызывает AddUnique(OtherAffected)
60 Возвращает true
```

<a id="sym-41129"></a>

## FRigInfluenceEntry::OnKeyRemoved

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 63 · prototype

```
void FRigInfluenceEntry::OnKeyRemoved(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36441)

<a id="sym-41130"></a>

## FRigInfluenceEntry::OnKeyRenamed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 65 · prototype

```
void FRigInfluenceEntry::OnKeyRenamed(const FRigElementKey & InOldKey,const FRigElementKey & InNewKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36442)

<a id="sym-41131"></a>

## FRigInfluenceEntryModifier::FRigInfluenceEntryModifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 83 · function

```
FRigInfluenceEntryModifier::FRigInfluenceEntryModifier()
```

AST · строки 83–86

```
84 Инициализирует — : AffectedList()
85 Пустое тело функции.
```

<a id="sym-41132"></a>

## FRigInfluenceEntryModifier::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 91 · function

```
int32 FRigInfluenceEntryModifier::Num() const
```

Возвращает результат AffectedList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает AffectedList.Num()
```

<a id="sym-41133"></a>

## FRigInfluenceEntryModifier::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 92 · function

```
const FRigElementKey & FRigInfluenceEntryModifier::operator [](int32 InIndex) const
```

Возвращает результат индексирования AffectedList значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AffectedList.

Границы Ctags · строки 92–92

```
92 Возвращает AffectedList[InIndex]
```

<a id="sym-41134"></a>

## FRigInfluenceEntryModifier::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 93 · function

```
FRigElementKey & FRigInfluenceEntryModifier::operator [](int32 InIndex)
```

Возвращает результат индексирования AffectedList значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AffectedList.

Границы Ctags · строки 93–93

```
93 Возвращает AffectedList[InIndex]
```

<a id="sym-41135"></a>

## FRigInfluenceEntryModifier::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 95 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigInfluenceEntryModifier::begin()
```

Возвращает результат AffectedList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AffectedList.begin()
```

<a id="sym-41136"></a>

## FRigInfluenceEntryModifier::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 96 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigInfluenceEntryModifier::begin() const
```

Возвращает результат AffectedList.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает AffectedList.begin()
```

<a id="sym-41137"></a>

## FRigInfluenceEntryModifier::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 97 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigInfluenceEntryModifier::end()
```

Возвращает результат AffectedList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает AffectedList.end()
```

<a id="sym-41138"></a>

## FRigInfluenceEntryModifier::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 98 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigInfluenceEntryModifier::end() const
```

Возвращает результат AffectedList.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает AffectedList.end()
```

<a id="sym-41139"></a>

## FRigInfluenceMap::FRigInfluenceMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 109 · function

```
FRigInfluenceMap::FRigInfluenceMap()
```

AST · строки 109–111

```
110 Инициализирует — :EventName(NAME_None)
111 Пустое тело функции.
```

<a id="sym-41140"></a>

## FRigInfluenceMap::GetEventName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 113 · function

```
const FName & FRigInfluenceMap::GetEventName() const
```

Границы Ctags · строки 113–113

```
113 Возвращает EventName
```

<a id="sym-41141"></a>

## FRigInfluenceMap::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 115 · function

```
int32 FRigInfluenceMap::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Entries.Num()
```

<a id="sym-41142"></a>

## FRigInfluenceMap::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 116 · function

```
const FRigInfluenceEntry & FRigInfluenceMap::operator [](int32 InIndex) const
```

Возвращает результат индексирования Entries значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 116–116

```
116 Возвращает Entries[InIndex]
```

<a id="sym-41143"></a>

## FRigInfluenceMap::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 117 · function

```
FRigInfluenceEntry & FRigInfluenceMap::operator [](int32 InIndex)
```

Возвращает результат индексирования Entries значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 117–117

```
117 Возвращает Entries[InIndex]
```

<a id="sym-41144"></a>

## FRigInfluenceMap::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 118 · function

```
const FRigInfluenceEntry & FRigInfluenceMap::operator [](const FRigElementKey & InKey) const
```

Границы Ctags · строки 118–118

```
118 Возвращает Entries[GetIndex(InKey)]
```

<a id="sym-41145"></a>

## FRigInfluenceMap::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 119 · function

```
FRigInfluenceEntry & FRigInfluenceMap::operator [](const FRigElementKey & InKey)
```

Возвращает результат FindOrAdd с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–119

```
119 Возвращает FindOrAdd(InKey)
```

<a id="sym-41146"></a>

## FRigInfluenceMap::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 121 · function

```
TArray<FRigInfluenceEntry>::RangedForIteratorType FRigInfluenceMap::begin()
```

Возвращает результат Entries.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает Entries.begin()
```

<a id="sym-41147"></a>

## FRigInfluenceMap::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 122 · function

```
TArray<FRigInfluenceEntry>::RangedForConstIteratorType FRigInfluenceMap::begin() const
```

Возвращает результат Entries.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает Entries.begin()
```

<a id="sym-41148"></a>

## FRigInfluenceMap::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 123 · function

```
TArray<FRigInfluenceEntry>::RangedForIteratorType FRigInfluenceMap::end()
```

Возвращает результат Entries.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Entries.end()
```

<a id="sym-41149"></a>

## FRigInfluenceMap::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 124 · function

```
TArray<FRigInfluenceEntry>::RangedForConstIteratorType FRigInfluenceMap::end() const
```

Возвращает результат Entries.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Entries.end()
```

<a id="sym-41150"></a>

## FRigInfluenceMap::FindOrAdd

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 126 · prototype

```
UE_API FRigInfluenceEntry & FRigInfluenceMap::FindOrAdd(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36443)

<a id="sym-41151"></a>

## FRigInfluenceMap::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 128 · prototype

```
UE_API const FRigInfluenceEntry * FRigInfluenceMap::Find(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36444)

<a id="sym-41152"></a>

## FRigInfluenceMap::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 130 · prototype

```
UE_API void FRigInfluenceMap::Remove(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36445)

<a id="sym-41153"></a>

## FRigInfluenceMap::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 132 · function

```
bool FRigInfluenceMap::Contains(const FRigElementKey & InKey) const
```

AST · строки 132–135

```
134 Возвращает GetIndex(InKey) != INDEX_NONE
```

<a id="sym-41154"></a>

## FRigInfluenceMap::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 137 · function

```
int32 FRigInfluenceMap::GetIndex(const FRigElementKey & InKey) const
```

AST · строки 137–145

```
139 Объявляет — const int32* Index = KeyToIndex.Find(InKey);
140 Если (Index)
142   Возвращает *Index
144 Возвращает INDEX_NONE
```

<a id="sym-41155"></a>

## FRigInfluenceMap::Inverse

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 147 · prototype

```
UE_API FRigInfluenceMap FRigInfluenceMap::Inverse() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36446)

<a id="sym-41156"></a>

## FRigInfluenceMap::Merge

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 149 · prototype

```
UE_API bool FRigInfluenceMap::Merge(const FRigInfluenceMap & Other)
```

[Разбор связанной реализации](symbols-0037.md#sym-36447)

<a id="sym-41157"></a>

## FRigInfluenceMap::GetEntryModifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 151 · prototype

```
UE_API FRigInfluenceEntryModifier FRigInfluenceMap::GetEntryModifier(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36448)

<a id="sym-41158"></a>

## FRigInfluenceMap::SetEntryModifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 153 · prototype

```
UE_API void FRigInfluenceMap::SetEntryModifier(const FRigElementKey & InKey,const FRigInfluenceEntryModifier & InModifier)
```

[Разбор связанной реализации](symbols-0037.md#sym-36449)

<a id="sym-41159"></a>

## FRigInfluenceMap::OnKeyRemoved

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 155 · prototype

```
UE_API void FRigInfluenceMap::OnKeyRemoved(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36450)

<a id="sym-41160"></a>

## FRigInfluenceMap::OnKeyRenamed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 157 · prototype

```
UE_API void FRigInfluenceMap::OnKeyRenamed(const FRigElementKey & InOldKey,const FRigElementKey & InNewKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36451)

<a id="sym-41161"></a>

## FRigInfluenceMap::Merge

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 161 · prototype

```
UE_API bool FRigInfluenceMap::Merge(const FRigInfluenceMap & Other,bool bIgnoreEventName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36452)

<a id="sym-41162"></a>

## FRigInfluenceMapPerEvent::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 183 · function

```
int32 FRigInfluenceMapPerEvent::Num() const
```

Возвращает результат Maps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает Maps.Num()
```

<a id="sym-41163"></a>

## FRigInfluenceMapPerEvent::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 184 · function

```
const FRigInfluenceMap & FRigInfluenceMapPerEvent::operator [](int32 InIndex) const
```

Возвращает результат индексирования Maps значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Maps.

Границы Ctags · строки 184–184

```
184 Возвращает Maps[InIndex]
```

<a id="sym-41164"></a>

## FRigInfluenceMapPerEvent::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 185 · function

```
FRigInfluenceMap & FRigInfluenceMapPerEvent::operator [](int32 InIndex)
```

Возвращает результат индексирования Maps значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Maps.

Границы Ctags · строки 185–185

```
185 Возвращает Maps[InIndex]
```

<a id="sym-41165"></a>

## FRigInfluenceMapPerEvent::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 186 · function

```
const FRigInfluenceMap & FRigInfluenceMapPerEvent::operator [](const FName & InEventName) const
```

Границы Ctags · строки 186–186

```
186 Возвращает Maps[GetIndex(InEventName)]
```

<a id="sym-41166"></a>

## FRigInfluenceMapPerEvent::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 187 · function

```
FRigInfluenceMap & FRigInfluenceMapPerEvent::operator [](const FName & InEventName)
```

Возвращает результат FindOrAdd с аргументами InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–187

```
187 Возвращает FindOrAdd(InEventName)
```

<a id="sym-41167"></a>

## FRigInfluenceMapPerEvent::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 189 · function

```
TArray<FRigInfluenceMap>::RangedForIteratorType FRigInfluenceMapPerEvent::begin()
```

Возвращает результат Maps.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает Maps.begin()
```

<a id="sym-41168"></a>

## FRigInfluenceMapPerEvent::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 190 · function

```
TArray<FRigInfluenceMap>::RangedForConstIteratorType FRigInfluenceMapPerEvent::begin() const
```

Возвращает результат Maps.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает Maps.begin()
```

<a id="sym-41169"></a>

## FRigInfluenceMapPerEvent::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 191 · function

```
TArray<FRigInfluenceMap>::RangedForIteratorType FRigInfluenceMapPerEvent::end()
```

Возвращает результат Maps.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает Maps.end()
```

<a id="sym-41170"></a>

## FRigInfluenceMapPerEvent::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 192 · function

```
TArray<FRigInfluenceMap>::RangedForConstIteratorType FRigInfluenceMapPerEvent::end() const
```

Возвращает результат Maps.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает Maps.end()
```

<a id="sym-41171"></a>

## FRigInfluenceMapPerEvent::FindOrAdd

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 194 · prototype

```
UE_API FRigInfluenceMap & FRigInfluenceMapPerEvent::FindOrAdd(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36453)

<a id="sym-41172"></a>

## FRigInfluenceMapPerEvent::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 196 · prototype

```
UE_API const FRigInfluenceMap * FRigInfluenceMapPerEvent::Find(const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36454)

<a id="sym-41173"></a>

## FRigInfluenceMapPerEvent::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 198 · prototype

```
UE_API void FRigInfluenceMapPerEvent::Remove(const FName & InEventName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36455)

<a id="sym-41174"></a>

## FRigInfluenceMapPerEvent::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 200 · function

```
bool FRigInfluenceMapPerEvent::Contains(const FName & InEventName) const
```

AST · строки 200–203

```
202 Возвращает GetIndex(InEventName) != INDEX_NONE
```

<a id="sym-41175"></a>

## FRigInfluenceMapPerEvent::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 205 · function

```
int32 FRigInfluenceMapPerEvent::GetIndex(const FName & InEventName) const
```

AST · строки 205–213

```
207 Объявляет — const int32* Index = EventToIndex.Find(InEventName);
208 Если (Index)
210   Возвращает *Index
212 Возвращает INDEX_NONE
```

<a id="sym-41176"></a>

## FRigInfluenceMapPerEvent::Inverse

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 215 · prototype

```
UE_API FRigInfluenceMapPerEvent FRigInfluenceMapPerEvent::Inverse() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36456)

<a id="sym-41177"></a>

## FRigInfluenceMapPerEvent::Merge

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 217 · prototype

```
UE_API bool FRigInfluenceMapPerEvent::Merge(const FRigInfluenceMapPerEvent & Other)
```

[Разбор связанной реализации](symbols-0037.md#sym-36457)

<a id="sym-41178"></a>

## FRigInfluenceMapPerEvent::GetEntryModifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 219 · prototype

```
UE_API FRigInfluenceEntryModifier FRigInfluenceMapPerEvent::GetEntryModifier(const FName & InEventName,const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36458)

<a id="sym-41179"></a>

## FRigInfluenceMapPerEvent::SetEntryModifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 221 · prototype

```
UE_API void FRigInfluenceMapPerEvent::SetEntryModifier(const FName & InEventName,const FRigElementKey & InKey,const FRigInfluenceEntryModifier & InModifier)
```

[Разбор связанной реализации](symbols-0037.md#sym-36459)

<a id="sym-41180"></a>

## FRigInfluenceMapPerEvent::OnKeyRemoved

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 223 · prototype

```
UE_API void FRigInfluenceMapPerEvent::OnKeyRemoved(const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36460)

<a id="sym-41181"></a>

## FRigInfluenceMapPerEvent::OnKeyRenamed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigInfluenceMap.h, строка 225 · prototype

```
UE_API void FRigInfluenceMapPerEvent::OnKeyRenamed(const FRigElementKey & InOldKey,const FRigElementKey & InNewKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36461)

<a id="sym-41182"></a>

## FModularRigSettings::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 24 · function

```
bool FModularRigSettings::operator ==(const FModularRigSettings & InOther) const
```

Результат определяет оператор == для левого операнда bAutoResolve и правого операнда InOther.bAutoResolve.

AST · строки 24–27

```
26 Возвращает bAutoResolve == InOther.bAutoResolve
```

<a id="sym-41183"></a>

## FRigModuleIdentifier::FRigModuleIdentifier

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 35 · function

```
FRigModuleIdentifier::FRigModuleIdentifier()
```

AST · строки 35–38

```
36 Инициализирует — : Name() , Type(TEXT("Module"))
38 Пустое тело функции.
```

<a id="sym-41184"></a>

## FRigModuleIdentifier::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 48 · function

```
bool FRigModuleIdentifier::IsValid() const
```

AST · строки 48–48

```
48 Возвращает !Name.IsEmpty()
```

<a id="sym-41185"></a>

## FRigModuleIdentifier::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 50 · function

```
bool FRigModuleIdentifier::operator ==(const FRigModuleIdentifier & InOther) const
```

AST · строки 50–53

```
52 Возвращает Name == InOther.Name && Type == InOther.Type
```

<a id="sym-41186"></a>

## FRigModuleConnector::FRigModuleConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 61 · function

```
FRigModuleConnector::FRigModuleConnector()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-41187"></a>

## FRigModuleConnector::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 64 · prototype

```
UE_API bool FRigModuleConnector::operator ==(const FRigModuleConnector & Other) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36462)

<a id="sym-41188"></a>

## FRigModuleConnector::IsPrimary

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 72 · function

```
bool FRigModuleConnector::IsPrimary() const
```

Результат определяет оператор == для левого операнда Settings.Type и правого операнда EConnectorType::Primary.

AST · строки 72–72

```
72 Возвращает Settings.Type == EConnectorType::Primary
```

<a id="sym-41189"></a>

## FRigModuleConnector::IsSecondary

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 73 · function

```
bool FRigModuleConnector::IsSecondary() const
```

Результат определяет оператор == для левого операнда Settings.Type и правого операнда EConnectorType::Secondary.

AST · строки 73–73

```
73 Возвращает Settings.Type == EConnectorType::Secondary
```

<a id="sym-41190"></a>

## FRigModuleConnector::IsOptional

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 74 · function

```
bool FRigModuleConnector::IsOptional() const
```

AST · строки 74–74

```
74 Возвращает IsSecondary() && Settings.bOptional
```

<a id="sym-41191"></a>

## FRigModuleSettings::FRigModuleSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 82 · function

```
FRigModuleSettings::FRigModuleSettings()
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-41192"></a>

## FRigModuleSettings::IsValidModule

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 85 · function

```
bool FRigModuleSettings::IsValidModule(bool bRequireExposedConnectors=true) const
```

AST · строки 85–90

```
87 Возвращает Identifier.IsValid() && (!bRequireExposedConnectors || !ExposedConnectors.IsEmpty())
```

<a id="sym-41193"></a>

## FRigModuleSettings::FindPrimaryConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 92 · function

```
const FRigModuleConnector * FRigModuleSettings::FindPrimaryConnector() const
```

AST · строки 92–98

```
94 Возвращает ExposedConnectors.FindByPredicate([](const FRigModuleConnector& Connector) { return Connector.IsPrimary(); })
```

<a id="sym-41194"></a>

## FRigModuleSettings::FindPrimaryConnector::__anon95ae88f70102

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 95 · function

```
FRigModuleSettings::FindPrimaryConnector::__anon95ae88f70102(const FRigModuleConnector& Connector)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — []
96 Возвращает Connector.IsPrimary()
```

<a id="sym-41195"></a>

## FRigModuleSettings::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 100 · function

```
bool FRigModuleSettings::operator ==(const FRigModuleSettings & InOther) const
```

AST · строки 100–108

```
102 Возвращает Identifier == InOther.Identifier && Icon.ToString() == InOther.Icon.ToString() && Category == InOther.Category && Keywords == InOther.Keywords && Description == InOther.Description && ExposedConnectors == InOther.ExposedConnectors
```

<a id="sym-41196"></a>

## FModuleReferenceData::FModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 163 · function

```
FModuleReferenceData::FModuleReferenceData()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-41197"></a>

## FModuleReferenceData::FModuleReferenceData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 165 · prototype

```
UE_API FModuleReferenceData::FModuleReferenceData(const FRigModuleReference * InModule)
```

[Разбор связанной реализации](symbols-0037.md#sym-36463)

<a id="sym-41198"></a>

## FModuleReferenceData::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 167 · function

```
bool FModuleReferenceData::operator ==(const FModuleReferenceData & InOther) const
```

AST · строки 167–170

```
169 Возвращает ModulePath == InOther.ModulePath && ReferencedModuleAsset == InOther.ReferencedModuleAsset
```

<a id="sym-41199"></a>

## FModuleReferenceData::PostSerialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigModuleDefines.h, строка 172 · prototype

```
UE_API void FModuleReferenceData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36464)

<a id="sym-41200"></a>

## FRigName::FRigName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 12 · function

```
FRigName::FRigName()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-41201"></a>

## FRigName::FRigName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 15 · prototype

```
FRigName::FRigName(const FRigName & InOther)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41202"></a>

## FRigName::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 16 · prototype

```
FRigName & FRigName::operator =(const FRigName & InOther)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41203"></a>

## FRigName::FRigName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 18 · function

```
FRigName::FRigName(const FName & InName)
```

AST · строки 18–22

```
19 Инициализирует — :FRigName()
21 Вызывает SetFName(InName)
```

<a id="sym-41204"></a>

## FRigName::FRigName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 24 · function

```
FRigName::FRigName(const FString & InNameString)
```

AST · строки 24–28

```
25 Инициализирует — :FRigName()
27 Вызывает SetName(InNameString)
```

<a id="sym-41205"></a>

## FRigName::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 30 · function

```
FRigName & FRigName::operator =(const FName & InName)
```

Границы Ctags · строки 30–34

```
32 Вызывает SetFName(InName)
33 Возвращает *this
```

<a id="sym-41206"></a>

## FRigName::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 36 · function

```
FRigName & FRigName::operator =(const FString & InNameString)
```

Границы Ctags · строки 36–40

```
38 Вызывает SetName(InNameString)
39 Возвращает *this
```

<a id="sym-41207"></a>

## FRigName::operator FName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 42 · function

```
FRigName::operator FName() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает GetFName()
```

<a id="sym-41208"></a>

## FRigName::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 47 · function

```
bool FRigName::IsValid() const
```

AST · строки 47–50

```
49 Возвращает Name.IsSet() || NameString.IsSet()
```

<a id="sym-41209"></a>

## FRigName::IsNone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 52 · function

```
bool FRigName::IsNone() const
```

AST · строки 52–63

```
54 Если (!IsValid())
56   Возвращает true
58 Если (Name.IsSet())
60   Возвращает Name.GetValue().IsNone()
62 Возвращает GetName().IsEmpty()
```

<a id="sym-41210"></a>

## FRigName::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 65 · function

```
bool FRigName::operator ==(const FRigName & InOther) const
```

Возвращает результат Equals с аргументами InOther, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Equals(InOther, ESearchCase::CaseSensitive)
```

<a id="sym-41211"></a>

## FRigName::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 70 · function

```
bool FRigName::Equals(const FRigName & InOther,const ESearchCase::Type & InCase) const
```

AST · строки 70–93

```
72 Если (Name.IsSet() && InOther.Name.IsSet())
74   Возвращает GetFName().IsEqual(InOther.GetFName(), InCase == ESearchCase::CaseSensitive ? ENameCase::CaseSensitive : ENameCase::IgnoreCase)
77 Если (NameString.IsSet() && InOther.NameString.IsSet())
79   Возвращает GetName().Equals(InOther.GetName(), InCase)
82 Если (Name.IsSet() && InOther.NameString.IsSet())
84   Возвращает GetName().Equals(InOther.GetName(), InCase)
87 Если (NameString.IsSet() && InOther.Name.IsSet())
89   Возвращает GetName().Equals(InOther.GetName(), InCase)
92 Возвращает IsNone() == InOther.IsNone()
```

<a id="sym-41212"></a>

## FRigName::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 95 · function

```
bool FRigName::operator !=(const FRigName & InOther) const
```

AST · строки 95–98

```
97 Возвращает !(*this == InOther)
```

<a id="sym-41213"></a>

## FRigName::Len

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 100 · function

```
int32 FRigName::Len() const
```

AST · строки 100–111

```
102 Если (NameString.IsSet())
104   Возвращает NameString->Len()
106 Если (Name.IsSet())
108   Возвращает (int32)Name->GetStringLength()
110 Возвращает 0
```

<a id="sym-41214"></a>

## FRigName::GetFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 113 · function

```
const FName & FRigName::GetFName() const
```

Границы Ctags · строки 113–128

```
115 Если (Name.IsSet())
117   Возвращает Name.GetValue()
119 Если (NameString.IsSet())
121   Если (!NameString->IsEmpty())
123     Записывает в Name значение *NameString.GetValue()
124     Возвращает Name.GetValue()
127 Возвращает EmptyName
```

<a id="sym-41215"></a>

## FRigName::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 130 · function

```
const FString & FRigName::GetName() const
```

Границы Ctags · строки 130–144

```
132 Если (NameString.IsSet())
134   Возвращает NameString.GetValue()
136 Если (Name.IsSet())
138   Записывает в NameString значение FString()
139   Объявляет — FString& ValueString = NameString.GetValue();
140   Вызывает Name.GetValue().ToString(ValueString)
141   Возвращает ValueString
143 Возвращает EmptyString
```

<a id="sym-41216"></a>

## FRigName::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 146 · function

```
const FString & FRigName::ToString() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–149

```
148 Возвращает GetName()
```

<a id="sym-41217"></a>

## FRigName::SetFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 151 · function

```
void FRigName::SetFName(const FName & InName)
```

AST · строки 151–162

```
153 Если (Name.IsSet())
155   Если (Name.GetValue().IsEqual(InName, ENameCase::CaseSensitive))
157     Завершает вызов без значения
160 Записывает в Name значение InName
161 Вызывает NameString.Reset()
```

<a id="sym-41218"></a>

## FRigName::SetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigName.h, строка 164 · function

```
void FRigName::SetName(const FString & InNameString)
```

AST · строки 164–175

```
166 Если (NameString.IsSet())
168   Если (NameString.GetValue().Equals(InNameString, ESearchCase::CaseSensitive))
170     Завершает вызов без значения
173 Вызывает Name.Reset()
174 Записывает в NameString значение InNameString
```

<a id="sym-41219"></a>

## FRigPhysicsSimulationBase::FRigPhysicsSimulationBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 18 · function

```
FRigPhysicsSimulationBase::FRigPhysicsSimulationBase(const UScriptStruct * InType=nullptr)
```

AST · строки 18–18

```
18 Инициализирует — : Type(InType)
18 Пустое тело функции.
```

<a id="sym-41220"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 21 · function

```
T * Cast(FRigPhysicsSimulationBase * BasePtr)
```

AST · строки 21–28

```
23 Если (BasePtr && BasePtr->Type == T::StaticStruct())
25   Возвращает static_cast<T*>(BasePtr)
27 Возвращает nullptr
```

<a id="sym-41221"></a>

## FRigPhysicsSimulationBase::~FRigPhysicsSimulationBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 30 · prototype

```
FRigPhysicsSimulationBase::~FRigPhysicsSimulationBase()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41222"></a>

## FRigPhysicsSolverID::FRigPhysicsSolverID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 47 · function

```
FRigPhysicsSolverID::FRigPhysicsSolverID()
```

AST · строки 47–47

```
47 Инициализирует — : Guid()
47 Пустое тело функции.
```

<a id="sym-41223"></a>

## FRigPhysicsSolverID::FRigPhysicsSolverID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 48 · function

```
FRigPhysicsSolverID::FRigPhysicsSolverID(const FGuid & InGuid)
```

AST · строки 48–48

```
48 Инициализирует — : Guid(InGuid)
48 Пустое тело функции.
```

<a id="sym-41224"></a>

## FRigPhysicsSolverID::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 50 · function

```
bool FRigPhysicsSolverID::IsValid() const
```

Возвращает результат Guid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Guid.IsValid()
```

<a id="sym-41225"></a>

## FRigPhysicsSolverID::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 55 · function

```
FString FRigPhysicsSolverID::ToString() const
```

Возвращает результат Guid.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Guid.ToString()
```

<a id="sym-41226"></a>

## FRigPhysicsSolverID::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 60 · function

```
bool FRigPhysicsSolverID::operator ==(const FRigPhysicsSolverID & InOther) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 60–63

```
62 Возвращает Guid == InOther.Guid
```

<a id="sym-41227"></a>

## FRigPhysicsSolverID::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 65 · function

```
bool FRigPhysicsSolverID::operator !=(const FRigPhysicsSolverID & InOther) const
```

AST · строки 65–68

```
67 Возвращает !(*this == InOther)
```

<a id="sym-41228"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 70 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSolverID & ID)
```

Границы Ctags · строки 70–74

```
72 Операция — Ar << ID.Guid
73 Возвращает Ar
```

<a id="sym-41229"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 76 · function

```
uint32 GetTypeHash(const FRigPhysicsSolverID & InID)
```

Возвращает результат GetTypeHash с аргументами InID.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetTypeHash(InID.Guid)
```

<a id="sym-41230"></a>

## FRigPhysicsSolverDescription::FRigPhysicsSolverDescription

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 96 · function

```
FRigPhysicsSolverDescription::FRigPhysicsSolverDescription()
```

AST · строки 96–99

```
97 Инициализирует — : ID() , Name(NAME_None)
99 Пустое тело функции.
```

<a id="sym-41231"></a>

## FRigPhysicsSolverDescription::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 101 · prototype

```
UE_API void FRigPhysicsSolverDescription::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36466)

<a id="sym-41232"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigPhysics.h, строка 102 · function

```
FArchive & operator <<(FArchive & Ar,FRigPhysicsSolverDescription & P)
```

Границы Ctags · строки 102–106

```
104 Вызывает P.Serialize(Ar)
105 Возвращает Ar
```

<a id="sym-41233"></a>

## FRigReusableElementStorage::IsValidIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 16 · function

```
bool FRigReusableElementStorage::IsValidIndex(const int32 & InIndex) const
```

Возвращает результат Storage.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает Storage.IsValidIndex(InIndex)
```

<a id="sym-41234"></a>

## FRigReusableElementStorage::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 21 · function

```
int32 FRigReusableElementStorage::Num() const
```

Возвращает результат Storage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Storage.Num()
```

<a id="sym-41235"></a>

## FRigReusableElementStorage::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 26 · function

```
void FRigReusableElementStorage::Reset(TFunction<void (int32,T *)> OnDestroyCallback=nullptr)
```

AST · строки 26–38

```
28 Если (OnDestroyCallback)
30   Цикл — for(int32 Index = 0; Index < Storage.Num(); Index++)
32     Вызывает OnDestroyCallback(Index, &Storage[Index])
35 Вызывает Storage.Reset()
36 Вызывает FreeList.Reset()
37 Записывает в bFreeListIsSorted значение true
```

<a id="sym-41236"></a>

## FRigReusableElementStorage::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 40 · function

```
void FRigReusableElementStorage::Empty(TFunction<void (int32,T *)> OnDestroyCallback=nullptr)
```

AST · строки 40–52

```
42 Если (OnDestroyCallback)
44   Цикл — for(int32 Index = 0; Index < Storage.Num(); Index++)
46     Вызывает OnDestroyCallback(Index, &Storage[Index])
49 Вызывает Storage.Empty()
50 Вызывает FreeList.Empty()
51 Записывает в bFreeListIsSorted значение true
```

<a id="sym-41237"></a>

## FRigReusableElementStorage::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 54 · function

```
void FRigReusableElementStorage::Reserve(int32 InCount)
```

AST · строки 54–58

```
56 Вызывает check(FreeList.IsEmpty())
57 Вызывает Storage.Reserve(InCount)
```

<a id="sym-41238"></a>

## FRigReusableElementStorage::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 60 · function

```
T & FRigReusableElementStorage::operator [](int InIndex)
```

Возвращает результат индексирования Storage значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

Границы Ctags · строки 60–63

```
62 Возвращает Storage[InIndex]
```

<a id="sym-41239"></a>

## FRigReusableElementStorage::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 65 · function

```
const T & FRigReusableElementStorage::operator [](int InIndex) const
```

Возвращает результат индексирования Storage значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

Границы Ctags · строки 65–68

```
67 Возвращает Storage[InIndex]
```

<a id="sym-41240"></a>

## FRigReusableElementStorage::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 70 · function

```
TArray<T>::RangedForIteratorType FRigReusableElementStorage::begin()
```

Возвращает результат Storage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Storage.begin()
```

<a id="sym-41241"></a>

## FRigReusableElementStorage::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 71 · function

```
TArray<T>::RangedForIteratorType FRigReusableElementStorage::end()
```

Возвращает результат Storage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает Storage.end()
```

<a id="sym-41242"></a>

## FRigReusableElementStorage::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 72 · function

```
TArray<T>::RangedForConstIteratorType FRigReusableElementStorage::begin() const
```

Возвращает результат Storage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Storage.begin()
```

<a id="sym-41243"></a>

## FRigReusableElementStorage::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 73 · function

```
TArray<T>::RangedForConstIteratorType FRigReusableElementStorage::end() const
```

Возвращает результат Storage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Storage.end()
```

<a id="sym-41244"></a>

## FRigReusableElementStorage::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 75 · function

```
const T * FRigReusableElementStorage::GetData() const
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Storage.GetData()
```

<a id="sym-41245"></a>

## FRigReusableElementStorage::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 80 · function

```
T * FRigReusableElementStorage::GetData()
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Storage.GetData()
```

<a id="sym-41246"></a>

## FRigReusableElementStorage::GetStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 85 · function

```
TArrayView<const T> FRigReusableElementStorage::GetStorage() const
```

AST · строки 85–88

```
87 Возвращает TArrayView<const T>(Storage.GetData(), Storage.Num())
```

<a id="sym-41247"></a>

## FRigReusableElementStorage::GetStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 90 · function

```
TArrayView<T> FRigReusableElementStorage::GetStorage()
```

AST · строки 90–93

```
92 Возвращает TArrayView<T>(Storage.GetData(), Storage.Num())
```

<a id="sym-41248"></a>

## FRigReusableElementStorage::GetFreeList

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 95 · function

```
TArrayView<const int32> FRigReusableElementStorage::GetFreeList() const
```

AST · строки 95–98

```
97 Возвращает TArrayView<const int32>(FreeList.GetData(), FreeList.Num())
```

<a id="sym-41249"></a>

## FRigReusableElementStorage::GetFreeList

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 100 · function

```
TArrayView<int32> FRigReusableElementStorage::GetFreeList()
```

AST · строки 100–103

```
102 Возвращает TArrayView<int32>(FreeList.GetData(), FreeList.Num())
```

<a id="sym-41250"></a>

## FRigReusableElementStorage::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 105 · function

```
int32 FRigReusableElementStorage::Add(const T & InDefault)
```

AST · строки 105–110

```
107 Объявляет — TArray<int32, TInlineAllocator<4>> Indices = Allocate(1, InDefault);
108 Вызывает check(Indices.Num() == 1)
109 Возвращает Indices[0]
```

<a id="sym-41251"></a>

## FRigReusableElementStorage::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 112 · function

```
int32 FRigReusableElementStorage::Add(const T && InDefault)
```

AST · строки 112–117

```
114 Объявляет — TArray<int32, TInlineAllocator<4>> Indices = Allocate(1, InDefault);
115 Вызывает check(Indices.Num() == 1)
116 Возвращает Indices[0]
```

<a id="sym-41252"></a>

## FRigReusableElementStorage::AddZeroed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 119 · function

```
int32 FRigReusableElementStorage::AddZeroed(int32 InNum)
```

AST · строки 119–123

```
121 Вызывает check(FreeList.IsEmpty())
122 Возвращает Storage.AddZeroed(InNum)
```

<a id="sym-41253"></a>

## FRigReusableElementStorage::AddUninitialized

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 125 · function

```
int32 FRigReusableElementStorage::AddUninitialized(int32 InNum)
```

AST · строки 125–129

```
127 Вызывает check(FreeList.IsEmpty())
128 Возвращает Storage.AddUninitialized(InNum)
```

<a id="sym-41254"></a>

## FRigReusableElementStorage::Allocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 131 · function

```
TArray<int32,TInlineAllocator<4>> FRigReusableElementStorage::Allocate(int32 InCount,const T & InDefault,bool bContiguous=false)
```

AST · строки 131–171

```
133 Объявляет — TArray<int32, TInlineAllocator<4>> Indices;
135 Если (bContiguous)
137   Если (InCount > 0)
139     Объявляет — const int32 FirstIndex = AllocateContiguous(InCount, InDefault);
140     Объявляет — const int32 UpperBound = FirstIndex + InCount;
141     Вызывает Indices.Reserve(InCount)
142     Цикл — for(int32 Index = FirstIndex; Index < UpperBound; Index++)
144       Вызывает Indices.Add(Index)
147   Возвращает Indices
150 Объявляет — const int32 NumToAllocate = InCount - FMath::Min(InCount, FreeList.Num());
151 Если (NumToAllocate > 0)
153   Вызывает Storage.Reserve(Storage.Num() + NumToAllocate)
156 Вызывает Indices.Reserve(InCount)
157 Цикл — for(int32 Index = 0; Index < InCount; Index++)
159   Если (FreeList.IsEmpty())
161     Вызывает Indices.Push(Storage.Add(InDefault))
163   Иначе
165     Вызывает Indices.Push(FreeList.Pop(EAllowShrinking::No))
166     Записывает в Storage[Indices.Last()] значение InDefault
170 Возвращает Indices
```

<a id="sym-41255"></a>

## FRigReusableElementStorage::AllocateContiguous

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 173 · function

```
int32 FRigReusableElementStorage::AllocateContiguous(int32 InCount,const T & InDefault)
```

AST · строки 173–240

```
175 Объявляет — int32 FirstIndex = INDEX_NONE;
176 Если (InCount == 0)
178   Возвращает FirstIndex
183 Если (FreeList.Num() >= InCount)
185   Если (!bFreeListIsSorted)
187     Вызывает FreeList.Sort()
188     Записывает в bFreeListIsSorted значение true
191   Записывает в FirstIndex значение FreeList[0]
192   Объявляет — int32 Remainder = InCount - 1;
194   Цикл — for(int32 Index = 1; Index < FreeList.Num(); Index++)
196     Если (Remainder == 0)
198       Выходит из ближайшего цикла или switch — break;
202     Если (FreeList[Index - 1] == FreeList[Index] - 1)
204       Операция — Remainder--
206     Иначе
208       Записывает в FirstIndex значение FreeList[Index]
209       Записывает в Remainder значение InCount - 1
214   Если (Remainder > 0)
216     Записывает в FirstIndex значение INDEX_NONE
220 Если (FirstIndex == INDEX_NONE)
222   Записывает в FirstIndex значение Storage.AddUninitialized(InCount)
224 Иначе
226   Объявляет — const int32 UpperBound = FirstIndex + InCount;
227   Вызывает FreeList.RemoveAll([FirstIndex, UpperBound](int32 Index) -> bool { return (Index >= FirstIndex) && (Index < UpperBound); })
233 Объявляет — const int32 UpperBound = FirstIndex + InCount;
234 Цикл — for(int32 Index = FirstIndex; Index < UpperBound; Index++)
236   Записывает в Storage[Index] значение InDefault
239 Возвращает FirstIndex
```

<a id="sym-41256"></a>

## FRigReusableElementStorage::AllocateContiguous::__anonc67d81450102

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 228 · function

```
bool FRigReusableElementStorage::AllocateContiguous::__anonc67d81450102(int32 Index)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [FirstIndex, UpperBound]
229 Возвращает (Index >= FirstIndex) && (Index < UpperBound)
```

<a id="sym-41257"></a>

## FRigReusableElementStorage::Deallocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 242 · function

```
void FRigReusableElementStorage::Deallocate(const int32 & InIndex)
```

AST · строки 242–246

```
244 Объявляет — int32 MutableIndex = InIndex;
245 Вызывает Deallocate(MutableIndex, nullptr)
```

<a id="sym-41258"></a>

## FRigReusableElementStorage::Deallocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 248 · function

```
void FRigReusableElementStorage::Deallocate(int32 & InIndex,T ** InStorage)
```

AST · строки 248–271

```
250 Если (InIndex == INDEX_NONE)
252   Завершает вызов без значения
254 Ветка препроцессора — #if WITH_EDITOR
255   Вызывает check(Storage.IsValidIndex(InIndex))
256   Вызывает check(!FreeList.Contains(InIndex))
258 Если (bFreeListIsSorted && !FreeList.IsEmpty())
260   Если (FreeList.Last() > InIndex)
262     Записывает в bFreeListIsSorted значение false
265 Вызывает FreeList.Add(InIndex)
266 Записывает в InIndex значение INDEX_NONE
267 Если (InStorage)
269   Записывает в *InStorage значение nullptr
```

<a id="sym-41259"></a>

## FRigReusableElementStorage::Deallocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 273 · function

```
void FRigReusableElementStorage::Deallocate(const TConstArrayView<int32> & InIndices)
```

AST · строки 273–287

```
275 Если (InIndices.IsEmpty())
277   Завершает вызов без значения
279 Вызывает FreeList.Reserve(FreeList.Num() + InIndices.Num())
280 Перебор — for(int32 Index : InIndices)
282   Если (Index != INDEX_NONE && !FreeList.Contains(Index))
284     Вызывает Deallocate(Index)
```

<a id="sym-41260"></a>

## FRigReusableElementStorage::Deallocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 289 · function

```
void FRigReusableElementStorage::Deallocate(int32 InStartIndex,int32 InCount)
```

AST · строки 289–307

```
291 Объявляет — const int32 UpperBound = InStartIndex + InCount;
292 Объявляет — const int32 EndIndex = UpperBound - 1;
294 Если (InCount == 0 || !Storage.IsValidIndex(InStartIndex) || !Storage.IsValidIndex(EndIndex))
296   Завершает вызов без значения
299 Вызывает FreeList.Reserve(FreeList.Num() + InCount)
300 Цикл — for(int32 Index = InStartIndex; Index < UpperBound; Index++)
302   Если (Index != INDEX_NONE && !FreeList.Contains(Index))
304     Вызывает Deallocate(Index)
```

<a id="sym-41261"></a>

## FRigReusableElementStorage::Deallocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 310 · function

```
void FRigReusableElementStorage::Deallocate(OwnerType * InOwner)
```

AST · строки 310–314

```
312 Вызывает check(InOwner)
313 Вызывает Deallocate(InOwner->StorageIndex, &InOwner->Storage)
```

<a id="sym-41262"></a>

## FRigReusableElementStorage::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 316 · function

```
bool FRigReusableElementStorage::Contains(int32 InIndex,const T * InStorage)
```

AST · строки 316–323

```
318 Если (!IsValidIndex(InIndex))
320   Возвращает false
322 Возвращает GetData() + InIndex == InStorage
```

<a id="sym-41263"></a>

## FRigReusableElementStorage::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 326 · function

```
bool FRigReusableElementStorage::Contains(const OwnerType * InOwner)
```

AST · строки 326–330

```
328 Вызывает check(InOwner)
329 Возвращает Contains(InOwner->StorageIndex, InOwner->Storage)
```

<a id="sym-41264"></a>

## FRigReusableElementStorage::Shrink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigReusableElementStorage.h, строка 332 · function

```
TMap<int32,int32> FRigReusableElementStorage::Shrink(TFunction<void (int32,T &)> OnDestroyCallback=nullptr)
```

AST · строки 332–386

```
334 Объявляет — TMap<int32, int32> OldToNew;
336 Если (!FreeList.IsEmpty())
339   Объявляет — TArray<bool> ToRemove;
341   Если (FreeList.Num() != Storage.Num() || OnDestroyCallback != nullptr)
343     Вызывает ToRemove.AddZeroed(Storage.Num())
344     Перебор — for(int32 FreeIndex : FreeList)
346       Записывает в ToRemove[FreeIndex] значение true
347       Если (OnDestroyCallback)
349         Вызывает OnDestroyCallback(FreeIndex, Storage[FreeIndex])
354   Если (FreeList.Num() != Storage.Num())
356     Объявляет — const int32 NewNum = Storage.Num() - FreeList.Num();
357     Вызывает OldToNew.Reserve(NewNum)
359     Объявляет — TArray<T> NewStorage;
360     Вызывает NewStorage.Reserve(FMath::Max(NewNum, 0))
361     Цикл — for(int32 OldIndex = 0; OldIndex < Storage.Num(); OldIndex++)
363       Если (!ToRemove[OldIndex])
365         Объявляет — const int32 NewIndex = NewStorage.Add(Storage[OldIndex]);
366         Если (OldIndex != NewIndex)
368           Вызывает OldToNew.Add(OldIndex, NewIndex)
372     Записывает в Storage значение MoveTemp(NewStorage)
374   Иначе
376     Вызывает Storage.Reset()
379   Вызывает FreeList.Reset()
382 Вызывает FreeList.Shrink()
383 Вызывает Storage.Shrink()
385 Возвращает OldToNew
```

<a id="sym-41265"></a>

## FRigSpace::FRigSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 36 · function

```
FRigSpace::FRigSpace()
```

AST · строки 36–44

```
37 Инициализирует — : FRigElement() , SpaceType(ERigSpaceType::Global) , ParentName(NAME_None) , ParentIndex(INDEX_NONE) , InitialTransform(FTransform::Identity) , LocalTransform(FTransform::Identity)
43 Пустое тело функции.
```

<a id="sym-41266"></a>

## FRigSpace::~FRigSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 45 · prototype

```
FRigSpace::~FRigSpace()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41267"></a>

## FRigSpace::GetElementType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 62 · function

```
ERigElementType FRigSpace::GetElementType() const
```

AST · строки 62–65

```
64 Возвращает ERigElementType::Null
```

<a id="sym-41268"></a>

## FRigSpace::GetParentElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 67 · function

```
FRigElementKey FRigSpace::GetParentElementKey() const
```

AST · строки 67–89

```
69 Выбор ветви — switch (SpaceType)
71   Ветка ERigSpaceType::Bone
73     Возвращает FRigElementKey(ParentName, ERigElementType::Bone)
75   Ветка ERigSpaceType::Control
77     Возвращает FRigElementKey(ParentName, ERigElementType::Control)
79   Ветка ERigSpaceType::Space
81     Возвращает FRigElementKey(ParentName, ERigElementType::Null)
83   Ветка default
85     Выходит из ближайшего цикла или switch — break;
88 Возвращает FRigElementKey()
```

<a id="sym-41269"></a>

## FRigSpaceHierarchy::FRigSpaceHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 97 · prototype

```
UE_API FRigSpaceHierarchy::FRigSpaceHierarchy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36467)

<a id="sym-41270"></a>

## FRigSpaceHierarchy::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 99 · function

```
TArray<FRigSpace>::RangedForIteratorType FRigSpaceHierarchy::begin()
```

Возвращает результат Spaces.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает Spaces.begin()
```

<a id="sym-41271"></a>

## FRigSpaceHierarchy::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 100 · function

```
TArray<FRigSpace>::RangedForConstIteratorType FRigSpaceHierarchy::begin() const
```

Возвращает результат Spaces.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Spaces.begin()
```

<a id="sym-41272"></a>

## FRigSpaceHierarchy::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 101 · function

```
TArray<FRigSpace>::RangedForIteratorType FRigSpaceHierarchy::end()
```

Возвращает результат Spaces.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Spaces.end()
```

<a id="sym-41273"></a>

## FRigSpaceHierarchy::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 102 · function

```
TArray<FRigSpace>::RangedForConstIteratorType FRigSpaceHierarchy::end() const
```

Возвращает результат Spaces.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Spaces.end()
```

<a id="sym-41274"></a>

## FRigSpaceHierarchy::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 104 · prototype

```
UE_API FRigSpace & FRigSpaceHierarchy::Add(const FName & InNewName,ERigSpaceType InSpaceType,const FName & InParentName,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0037.md#sym-36468)

<a id="sym-41275"></a>

## FRigSpaceHierarchy::FRigSpaceHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 107 · prototype

```
FRigSpaceHierarchy::FRigSpaceHierarchy(FRigSpaceHierarchy && InOther)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41276"></a>

## FRigSpaceHierarchy::FRigSpaceHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 108 · prototype

```
FRigSpaceHierarchy::FRigSpaceHierarchy(const FRigSpaceHierarchy & InOther)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41277"></a>

## FRigSpaceHierarchy::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 109 · prototype

```
FRigSpaceHierarchy & FRigSpaceHierarchy::operator =(FRigSpaceHierarchy && InOther)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-41278"></a>

## FRigSpaceHierarchy::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigSpaceHierarchy.h, строка 110 · prototype

```
FRigSpaceHierarchy & FRigSpaceHierarchy::operator =(const FRigSpaceHierarchy & InOther)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-41279"></a>

## UControlRigLayerInstance::AddControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 26 · prototype

```
UE_API void UControlRigLayerInstance::AddControlRigTrack(int32 ControlRigID,UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36479)

Комментарий исходника

```
ControlRig related support
```

<a id="sym-41280"></a>

## UControlRigLayerInstance::UpdateControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 27 · prototype

```
UE_API void UControlRigLayerInstance::UpdateControlRigTrack(int32 ControlRigID,float Weight,const FControlRigIOSettings & InputSettings,bool bExecute)
```

[Разбор связанной реализации](symbols-0037.md#sym-36481)

<a id="sym-41281"></a>

## UControlRigLayerInstance::RemoveControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 28 · prototype

```
UE_API void UControlRigLayerInstance::RemoveControlRigTrack(int32 ControlRigID)
```

[Разбор связанной реализации](symbols-0037.md#sym-36482)

<a id="sym-41282"></a>

## UControlRigLayerInstance::HasControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 29 · prototype

```
UE_API bool UControlRigLayerInstance::HasControlRigTrack(int32 ControlRigID)
```

[Разбор связанной реализации](symbols-0037.md#sym-36480)

<a id="sym-41283"></a>

## UControlRigLayerInstance::ResetControlRigTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 30 · prototype

```
UE_API void UControlRigLayerInstance::ResetControlRigTracks()
```

[Разбор связанной реализации](symbols-0037.md#sym-36483)

<a id="sym-41284"></a>

## UControlRigLayerInstance::AddAnimation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 33 · prototype

```
UE_API void UControlRigLayerInstance::AddAnimation(int32 SequenceId,UAnimSequenceBase * InAnimSequence)
```

[Разбор связанной реализации](symbols-0037.md#sym-36484)

Комментарий исходника

```
Sequencer AnimInstance Interface
```

<a id="sym-41285"></a>

## UControlRigLayerInstance::UpdateAnimTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 34 · prototype

```
UE_API void UControlRigLayerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-0037.md#sym-36472)

<a id="sym-41286"></a>

## UControlRigLayerInstance::UpdateAnimTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 35 · prototype

```
UE_API void UControlRigLayerInstance::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-0037.md#sym-36473)

<a id="sym-41287"></a>

## UControlRigLayerInstance::RemoveAnimation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 36 · prototype

```
UE_API void UControlRigLayerInstance::RemoveAnimation(int32 SequenceId)
```

[Разбор связанной реализации](symbols-0037.md#sym-36485)

<a id="sym-41288"></a>

## UControlRigLayerInstance::ConstructNodes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 39 · prototype

```
UE_API void UControlRigLayerInstance::ConstructNodes()
```

[Разбор связанной реализации](symbols-0037.md#sym-36474)

Комментарий исходника

```
Construct all nodes in this instance
```

<a id="sym-41289"></a>

## UControlRigLayerInstance::ResetNodes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 41 · prototype

```
UE_API void UControlRigLayerInstance::ResetNodes()
```

[Разбор связанной реализации](symbols-0037.md#sym-36475)

Комментарий исходника

```
Reset all nodes in this instance
```

<a id="sym-41290"></a>

## UControlRigLayerInstance::ResetPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 43 · prototype

```
UE_API void UControlRigLayerInstance::ResetPose()
```

[Разбор связанной реализации](symbols-0037.md#sym-36476)

Комментарий исходника

```
Reset the pose in this instance
```

<a id="sym-41291"></a>

## UControlRigLayerInstance::SavePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 45 · prototype

```
UE_API void UControlRigLayerInstance::SavePose()
```

[Разбор связанной реализации](symbols-0037.md#sym-36486)

Комментарий исходника

```
Saved the named pose to restore after
```

<a id="sym-41292"></a>

## UControlRigLayerInstance::GetFirstAvailableControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 48 · prototype

```
UE_API UControlRig * UControlRigLayerInstance::GetFirstAvailableControlRig() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36477)

Комментарий исходника

```
Return the first available control rig
```

<a id="sym-41293"></a>

## UControlRigLayerInstance::GetSourceAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 51 · prototype

```
UE_API UAnimInstance * UControlRigLayerInstance::GetSourceAnimInstance()
```

[Разбор связанной реализации](symbols-0037.md#sym-36487)

<a id="sym-41294"></a>

## UControlRigLayerInstance::SetSourceAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 52 · prototype

```
UE_API void UControlRigLayerInstance::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance)
```

[Разбор связанной реализации](symbols-0037.md#sym-36478)

<a id="sym-41295"></a>

## UControlRigLayerInstance::DoesSupportDifferentSourceAnimInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 53 · function

```
bool UControlRigLayerInstance::DoesSupportDifferentSourceAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-41296"></a>

## UControlRigLayerInstance::HandleObjectsReinstanced

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 56 · prototype

```
UE_API void UControlRigLayerInstance::HandleObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0037.md#sym-36488)

<a id="sym-41297"></a>

## UControlRigLayerInstance::CreateAnimInstanceProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 61 · prototype

```
UE_API FAnimInstanceProxy * UControlRigLayerInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36470)

Комментарий исходника

```
UAnimInstance interface
```

<a id="sym-41298"></a>

## UControlRigLayerInstance::NativeUpdateAnimation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigLayerInstance.h, строка 63 · prototype

```
UE_API void UControlRigLayerInstance::NativeUpdateAnimation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0037.md#sym-36471)

<a id="sym-41299"></a>

## FControlRigSequenceObjectReference::FControlRigSequenceObjectReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 21 · function

```
FControlRigSequenceObjectReference::FControlRigSequenceObjectReference()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-41300"></a>

## FControlRigSequenceObjectReference::Create

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 28 · prototype

```
FControlRigSequenceObjectReference FControlRigSequenceObjectReference::Create(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36570)

Комментарий исходника

```
Generates a new reference to an object within a given context.

@param InControlRig The ControlRig to create a reference for
```

<a id="sym-41301"></a>

## FControlRigSequenceObjectReference::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 33 · function

```
bool FControlRigSequenceObjectReference::IsValid() const
```

Возвращает результат ControlRigAssetReference.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ControlRigAssetReference.IsValid()
```

<a id="sym-41302"></a>

## operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 41 · function

```
bool operator ==(const FControlRigSequenceObjectReference & A,const FControlRigSequenceObjectReference & B)
```

Результат определяет оператор == для левого операнда A.ControlRigAssetReference и правого операнда B.ControlRigAssetReference.

AST · строки 41–44

```
43 Возвращает A.ControlRigAssetReference == B.ControlRigAssetReference
```

<a id="sym-41303"></a>

## FControlRigSequenceObjectReference::PostSerialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 46 · function

```
void FControlRigSequenceObjectReference::PostSerialize(const FArchive & Ar)
```

AST · строки 46–53

```
48 Если (ControlRigClass_DEPRECATED)
50   Вызывает ControlRigAssetReference.Set(ControlRigClass_DEPRECATED)
51   Записывает в ControlRigClass_DEPRECATED значение nullptr
```

<a id="sym-41304"></a>

## FControlRigSequenceObjectReferenceMap::HasBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 92 · prototype

```
bool FControlRigSequenceObjectReferenceMap::HasBinding(const FGuid & ObjectId) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36571)

Комментарий исходника

```
Check whether this map has a binding for the specified object id
@return true if this map contains a binding for the id, false otherwise
```

<a id="sym-41305"></a>

## FControlRigSequenceObjectReferenceMap::RemoveBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 99 · prototype

```
void FControlRigSequenceObjectReferenceMap::RemoveBinding(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0037.md#sym-36572)

Комментарий исходника

```
Remove a binding for the specified ID

@param ObjectId	The ID to remove
```

<a id="sym-41306"></a>

## FControlRigSequenceObjectReferenceMap::CreateBinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequenceObjectReference.h, строка 107 · prototype

```
void FControlRigSequenceObjectReferenceMap::CreateBinding(const FGuid & ObjectId,const FControlRigSequenceObjectReference & ObjectReference)
```

[Разбор связанной реализации](symbols-0037.md#sym-36573)

Комментарий исходника

```
Create a binding for the specified ID

@param ObjectId				The ID to associate the component with
@param ObjectReference	The component reference to bind
```

<a id="sym-41307"></a>

## FControlRigSequencerHelpers::GetInfoAndNumFloatChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 22 · prototype

```
UE_API TPair<const FChannelMapInfo *,int32> FControlRigSequencerHelpers::GetInfoAndNumFloatChannels(const UControlRig * InControlRig,const FName & InControlName,const UMovieSceneControlRigParameterSection * InSection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36574)

<a id="sym-41308"></a>

## FControlRigSequencerHelpers::GetFloatChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 27 · prototype

```
UE_API TArrayView<FMovieSceneFloatChannel * > FControlRigSequencerHelpers::GetFloatChannels(const UControlRig * InControlRig,const FName & InControlName,const UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36576)

<a id="sym-41309"></a>

## FControlRigSequencerHelpers::GetBoolChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 30 · prototype

```
UE_API TArrayView<FMovieSceneBoolChannel * > FControlRigSequencerHelpers::GetBoolChannels(const UControlRig * InControlRig,const FName & InControlName,const UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36577)

<a id="sym-41310"></a>

## FControlRigSequencerHelpers::GetByteChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 33 · prototype

```
UE_API TArrayView<FMovieSceneByteChannel * > FControlRigSequencerHelpers::GetByteChannels(const UControlRig * InControlRig,const FName & InControlName,const UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36578)

<a id="sym-41311"></a>

## FControlRigSequencerHelpers::GetIntegerChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 36 · prototype

```
UE_API TArrayView<FMovieSceneIntegerChannel * > FControlRigSequencerHelpers::GetIntegerChannels(const UControlRig * InControlRig,const FName & InControlName,const UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36579)

<a id="sym-41312"></a>

## FControlRigSequencerHelpers::FindControlRigTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/ControlRigSequencerHelpers.h, строка 39 · prototype

```
UE_API UMovieSceneControlRigParameterTrack * FControlRigSequencerHelpers::FindControlRigTrack(UMovieSceneSequence * InSequencer,const UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36580)

<a id="sym-41313"></a>

## UE::MovieScene::EncodeControlRigEntityID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigComponentTypes.h, строка 37 · function

```
uint32 UE::MovieScene::EncodeControlRigEntityID(int32 InIndex,EControlRigEntityType InType)
```

AST · строки 37–41

```
39 Вызывает check(InIndex >= 0 && InIndex < int32(0x00FFFFFF))
40 Возвращает static_cast<uint32>(InIndex) | (uint32(InType) << 24)
```

<a id="sym-41314"></a>

## UE::MovieScene::DecodeControlRigEntityID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigComponentTypes.h, строка 44 · function

```
void UE::MovieScene::DecodeControlRigEntityID(uint32 InEntityID,int32 & OutIndex,EControlRigEntityType & OutType)
```

AST · строки 44–48

```
46 Записывает в OutIndex значение static_cast<int32>(InEntityID & 0x00FFFFFF)
47 Записывает в OutType значение static_cast<EControlRigEntityType>(InEntityID >> 24)
```

<a id="sym-41315"></a>

## UE::MovieScene::FControlRigComponentTypes::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigComponentTypes.h, строка 89 · prototype

```
FControlRigComponentTypes * UE::MovieScene::FControlRigComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0037.md#sym-36581)

<a id="sym-41316"></a>

## UE::MovieScene::FControlRigComponentTypes::Destroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigComponentTypes.h, строка 90 · prototype

```
void UE::MovieScene::FControlRigComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36582)

<a id="sym-41317"></a>

## UE::MovieScene::FControlRigComponentTypes::FControlRigComponentTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigComponentTypes.h, строка 111 · prototype

```
UE::MovieScene::FControlRigComponentTypes::FControlRigComponentTypes()
```

[Разбор связанной реализации](symbols-0037.md#sym-36583)

<a id="sym-41318"></a>

## FMovieSceneControlRigInstanceData::GetScriptStructImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigInstanceData.h, строка 41 · function

```
UScriptStruct & FMovieSceneControlRigInstanceData::GetScriptStructImpl() const
```

Границы Ctags · строки 41–41

```
41 Возвращает *StaticStruct()
```

<a id="sym-41319"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 39 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 39–43

```
41 Операция — static_assert(!std::is_same_v<T, T>, "This type is not supported");
42 Возвращает EControlRigControlType::Num
```

<a id="sym-41320"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 45 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 45–45

```
45 Возвращает EControlRigControlType::Space
```

<a id="sym-41321"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 46 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 46–46

```
46 Возвращает EControlRigControlType::Parameter_Bool
```

<a id="sym-41322"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 47 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 47–47

```
47 Возвращает EControlRigControlType::Parameter_Enum
```

<a id="sym-41323"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 48 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 48–48

```
48 Возвращает EControlRigControlType::Parameter_Integer
```

<a id="sym-41324"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 49 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 49–49

```
49 Возвращает EControlRigControlType::Parameter_Scalar
```

<a id="sym-41325"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 50 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 50–50

```
50 Возвращает EControlRigControlType::Parameter_Vector
```

<a id="sym-41326"></a>

## UE::MovieScene::Private::ControlRigTypeFromNativeType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 51 · function

```
EControlRigControlType UE::MovieScene::Private::ControlRigTypeFromNativeType()
```

AST · строки 51–51

```
51 Возвращает EControlRigControlType::Parameter_Transform
```

<a id="sym-41327"></a>

## UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 79 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader(EControlRigControlType InType,EControlRigParameterBufferIndexStability IndexStability)
```

[Разбор связанной реализации](symbols-0037.md#sym-36586)

Комментарий исходника

```
Construct this header for a specific control type
```

<a id="sym-41328"></a>

## UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 84 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader(FControlRigParameterValueHeader && RHS)
```

[Разбор связанной реализации](symbols-0037.md#sym-36587)

Комментарий исходника

```
Move construction/assignment
```

<a id="sym-41329"></a>

## UE::MovieScene::FControlRigParameterValueHeader::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 85 · prototype

```
UE_API FControlRigParameterValueHeader & UE::MovieScene::FControlRigParameterValueHeader::operator =(FControlRigParameterValueHeader && RHS)
```

[Разбор связанной реализации](symbols-0037.md#sym-36588)

<a id="sym-41330"></a>

## UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 90 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValueHeader::FControlRigParameterValueHeader(const FControlRigParameterValueHeader & RHS)
```

[Разбор связанной реализации](symbols-0037.md#sym-36589)

Комментарий исходника

```
Copy construction/assignment
```

<a id="sym-41331"></a>

## UE::MovieScene::FControlRigParameterValueHeader::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 91 · prototype

```
UE_API FControlRigParameterValueHeader & UE::MovieScene::FControlRigParameterValueHeader::operator =(const FControlRigParameterValueHeader & RHS)
```

[Разбор связанной реализации](symbols-0037.md#sym-36590)

<a id="sym-41332"></a>

## UE::MovieScene::FControlRigParameterValueHeader::~FControlRigParameterValueHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 96 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValueHeader::~FControlRigParameterValueHeader()
```

[Разбор связанной реализации](symbols-0037.md#sym-36591)

Комментарий исходника

```
Destructor
```

<a id="sym-41333"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 98 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Reset()
```

[Разбор связанной реализации](symbols-0037.md#sym-36592)

<a id="sym-41334"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 99 · prototype

```
UE_API EControlRigControlType UE::MovieScene::FControlRigParameterValueHeader::GetType() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36593)

<a id="sym-41335"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 100 · prototype

```
UE_API int32 UE::MovieScene::FControlRigParameterValueHeader::Num() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36594)

<a id="sym-41336"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 101 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Apply(UControlRig * Rig) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36651)

<a id="sym-41337"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 102 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Apply(UControlRig * Rig,FName Name,int32 Index,const void * ParameterBuffer) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36650)

<a id="sym-41338"></a>

## UE::MovieScene::FControlRigParameterValueHeader::ApplyAndRemove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 103 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::ApplyAndRemove(UControlRig * Rig,FName InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36649)

<a id="sym-41339"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 105 · prototype

```
UE_API TArrayView<const FName> UE::MovieScene::FControlRigParameterValueHeader::GetNames() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36595)

<a id="sym-41340"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 107 · prototype

```
UE_API uint8 * UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36596)

<a id="sym-41341"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 109 · prototype

```
UE_API void * UE::MovieScene::FControlRigParameterValueHeader::GetParameter(int32 Index) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36597)

<a id="sym-41342"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 112 · function

```
const T * UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer() const
```

AST · строки 112–116

```
114 Вызывает check(Private::ControlRigTypeFromNativeType<T>() == Type)
115 Возвращает reinterpret_cast<const T*>(GetParameterBuffer())
```

<a id="sym-41343"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 119 · function

```
T * UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer()
```

AST · строки 119–123

```
121 Вызывает check(Private::ControlRigTypeFromNativeType<T>() == Type)
122 Возвращает reinterpret_cast<T*>(GetParameterBuffer())
```

<a id="sym-41344"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 126 · function

```
TArrayView<const T> UE::MovieScene::FControlRigParameterValueHeader::GetParameters() const
```

AST · строки 126–129

```
128 Возвращает TArrayView<const T>(GetParameterBuffer<T>(), NumElements)
```

<a id="sym-41345"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 132 · function

```
TArrayView<T> UE::MovieScene::FControlRigParameterValueHeader::GetParameters()
```

AST · строки 132–135

```
134 Возвращает TArrayView<T>(GetParameterBuffer<T>(), NumElements)
```

<a id="sym-41346"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Add_GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 137 · prototype

```
UE_API int32 UE::MovieScene::FControlRigParameterValueHeader::Add_GetIndex(FName InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36598)

<a id="sym-41347"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Add_GetPtr

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 139 · prototype

```
UE_API void * UE::MovieScene::FControlRigParameterValueHeader::Add_GetPtr(FName InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36599)

<a id="sym-41348"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 141 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Add(FName InName,const void * Value)
```

[Разбор связанной реализации](symbols-0037.md#sym-36600)

<a id="sym-41349"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 143 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Remove(FName InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36601)

<a id="sym-41350"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 145 · prototype

```
UE_API bool UE::MovieScene::FControlRigParameterValueHeader::Contains(FName InName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36602)

<a id="sym-41351"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 147 · prototype

```
UE_API int32 UE::MovieScene::FControlRigParameterValueHeader::Find(FName InName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36603)

<a id="sym-41352"></a>

## UE::MovieScene::FControlRigParameterValueHeader::OptimizeForLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 149 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::OptimizeForLookup()
```

[Разбор связанной реализации](symbols-0037.md#sym-36604)

<a id="sym-41353"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Resort

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 150 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Resort()
```

[Разбор связанной реализации](symbols-0037.md#sym-36605)

<a id="sym-41354"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetMutableNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 153 · prototype

```
UE_API TArrayView<FName> UE::MovieScene::FControlRigParameterValueHeader::GetMutableNames()
```

[Разбор связанной реализации](symbols-0037.md#sym-36606)

<a id="sym-41355"></a>

## UE::MovieScene::FControlRigParameterValueHeader::RemoveAt

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 154 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-0037.md#sym-36607)

<a id="sym-41356"></a>

## UE::MovieScene::FControlRigParameterValueHeader::InsertDefaulted

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 155 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::InsertDefaulted(FName Name,int32 Index)
```

[Разбор связанной реализации](symbols-0037.md#sym-36608)

<a id="sym-41357"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 156 · prototype

```
UE_API uint8 * UE::MovieScene::FControlRigParameterValueHeader::GetParameterBuffer(uint8 * BasePtr,uint16 Capacity,uint8 InAlignment)
```

[Разбор связанной реализации](symbols-0037.md#sym-36609)

<a id="sym-41358"></a>

## UE::MovieScene::FControlRigParameterValueHeader::GetParameterSize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 157 · prototype

```
UE_API size_t UE::MovieScene::FControlRigParameterValueHeader::GetParameterSize() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36610)

<a id="sym-41359"></a>

## UE::MovieScene::FControlRigParameterValueHeader::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 158 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValueHeader::Reserve(size_t NewCapacity)
```

[Разбор связанной реализации](symbols-0037.md#sym-36611)

<a id="sym-41360"></a>

## UE::MovieScene::FControlRigValueView::FControlRigValueView

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 180 · function

```
UE::MovieScene::FControlRigValueView::FControlRigValueView()
```

AST · строки 180–183

```
181 Инициализирует — : Value(nullptr) , Type(EControlRigControlType::Num)
183 Пустое тело функции.
```

<a id="sym-41361"></a>

## UE::MovieScene::FControlRigValueView::FControlRigValueView

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 184 · function

```
UE::MovieScene::FControlRigValueView::FControlRigValueView(void * InValue,EControlRigControlType InType)
```

AST · строки 184–187

```
185 Инициализирует — : Value(InValue) , Type(InType)
187 Пустое тело функции.
```

<a id="sym-41362"></a>

## UE::MovieScene::FControlRigValueView::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 192 · function

```
UE::MovieScene::FControlRigValueView::operator bool() const
```

Границы Ctags · строки 192–195

```
194 Возвращает Value && Type != EControlRigControlType::Num
```

<a id="sym-41363"></a>

## UE::MovieScene::FControlRigValueView::Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 201 · function

```
T * UE::MovieScene::FControlRigValueView::Cast() const
```

AST · строки 201–208

```
203 Если (Type == Private::ControlRigTypeFromNativeType<T>())
205   Возвращает static_cast<T*>(Value)
207 Возвращает nullptr
```

<a id="sym-41364"></a>

## UE::MovieScene::FControlRigValueView::GetType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 213 · function

```
EControlRigControlType UE::MovieScene::FControlRigValueView::GetType() const
```

AST · строки 213–217

```
215 Вызывает check(*this)
216 Возвращает Type
```

<a id="sym-41365"></a>

## UE::MovieScene::FControlRigParameterValues::FControlRigParameterValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 231 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValues::FControlRigParameterValues(EControlRigParameterBufferIndexStability IndexStability)
```

[Разбор связанной реализации](symbols-0037.md#sym-36612)

<a id="sym-41366"></a>

## UE::MovieScene::FControlRigParameterValues::GetHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 233 · prototype

```
UE_API FControlRigParameterValueHeader & UE::MovieScene::FControlRigParameterValues::GetHeader(EControlRigControlType InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36613)

<a id="sym-41367"></a>

## UE::MovieScene::FControlRigParameterValues::GetHeader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 234 · prototype

```
UE_API const FControlRigParameterValueHeader & UE::MovieScene::FControlRigParameterValues::GetHeader(EControlRigControlType InType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36614)

<a id="sym-41368"></a>

## UE::MovieScene::FControlRigParameterValues::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 238 · function

```
T * UE::MovieScene::FControlRigParameterValues::Add(FName InName)
```

AST · строки 238–242

```
240 Объявляет — FControlRigParameterValueHeader& Header = GetHeader(Private::ControlRigTypeFromNativeType<T>());
241 Возвращает static_cast<T*>(Header.Add_GetPtr(InName))
```

<a id="sym-41369"></a>

## UE::MovieScene::FControlRigParameterValues::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 245 · function

```
void UE::MovieScene::FControlRigParameterValues::Add(FName InName,T && InValue)
```

AST · строки 245–249

```
247 Операция — using DecayedType = std::decay_t<T>;
248 Записывает в *Add<DecayedType>(InName) значение Forward<T>(InValue)
```

<a id="sym-41370"></a>

## UE::MovieScene::FControlRigParameterValues::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 251 · function

```
const T * UE::MovieScene::FControlRigParameterValues::Find(FName InName) const
```

AST · строки 251–260

```
253 Объявляет — const FControlRigParameterValueHeader& Header = GetHeader(Private::ControlRigTypeFromNativeType<T>());
254 Объявляет — const int32 Index = Header.Find(InName);
255 Если (Index != INDEX_NONE)
257   Возвращает &Header.GetParameters<T>()[Index]
259 Возвращает nullptr
```

<a id="sym-41371"></a>

## UE::MovieScene::FControlRigParameterValues::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 263 · function

```
bool UE::MovieScene::FControlRigParameterValues::Find(FName InName,T & OutValue) const
```

AST · строки 263–273

```
265 Объявляет — const FControlRigParameterValueHeader& Header = GetHeader(Private::ControlRigTypeFromNativeType<T>());
266 Объявляет — const int32 Index = Header.Find(InName);
267 Если (Index != INDEX_NONE)
269   Записывает в OutValue значение Header.GetParameters<T>()[Index]
270   Возвращает true
272 Возвращает false
```

<a id="sym-41372"></a>

## UE::MovieScene::FControlRigParameterValues::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 275 · prototype

```
UE_API FControlRigValueView UE::MovieScene::FControlRigParameterValues::Find(FName Name) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36625)

<a id="sym-41373"></a>

## UE::MovieScene::FControlRigParameterValues::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 276 · prototype

```
UE_API FControlRigValueView UE::MovieScene::FControlRigParameterValues::Find(FName Name,EControlRigControlType ControlRigType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36626)

<a id="sym-41374"></a>

## UE::MovieScene::FControlRigParameterValues::FindParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 277 · prototype

```
UE_API FControlRigValueView UE::MovieScene::FControlRigParameterValues::FindParameter(FName Name) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36627)

<a id="sym-41375"></a>

## UE::MovieScene::FControlRigParameterValues::~FControlRigParameterValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 279 · prototype

```
UE_API UE::MovieScene::FControlRigParameterValues::~FControlRigParameterValues()
```

[Разбор связанной реализации](symbols-0037.md#sym-36615)

<a id="sym-41376"></a>

## UE::MovieScene::FControlRigParameterValues::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 281 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::CopyFrom(const FControlRigParameterValues & Other,FName ControlName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36622)

<a id="sym-41377"></a>

## UE::MovieScene::FControlRigParameterValues::AddCurrentValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 283 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::AddCurrentValue(UControlRig * Rig,FRigControlElement * ControlElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36620)

<a id="sym-41378"></a>

## UE::MovieScene::FControlRigParameterValues::ApplyTo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 285 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::ApplyTo(UControlRig * Rig) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36623)

<a id="sym-41379"></a>

## UE::MovieScene::FControlRigParameterValues::ApplyAndRemove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 287 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::ApplyAndRemove(UControlRig * Rig,FName Name)
```

[Разбор связанной реализации](symbols-0037.md#sym-36619)

<a id="sym-41380"></a>

## UE::MovieScene::FControlRigParameterValues::PopulateFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 289 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::PopulateFrom(UControlRig * Rig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36624)

<a id="sym-41381"></a>

## UE::MovieScene::FControlRigParameterValues::InitializeParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 291 · prototype

```
UE_API bool UE::MovieScene::FControlRigParameterValues::InitializeParameters(UControlRig * Rig,FPreAnimatedControlRigParameterStorage & Storage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36618)

<a id="sym-41382"></a>

## UE::MovieScene::FControlRigParameterValues::OptimizeForLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 293 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::OptimizeForLookup()
```

[Разбор связанной реализации](symbols-0037.md#sym-36616)

<a id="sym-41383"></a>

## UE::MovieScene::FControlRigParameterValues::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 295 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterValues::Reset()
```

[Разбор связанной реализации](symbols-0037.md#sym-36617)

<a id="sym-41384"></a>

## UE::MovieScene::FAccumulatedControlEntryIndex::FAccumulatedControlEntryIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 305 · function

```
UE::MovieScene::FAccumulatedControlEntryIndex::FAccumulatedControlEntryIndex()
```

AST · строки 305–305

```
305 Инициализирует — : EntryIndex(uint16(-1)), AccumulatorIndex(uint16(-1))
305 Пустое тело функции.
```

<a id="sym-41385"></a>

## UE::MovieScene::FAccumulatedControlEntryIndex::FAccumulatedControlEntryIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 306 · function

```
UE::MovieScene::FAccumulatedControlEntryIndex::FAccumulatedControlEntryIndex(uint16 InEntryIndex,uint16 InAccumulatorIndex,EControlRigControlType InControlType)
```

AST · строки 306–310

```
307 Инициализирует — : EntryIndex(InEntryIndex) , AccumulatorIndex(InAccumulatorIndex) , ControlType(InControlType)
310 Пустое тело функции.
```

<a id="sym-41386"></a>

## UE::MovieScene::FAccumulatedControlEntryIndex::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 312 · function

```
bool UE::MovieScene::FAccumulatedControlEntryIndex::IsValid() const
```

AST · строки 312–315

```
314 Возвращает (EntryIndex != (uint16(-1)) && AccumulatorIndex != (uint16(-1)))
```

<a id="sym-41387"></a>

## UE::MovieScene::FControlRigParameterBuffer::FControlRigParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 324 · prototype

```
UE_API UE::MovieScene::FControlRigParameterBuffer::FControlRigParameterBuffer(UControlRig * InRig,EControlRigParameterBufferIndexStability IndexStability)
```

[Разбор связанной реализации](symbols-0037.md#sym-36628)

<a id="sym-41388"></a>

## UE::MovieScene::FControlRigParameterBuffer::AddCurrentValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 329 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterBuffer::AddCurrentValue(UControlRig * Rig,FRigControlElement * ControlElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-41389"></a>

## UE::MovieScene::FControlRigParameterBuffer::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 331 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterBuffer::Apply() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36653)

<a id="sym-41390"></a>

## UE::MovieScene::FControlRigParameterBuffer::Populate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 332 · prototype

```
UE_API void UE::MovieScene::FControlRigParameterBuffer::Populate()
```

[Разбор связанной реализации](symbols-0037.md#sym-36652)

<a id="sym-41391"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 338 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Apply() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36640)

<a id="sym-41392"></a>

## UE::MovieScene::FAccumulatedControlRigValues::FindControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 340 · prototype

```
UControlRig * UE::MovieScene::FAccumulatedControlRigValues::FindControlRig(FAccumulatedControlEntryIndex Entry) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36634)

<a id="sym-41393"></a>

## UE::MovieScene::FAccumulatedControlRigValues::FindControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 341 · prototype

```
UControlRig * UE::MovieScene::FAccumulatedControlRigValues::FindControlRig(UMovieSceneControlRigParameterTrack * Track) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36635)

<a id="sym-41394"></a>

## UE::MovieScene::FAccumulatedControlRigValues::FindParameterBuffer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 342 · prototype

```
const FControlRigParameterBuffer * UE::MovieScene::FAccumulatedControlRigValues::FindParameterBuffer(UMovieSceneControlRigParameterTrack * Track) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36636)

<a id="sym-41395"></a>

## UE::MovieScene::FAccumulatedControlRigValues::DoesEntryExistForTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 344 · prototype

```
bool UE::MovieScene::FAccumulatedControlRigValues::DoesEntryExistForTrack(UMovieSceneControlRigParameterTrack * Track)
```

[Разбор связанной реализации](symbols-0037.md#sym-36637)

<a id="sym-41396"></a>

## UE::MovieScene::FAccumulatedControlRigValues::InitializeRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 345 · prototype

```
int32 UE::MovieScene::FAccumulatedControlRigValues::InitializeRig(UMovieSceneControlRigParameterTrack * Track,UControlRig * InRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36632)

<a id="sym-41397"></a>

## UE::MovieScene::FAccumulatedControlRigValues::MarkAsActive

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 346 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::MarkAsActive(int32 Index)
```

[Разбор связанной реализации](symbols-0037.md#sym-36631)

<a id="sym-41398"></a>

## UE::MovieScene::FAccumulatedControlRigValues::AllocateEntryIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 348 · prototype

```
FAccumulatedControlEntryIndex UE::MovieScene::FAccumulatedControlRigValues::AllocateEntryIndex(UMovieSceneControlRigParameterTrack * Track,FName Name,EControlRigControlType Type)
```

[Разбор связанной реализации](symbols-0037.md#sym-36638)

<a id="sym-41399"></a>

## UE::MovieScene::FAccumulatedControlRigValues::InitializeParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 350 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::InitializeParameters(FPreAnimatedControlRigParameterStorage & Storage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36629)

<a id="sym-41400"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 352 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,FMovieSceneControlRigSpaceBaseKey InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36642)

<a id="sym-41401"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 353 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,bool InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36643)

<a id="sym-41402"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 354 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,uint8 InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36644)

<a id="sym-41403"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 355 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,int32 InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36645)

<a id="sym-41404"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 356 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,float InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36646)

<a id="sym-41405"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 357 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,FVector3f InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36647)

<a id="sym-41406"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Store

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 358 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Store(FAccumulatedControlEntryIndex Entry,FEulerTransform InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36648)

<a id="sym-41407"></a>

## UE::MovieScene::FAccumulatedControlRigValues::Compact

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 360 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::Compact()
```

[Разбор связанной реализации](symbols-0037.md#sym-36630)

<a id="sym-41408"></a>

## UE::MovieScene::FAccumulatedControlRigValues::PrimeForInstantiation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 362 · prototype

```
void UE::MovieScene::FAccumulatedControlRigValues::PrimeForInstantiation()
```

[Разбор связанной реализации](symbols-0037.md#sym-36639)

<a id="sym-41409"></a>

## UE::MovieScene::FAccumulatedControlRigValues::FEntry::FEntry

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 368 · prototype

```
UE::MovieScene::FAccumulatedControlRigValues::FEntry::FEntry(UMovieSceneControlRigParameterTrack * InTrack,UControlRig * InRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36633)

<a id="sym-41410"></a>

## UE::MovieScene::FAccumulatedControlRigValues::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterBuffer.h, строка 374 · prototype

```
void * UE::MovieScene::FAccumulatedControlRigValues::GetData(FAccumulatedControlEntryIndex Entry)
```

[Разбор связанной реализации](symbols-0037.md#sym-36641)

<a id="sym-41411"></a>

## UE::MovieScene::FControlRigChannelMetaData::FControlRigChannelMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 39 · prototype

```
UE::MovieScene::FControlRigChannelMetaData::FControlRigChannelMetaData()
```

[Разбор связанной реализации](symbols-0037.md#sym-36655)

<a id="sym-41412"></a>

## UE::MovieScene::FControlRigChannelMetaData::FControlRigChannelMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 40 · prototype

```
UE::MovieScene::FControlRigChannelMetaData::FControlRigChannelMetaData(EControlRigControlType InType,FName InControlName,int32 InIndexWithinControl,uint32 InEntitySystemID)
```

[Разбор связанной реализации](symbols-0037.md#sym-36656)

<a id="sym-41413"></a>

## UE::MovieScene::FControlRigChannelMetaData::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 42 · prototype

```
UE::MovieScene::FControlRigChannelMetaData::operator bool() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36657)

<a id="sym-41414"></a>

## UE::MovieScene::FControlRigChannelMetaData::GetType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 44 · function

```
EControlRigControlType UE::MovieScene::FControlRigChannelMetaData::GetType() const
```

AST · строки 44–48

```
46 Вызывает check((bool)*this)
47 Возвращает Type
```

<a id="sym-41415"></a>

## UE::MovieScene::FControlRigChannelMetaData::GetControlName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 50 · function

```
FName UE::MovieScene::FControlRigChannelMetaData::GetControlName() const
```

AST · строки 50–53

```
52 Возвращает ControlName
```

<a id="sym-41416"></a>

## UE::MovieScene::FControlRigChannelMetaData::GetChannelIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 55 · function

```
int32 UE::MovieScene::FControlRigChannelMetaData::GetChannelIndex() const
```

AST · строки 55–58

```
57 Возвращает IndexWithinControl
```

<a id="sym-41417"></a>

## UE::MovieScene::FControlRigChannelMetaData::GetEntitySystemID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 60 · function

```
uint32 UE::MovieScene::FControlRigChannelMetaData::GetEntitySystemID() const
```

AST · строки 60–63

```
62 Возвращает EntitySystemID
```

<a id="sym-41418"></a>

## FControlRigBindingHelper::BindToSequencerInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 76 · prototype

```
UE_API bool FControlRigBindingHelper::BindToSequencerInstance(UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36886)

<a id="sym-41419"></a>

## FControlRigBindingHelper::UnBindFromSequencerInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 77 · prototype

```
UE_API void FControlRigBindingHelper::UnBindFromSequencerInstance(UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36887)

<a id="sym-41420"></a>

## FEnumParameterNameAndValue::FEnumParameterNameAndValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 82 · function

```
FEnumParameterNameAndValue::FEnumParameterNameAndValue(FName InParameterName,uint8 InValue)
```

AST · строки 82–86

```
84 Записывает в ParameterName значение InParameterName
85 Записывает в Value значение InValue
```

<a id="sym-41421"></a>

## FIntegerParameterNameAndValue::FIntegerParameterNameAndValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 95 · function

```
FIntegerParameterNameAndValue::FIntegerParameterNameAndValue(FName InParameterName,int32 InValue)
```

AST · строки 95–99

```
97 Записывает в ParameterName значение InParameterName
98 Записывает в Value значение InValue
```

<a id="sym-41422"></a>

## FEnumParameterNameAndCurve::FEnumParameterNameAndCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 111 · function

```
GENERATED_USTRUCT_BODY () FEnumParameterNameAndCurve::FEnumParameterNameAndCurve()
```

AST · строки 111–112

```
112 Пустое тело функции.
```

<a id="sym-41423"></a>

## FEnumParameterNameAndCurve::FEnumParameterNameAndCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 114 · function

```
FEnumParameterNameAndCurve::FEnumParameterNameAndCurve(FName InParameterName)
```

AST · строки 114–116

```
115 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
116 Пустое тело функции.
```

<a id="sym-41424"></a>

## FIntegerParameterNameAndCurve::FIntegerParameterNameAndCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 127 · function

```
GENERATED_USTRUCT_BODY () FIntegerParameterNameAndCurve::FIntegerParameterNameAndCurve()
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-41425"></a>

## FIntegerParameterNameAndCurve::FIntegerParameterNameAndCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 130 · function

```
FIntegerParameterNameAndCurve::FIntegerParameterNameAndCurve(FName InParameterName)
```

AST · строки 130–132

```
131 Инициализирует — : FBaseParameterNameAndValue(InParameterName)
132 Пустое тело функции.
```

<a id="sym-41426"></a>

## FSpaceControlNameAndChannel::FSpaceControlNameAndChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 143 · function

```
GENERATED_USTRUCT_BODY () FSpaceControlNameAndChannel::FSpaceControlNameAndChannel()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-41427"></a>

## FSpaceControlNameAndChannel::FSpaceControlNameAndChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 144 · function

```
FSpaceControlNameAndChannel::FSpaceControlNameAndChannel(FName InControlName)
```

AST · строки 144–144

```
144 Инициализирует — : ControlName(InControlName)
144 Пустое тело функции.
```

<a id="sym-41428"></a>

## FChannelMapInfo::FChannelMapInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 186 · prototype

```
GENERATED_USTRUCT_BODY () FChannelMapInfo::FChannelMapInfo()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41429"></a>

## FChannelMapInfo::FChannelMapInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 188 · function

```
FChannelMapInfo::FChannelMapInfo(int32 InControlIndex,int32 InTotalChannelIndex,int32 InChannelIndex,int32 InParentControlIndex=INDEX_NONE,FName InChannelTypeName=NAME_None,int32 InMaskIndex=INDEX_NONE,int32 InCategoryIndex=INDEX_NONE)
```

AST · строки 188–190

```
189 Инициализирует — : ControlIndex(InControlIndex),TotalChannelIndex(InTotalChannelIndex), ChannelIndex(InChannelIndex), ParentControlIndex(InParentControlIndex), ChannelTypeName(InChannelTypeName),MaskIndex(InMaskIndex),CategoryIndex(InCategoryIndex)
190 Пустое тело функции.
```

<a id="sym-41430"></a>

## UMovieSceneControlRigParameterSection::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 231 · prototype

```
UMovieSceneControlRigParameterSection::DECLARE_MULTICAST_DELEGATE_ThreeParams(FSpaceChannelAddedEvent,UMovieSceneControlRigParameterSection *,const FName &,FMovieSceneControlRigSpaceChannel *)
```

Явное объявление · строки 231–231

```
Объявляет многоадресный делегат. Аргументы объявления — (FSpaceChannelAddedEvent,UMovieSceneControlRigParameterSection *,const FName &,FMovieSceneControlRigSpaceChannel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-41431"></a>

## UMovieSceneControlRigParameterSection::AddEnumParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 233 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddEnumParameterKey(FName InParameterName,FFrameNumber InTime,uint8 InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36810)

<a id="sym-41432"></a>

## UMovieSceneControlRigParameterSection::AddIntegerParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 234 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddIntegerParameterKey(FName InParameterName,FFrameNumber InTime,int32 InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36811)

<a id="sym-41433"></a>

## UMovieSceneControlRigParameterSection::RemoveEnumParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 236 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::RemoveEnumParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36812)

<a id="sym-41434"></a>

## UMovieSceneControlRigParameterSection::RemoveIntegerParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 237 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::RemoveIntegerParameter(FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36813)

<a id="sym-41435"></a>

## UMovieSceneControlRigParameterSection::GetEnumParameterNamesAndCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 239 · prototype

```
UE_API TArray<FEnumParameterNameAndCurve> & UMovieSceneControlRigParameterSection::GetEnumParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-0037.md#sym-36814)

<a id="sym-41436"></a>

## UMovieSceneControlRigParameterSection::GetEnumParameterNamesAndCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 240 · prototype

```
UE_API const TArray<FEnumParameterNameAndCurve> & UMovieSceneControlRigParameterSection::GetEnumParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36815)

<a id="sym-41437"></a>

## UMovieSceneControlRigParameterSection::GetIntegerParameterNamesAndCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 242 · prototype

```
UE_API TArray<FIntegerParameterNameAndCurve> & UMovieSceneControlRigParameterSection::GetIntegerParameterNamesAndCurves()
```

[Разбор связанной реализации](symbols-0037.md#sym-36816)

<a id="sym-41438"></a>

## UMovieSceneControlRigParameterSection::GetIntegerParameterNamesAndCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 243 · prototype

```
UE_API const TArray<FIntegerParameterNameAndCurve> & UMovieSceneControlRigParameterSection::GetIntegerParameterNamesAndCurves() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36817)

<a id="sym-41439"></a>

## UMovieSceneControlRigParameterSection::FixRotationWinding

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 245 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::FixRotationWinding(const FName & ControlName,FFrameNumber StartFrame,FFrameNumber EndFrame)
```

[Разбор связанной реализации](symbols-0037.md#sym-36802)

<a id="sym-41440"></a>

## UMovieSceneControlRigParameterSection::OptimizeSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 246 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::OptimizeSection(const FName & ControlName,const FKeyDataOptimizationParams & InParams)
```

[Разбор связанной реализации](symbols-0037.md#sym-36803)

<a id="sym-41441"></a>

## UMovieSceneControlRigParameterSection::AutoSetTangents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 247 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AutoSetTangents(const FName & ControlName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36804)

<a id="sym-41442"></a>

## UMovieSceneControlRigParameterSection::GetSpaceChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 249 · prototype

```
UE_API TArray<FSpaceControlNameAndChannel> & UMovieSceneControlRigParameterSection::GetSpaceChannels()
```

[Разбор связанной реализации](symbols-0037.md#sym-36763)

<a id="sym-41443"></a>

## UMovieSceneControlRigParameterSection::GetSpaceChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 250 · prototype

```
UE_API const TArray<FSpaceControlNameAndChannel> & UMovieSceneControlRigParameterSection::GetSpaceChannels() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36764)

<a id="sym-41444"></a>

## UMovieSceneControlRigParameterSection::FindControlNameFromSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 251 · prototype

```
UE_API FName UMovieSceneControlRigParameterSection::FindControlNameFromSpaceChannel(const FMovieSceneControlRigSpaceChannel * SpaceChannel) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36735)

<a id="sym-41445"></a>

## UMovieSceneControlRigParameterSection::SpaceChannelAdded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 253 · function

```
FSpaceChannelAddedEvent & UMovieSceneControlRigParameterSection::SpaceChannelAdded()
```

Границы Ctags · строки 253–253

```
253 Возвращает OnSpaceChannelAdded
```

<a id="sym-41446"></a>

## UMovieSceneControlRigParameterSection::FindControlNameFromConstraintChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 255 · prototype

```
UE_API const FName & UMovieSceneControlRigParameterSection::FindControlNameFromConstraintChannel(const FMovieSceneConstraintChannel * InConstraintChannel) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36760)

<a id="sym-41447"></a>

## UMovieSceneControlRigParameterSection::ForEachParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 257 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ForEachParameter(TFunction<void (FBaseParameterNameAndValue *)> InCallback)
```

[Разбор связанной реализации](symbols-0037.md#sym-36761)

<a id="sym-41448"></a>

## UMovieSceneControlRigParameterSection::ForEachParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 258 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ForEachParameter(TOptional<ERigControlType> InControlType,TFunction<void (FBaseParameterNameAndValue *)> InCallback)
```

[Разбор связанной реализации](symbols-0037.md#sym-36762)

<a id="sym-41449"></a>

## UMovieSceneControlRigParameterSection::ForEachParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 261 · function

```
void UMovieSceneControlRigParameterSection::ForEachParameter(TArray<T> & InParameterArray,TFunction<void (FBaseParameterNameAndValue *)> InCallback)
```

AST · строки 261–271

```
263 Если (!InCallback)
265   Завершает вызов без значения
267 Перебор — for(T& Parameter : InParameterArray)
269   Вызывает InCallback(&Parameter)
```

<a id="sym-41450"></a>

## UMovieSceneControlRigParameterSection::ChangeControlRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 273 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ChangeControlRotationOrder(const FName & InControlName,const TOptional<EEulerRotationOrder> & CurrentOrder,const TOptional<EEulerRotationOrder> & NewOrder,EMovieSceneKeyInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0037.md#sym-36795)

<a id="sym-41451"></a>

## UMovieSceneControlRigParameterSection::ImportEntityImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 276 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0037.md#sym-36835)

<a id="sym-41452"></a>

## UMovieSceneControlRigParameterSection::PopulateEvaluationFieldImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 277 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0037.md#sym-36837)

<a id="sym-41453"></a>

## UMovieSceneControlRigParameterSection::RenameParameterName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 281 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::RenameParameterName(const FName & OldParameterName,const FName & NewParameterName,TOptional<ERigControlType> ControlType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36785)

<a id="sym-41454"></a>

## UMovieSceneControlRigParameterSection::CopyVectorParameterCurvesToTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 283 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::CopyVectorParameterCurvesToTransform(const FName & InControlName,ERigControlType InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36745)

Комментарий исходника

```
Copy existing internal vector parameter of Position/Rotator/Scale type to a transform parameter type
```

<a id="sym-41455"></a>

## UMovieSceneControlRigParameterSection::OnControlRigEditorSettingChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 286 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::OnControlRigEditorSettingChanged(UObject * InSettingsChanged,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0037.md#sym-36787)

<a id="sym-41456"></a>

## UMovieSceneControlRigParameterSection::BindEditorDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 293 · prototype

```
void UMovieSceneControlRigParameterSection::BindEditorDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36788)

<a id="sym-41457"></a>

## UMovieSceneControlRigParameterSection::UnbindEditorDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 294 · prototype

```
void UMovieSceneControlRigParameterSection::UnbindEditorDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36789)

<a id="sym-41458"></a>

## UMovieSceneControlRigParameterSection::UMovieSceneControlRigParameterSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 361 · prototype

```
UE_API UMovieSceneControlRigParameterSection::UMovieSceneControlRigParameterSection()
```

[Разбор связанной реализации](symbols-0037.md#sym-36705)

<a id="sym-41459"></a>

## UMovieSceneControlRigParameterSection::SetBlendType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 364 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::SetBlendType(EMovieSceneBlendType InBlendType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36711)

Комментарий исходника

```
UMovieSceneSection virtuals
```

<a id="sym-41460"></a>

## UMovieSceneControlRigParameterSection::GetImplicitObjectOwner

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 365 · prototype

```
UE_API UObject * UMovieSceneControlRigParameterSection::GetImplicitObjectOwner()
```

[Разбор связанной реализации](symbols-0037.md#sym-36834)

<a id="sym-41461"></a>

## UMovieSceneControlRigParameterSection::CacheChannelProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 366 · prototype

```
UE_API EMovieSceneChannelProxyType UMovieSceneControlRigParameterSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36771)

<a id="sym-41462"></a>

## UMovieSceneControlRigParameterSection::GetTimeWarp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 367 · prototype

```
UE_API FMovieSceneTimeWarpVariant * UMovieSceneControlRigParameterSection::GetTimeWarp()
```

[Разбор связанной реализации](symbols-0037.md#sym-36709)

<a id="sym-41463"></a>

## UMovieSceneControlRigParameterSection::HasTimeWarp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 368 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasTimeWarp() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36710)

<a id="sym-41464"></a>

## UMovieSceneControlRigParameterSection::HasConstraintChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 375 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasConstraintChannel(const FGuid & InConstraintName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36748)

Комментарий исходника

```
Whether it has that channel
```

<a id="sym-41465"></a>

## UMovieSceneControlRigParameterSection::GetConstraintChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 380 · prototype

```
UE_API FConstraintAndActiveChannel * UMovieSceneControlRigParameterSection::GetConstraintChannel(const FGuid & InConstraintID)
```

[Разбор связанной реализации](symbols-0037.md#sym-36750)

Комментарий исходника

```
Get constraint with that name
```

<a id="sym-41466"></a>

## UMovieSceneControlRigParameterSection::AddConstraintChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 385 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddConstraintChannel(UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-0037.md#sym-36755)

Комментарий исходника

```
Add Constraint channel
```

<a id="sym-41467"></a>

## UMovieSceneControlRigParameterSection::RemoveConstraintChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 390 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::RemoveConstraintChannel(const UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-0037.md#sym-36756)

Комментарий исходника

```
Remove Constraint channel
```

<a id="sym-41468"></a>

## UMovieSceneControlRigParameterSection::GetConstraintsChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 395 · prototype

```
UE_API TArray<FConstraintAndActiveChannel> & UMovieSceneControlRigParameterSection::GetConstraintsChannels()
```

[Разбор связанной реализации](symbols-0037.md#sym-36758)

Комментарий исходника

```
Get a reference to the channels
```

<a id="sym-41469"></a>

## UMovieSceneControlRigParameterSection::GetConstraintsChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 400 · prototype

```
UE_API const TArray<FConstraintAndActiveChannel> & UMovieSceneControlRigParameterSection::GetConstraintsChannels() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36759)

Комментарий исходника

```
Get a const reference to the channels
```

<a id="sym-41470"></a>

## UMovieSceneControlRigParameterSection::ReplaceConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 405 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ReplaceConstraint(const FName InConstraintName,UTickableConstraint * InConstraint)
```

[Разбор связанной реализации](symbols-0037.md#sym-36752)

Комментарий исходника

```
Replace the constraint with the specified name with the new one
```

<a id="sym-41471"></a>

## UMovieSceneControlRigParameterSection::OnConstraintsChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 410 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::OnConstraintsChanged()
```

[Разбор связанной реализации](symbols-0037.md#sym-36754)

Комментарий исходника

```
What to do if the constraint object has been changed, for example by an undo or redo.
```

<a id="sym-41472"></a>

## UMovieSceneControlRigParameterSection::RecordControlRigKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 414 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::RecordControlRigKey(FFrameNumber FrameNumber,bool bSetDefault,EMovieSceneKeyInterpolation InInterpMode,bool bOntoSelectedControls=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36806)

Комментарий исходника

```
Function to save control rig key when recording.
```

<a id="sym-41473"></a>

## UMovieSceneControlRigParameterSection::LoadAnimSequenceIntoThisSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 436 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::LoadAnimSequenceIntoThisSection(UAnimSequence * Sequence,const FFrameNumber & SequenceStart,UMovieScene * MovieScene,UObject * BoundObject,const FLoadAnimSequenceData & LoadData,EMovieSceneKeyInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0037.md#sym-36809)

Комментарий исходника

```
Function to load an Anim Sequence into this section. It will automatically resize to the section size.
Will return false if fails or is canceled
```

<a id="sym-41474"></a>

## UMovieSceneControlRigParameterSection::FillControlNameMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 439 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::FillControlNameMask(bool bValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36799)

<a id="sym-41475"></a>

## UMovieSceneControlRigParameterSection::SetControlNameMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 441 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::SetControlNameMask(const FName & Name,bool bValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36800)

<a id="sym-41476"></a>

## UMovieSceneControlRigParameterSection::GetControlNameMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 443 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::GetControlNameMask(const FName & Name) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36801)

<a id="sym-41477"></a>

## UMovieSceneControlRigParameterSection::GetActiveCategoryIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 450 · prototype

```
UE_API int32 UMovieSceneControlRigParameterSection::GetActiveCategoryIndex(FName ControlName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36822)

Комментарий исходника

```
This function returns the active category index of the control, based upon what controls are active/masked or not
If itself is masked it returns INDEX_NONE
```

<a id="sym-41478"></a>

## UMovieSceneControlRigParameterSection::GetTransformMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 454 · function

```
FMovieSceneTransformMask UMovieSceneControlRigParameterSection::GetTransformMask() const
```

AST · строки 454–457

```
456 Возвращает TransformMask
```

<a id="sym-41479"></a>

## UMovieSceneControlRigParameterSection::SetTransformMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 462 · function

```
void UMovieSceneControlRigParameterSection::SetTransformMask(FMovieSceneTransformMask NewMask)
```

AST · строки 462–466

```
464 Записывает в TransformMask значение NewMask
465 Вызывает ReconstructChannelProxy()
```

<a id="sym-41480"></a>

## UMovieSceneControlRigParameterSection::DeleteTimeWarp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 468 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::DeleteTimeWarp()
```

[Разбор связанной реализации](symbols-0037.md#sym-36833)

<a id="sym-41481"></a>

## UMovieSceneControlRigParameterSection::RecreateWithThisControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 473 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::RecreateWithThisControlRig(UControlRig * InControlRig,bool bSetDefault)
```

[Разбор связанной реализации](symbols-0037.md#sym-36790)

Комментарий исходника

```
Recreate with this Control Rig
```

<a id="sym-41482"></a>

## UMovieSceneControlRigParameterSection::SetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 476 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::SetControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36793)

Комментарий исходника

```
Set the control rig for this section
```

<a id="sym-41483"></a>

## UMovieSceneControlRigParameterSection::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 479 · prototype

```
UE_API UControlRig * UMovieSceneControlRigParameterSection::GetControlRig() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36820)

Комментарий исходника

```
Get the control rig for this section, by default in non-game world
```

<a id="sym-41484"></a>

## UMovieSceneControlRigParameterSection::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 482 · prototype

```
UE_API UControlRig * UMovieSceneControlRigParameterSection::GetControlRig(UWorld * InGameWorld,UObject * InBoundObject) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36821)

Комментарий исходника

```
Get the control rig for this section - given a gameworld and an optional bound object (pass nullptr to auto-determine)
```

<a id="sym-41485"></a>

## UMovieSceneControlRigParameterSection::SetDoNotKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 485 · function

```
void UMovieSceneControlRigParameterSection::SetDoNotKey(bool bIn) const
```

Выполняет присваивание bDoNotKey из bIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–485

```
485 Записывает в bDoNotKey значение bIn
```

<a id="sym-41486"></a>

## UMovieSceneControlRigParameterSection::GetDoNotKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 487 · function

```
bool UMovieSceneControlRigParameterSection::GetDoNotKey() const
```

AST · строки 487–487

```
487 Возвращает bDoNotKey
```

<a id="sym-41487"></a>

## UMovieSceneControlRigParameterSection::HasScalarParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 490 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasScalarParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36725)

Комментарий исходника

```
Whether or not this section has scalar
```

<a id="sym-41488"></a>

## UMovieSceneControlRigParameterSection::HasBoolParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 493 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasBoolParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36726)

Комментарий исходника

```
Whether or not this section has bool
```

<a id="sym-41489"></a>

## UMovieSceneControlRigParameterSection::HasEnumParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 496 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasEnumParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36727)

Комментарий исходника

```
Whether or not this section has enum
```

<a id="sym-41490"></a>

## UMovieSceneControlRigParameterSection::HasIntegerParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 499 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasIntegerParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36728)

Комментарий исходника

```
Whether or not this section has int
```

<a id="sym-41491"></a>

## UMovieSceneControlRigParameterSection::HasVector2DParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 502 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasVector2DParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36729)

Комментарий исходника

```
Whether or not this section has scalar
```

<a id="sym-41492"></a>

## UMovieSceneControlRigParameterSection::HasVectorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 505 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasVectorParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36730)

Комментарий исходника

```
Whether or not this section has scalar
```

<a id="sym-41493"></a>

## UMovieSceneControlRigParameterSection::HasColorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 508 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasColorParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36731)

Комментарий исходника

```
Whether or not this section has scalar
```

<a id="sym-41494"></a>

## UMovieSceneControlRigParameterSection::HasTransformParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 511 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasTransformParameter(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36732)

Комментарий исходника

```
Whether or not this section has scalar
```

<a id="sym-41495"></a>

## UMovieSceneControlRigParameterSection::HasSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 514 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::HasSpaceChannel(FName InParameterName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36733)

Комментарий исходника

```
Whether or not this section has space
```

<a id="sym-41496"></a>

## UMovieSceneControlRigParameterSection::GetSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 517 · prototype

```
UE_API FSpaceControlNameAndChannel * UMovieSceneControlRigParameterSection::GetSpaceChannel(FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36734)

Комментарий исходника

```
Get The Space Channel for the Control
```

<a id="sym-41497"></a>

## UMovieSceneControlRigParameterSection::AddScalarParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 520 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddScalarParameter(FName InParameterName,TOptional<float> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36737)

Комментарий исходника

```
Adds specified scalar parameter.
```

<a id="sym-41498"></a>

## UMovieSceneControlRigParameterSection::AddBoolParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 523 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddBoolParameter(FName InParameterName,TOptional<bool> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36738)

Комментарий исходника

```
Adds specified bool parameter.
```

<a id="sym-41499"></a>

## UMovieSceneControlRigParameterSection::AddEnumParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 526 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddEnumParameter(FName InParameterName,UEnum * Enum,TOptional<uint8> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36739)

Комментарий исходника

```
Adds specified enum parameter.
```

<a id="sym-41500"></a>

## UMovieSceneControlRigParameterSection::AddIntegerParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 529 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddIntegerParameter(FName InParameterName,TOptional<int32> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36740)

Комментарий исходника

```
Adds specified int parameter.
```

<a id="sym-41501"></a>

## UMovieSceneControlRigParameterSection::AddVectorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 532 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddVectorParameter(FName InParameterName,TOptional<FVector> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36742)

Комментарий исходника

```
Adds a a key for a specific vector parameter.
```

<a id="sym-41502"></a>

## UMovieSceneControlRigParameterSection::AddVector2DParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 535 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddVector2DParameter(FName InParameterName,TOptional<FVector2D> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36741)

Комментарий исходника

```
Adds a a key for a specific vector2D parameter.
```

<a id="sym-41503"></a>

## UMovieSceneControlRigParameterSection::AddColorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 538 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddColorParameter(FName InParameterName,TOptional<FLinearColor> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36743)

Комментарий исходника

```
Adds a a key for a specific color parameter.
```

<a id="sym-41504"></a>

## UMovieSceneControlRigParameterSection::AddTransformParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 541 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddTransformParameter(FName InParameterName,TOptional<FEulerTransform> DefaultValue,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36744)

Комментарий исходника

```
Adds a a key for a specific transform parameter
```

<a id="sym-41505"></a>

## UMovieSceneControlRigParameterSection::AddSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 544 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::AddSpaceChannel(FName InControlName,bool bReconstructChannel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36747)

Комментарий исходника

```
Add Space Parameter for a specified Control, no Default since that is Parent space
```

<a id="sym-41506"></a>

## UMovieSceneControlRigParameterSection::ClearAllParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 547 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ClearAllParameters()
```

[Разбор связанной реализации](symbols-0037.md#sym-36818)

Комментарий исходника

```
Clear Everything Out
```

<a id="sym-41507"></a>

## UMovieSceneControlRigParameterSection::EvaluateScalarParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 550 · prototype

```
UE_API TOptional<float> UMovieSceneControlRigParameterSection::EvaluateScalarParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36823)

Комментарий исходника

```
Evaluates specified scalar parameter. Will not get set if not found
```

<a id="sym-41508"></a>

## UMovieSceneControlRigParameterSection::EvaluateBoolParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 553 · prototype

```
UE_API TOptional<bool> UMovieSceneControlRigParameterSection::EvaluateBoolParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36824)

Комментарий исходника

```
Evaluates specified bool parameter. Will not get set if not found
```

<a id="sym-41509"></a>

## UMovieSceneControlRigParameterSection::EvaluateEnumParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 556 · prototype

```
UE_API TOptional<uint8> UMovieSceneControlRigParameterSection::EvaluateEnumParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36825)

Комментарий исходника

```
Evaluates specified enum parameter. Will not get set if not found
```

<a id="sym-41510"></a>

## UMovieSceneControlRigParameterSection::EvaluateIntegerParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 559 · prototype

```
UE_API TOptional<int32> UMovieSceneControlRigParameterSection::EvaluateIntegerParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36826)

Комментарий исходника

```
Evaluates specified int parameter. Will not get set if not found
```

<a id="sym-41511"></a>

## UMovieSceneControlRigParameterSection::EvaluateVectorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 562 · prototype

```
UE_API TOptional<FVector> UMovieSceneControlRigParameterSection::EvaluateVectorParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36827)

Комментарий исходника

```
Evaluates a a key for a specific vector parameter. Will not get set if not found
```

<a id="sym-41512"></a>

## UMovieSceneControlRigParameterSection::EvaluateVector2DParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 565 · prototype

```
UE_API TOptional<FVector2D> UMovieSceneControlRigParameterSection::EvaluateVector2DParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36828)

Комментарий исходника

```
Evaluates a a key for a specific vector2D parameter. Will not get set if not found
```

<a id="sym-41513"></a>

## UMovieSceneControlRigParameterSection::EvaluateColorParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 568 · prototype

```
UE_API TOptional<FLinearColor> UMovieSceneControlRigParameterSection::EvaluateColorParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36829)

Комментарий исходника

```
Evaluates a a key for a specific color parameter. Will not get set if not found
```

<a id="sym-41514"></a>

## UMovieSceneControlRigParameterSection::EvaluateTransformParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 571 · prototype

```
UE_API TOptional<FEulerTransform> UMovieSceneControlRigParameterSection::EvaluateTransformParameter(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36830)

Комментарий исходника

```
Evaluates a a key for a specific transform parameter. Will not get set if not found
```

<a id="sym-41515"></a>

## UMovieSceneControlRigParameterSection::EvaluateSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 575 · prototype

```
UE_API TOptional<FMovieSceneControlRigSpaceBaseKey> UMovieSceneControlRigParameterSection::EvaluateSpaceChannel(const FFrameTime & InTime,FName InParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36831)

Комментарий исходника

```
Evaluates a a key for a specific space parameter. Will not get set if not found
```

<a id="sym-41516"></a>

## UMovieSceneControlRigParameterSection::KeyZeroValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 578 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::KeyZeroValue(FFrameNumber InFrame,EMovieSceneKeyInterpolation DefaultInterpolation,bool bSelected)
```

[Разбор связанной реализации](symbols-0037.md#sym-36783)

Комментарий исходника

```
Key Zero Values on all or just selected controls in these section at the specified time
```

<a id="sym-41517"></a>

## UMovieSceneControlRigParameterSection::KeyWeightValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 581 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::KeyWeightValue(FFrameNumber InFrame,EMovieSceneKeyInterpolation DefaultInterpolation,float InVal)
```

[Разбор связанной реализации](symbols-0037.md#sym-36784)

Комментарий исходника

```
Key the Weights to the specified value
```

<a id="sym-41518"></a>

## UMovieSceneControlRigParameterSection::RemoveAllKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 584 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::RemoveAllKeys(bool bIncludeSpaceKeys)
```

[Разбор связанной реализации](symbols-0037.md#sym-36819)

Комментарий исходника

```
Remove All Keys, but maybe not space keys if bIncludeSpaceKeys is false
```

<a id="sym-41519"></a>

## UMovieSceneControlRigParameterSection::CanCreateSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 587 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::CanCreateSpaceChannel(FName InControlName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36746)

Комментарий исходника

```
Whether or not create a space channel for a particular control
```

<a id="sym-41520"></a>

## UMovieSceneControlRigParameterSection::RemapTime

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 590 · prototype

```
UE_API FFrameTime UMovieSceneControlRigParameterSection::RemapTime(const FFrameTime & InFrameTime) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36832)

Комментарий исходника

```
Perform any time warping or anything else to remap current time
```

<a id="sym-41521"></a>

## UMovieSceneControlRigParameterSection::GetFloatInterrogationKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 596 · prototype

```
UE_API FMovieSceneInterrogationKey UMovieSceneControlRigParameterSection::GetFloatInterrogationKey()
```

[Разбор связанной реализации](symbols-0037.md#sym-36777)

Комментарий исходника

```
Access the interrogation key for control rig data
```

<a id="sym-41522"></a>

## UMovieSceneControlRigParameterSection::GetVector2DInterrogationKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 597 · prototype

```
UE_API FMovieSceneInterrogationKey UMovieSceneControlRigParameterSection::GetVector2DInterrogationKey()
```

[Разбор связанной реализации](symbols-0037.md#sym-36778)

<a id="sym-41523"></a>

## UMovieSceneControlRigParameterSection::GetVector4InterrogationKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 598 · prototype

```
UE_API FMovieSceneInterrogationKey UMovieSceneControlRigParameterSection::GetVector4InterrogationKey()
```

[Разбор связанной реализации](symbols-0037.md#sym-36780)

<a id="sym-41524"></a>

## UMovieSceneControlRigParameterSection::GetVectorInterrogationKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 599 · prototype

```
UE_API FMovieSceneInterrogationKey UMovieSceneControlRigParameterSection::GetVectorInterrogationKey()
```

[Разбор связанной реализации](symbols-0037.md#sym-36779)

<a id="sym-41525"></a>

## UMovieSceneControlRigParameterSection::GetTransformInterrogationKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 600 · prototype

```
UE_API FMovieSceneInterrogationKey UMovieSceneControlRigParameterSection::GetTransformInterrogationKey()
```

[Разбор связанной реализации](symbols-0037.md#sym-36781)

<a id="sym-41526"></a>

## UMovieSceneControlRigParameterSection::GetChannelMetaData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 608 · prototype

```
UE_API UE::MovieScene::FControlRigChannelMetaData UMovieSceneControlRigParameterSection::GetChannelMetaData(const FMovieSceneChannel * Channel) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36776)

Комментарий исходника

```
Retrieve meta-data pertaining to a given channel ptr including the control it animates and its index within the control.

@param Channel A pointer to a channel
@return The channel's meta-data. Must be checked for validity before use
```

<a id="sym-41527"></a>

## UMovieSceneControlRigParameterSection::ReconstructChannelProxy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 610 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ReconstructChannelProxy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36768)

<a id="sym-41528"></a>

## UMovieSceneControlRigParameterSection::GetTotalWeightValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 611 · prototype

```
UE_API float UMovieSceneControlRigParameterSection::GetTotalWeightValue(FFrameTime InTime) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36782)

<a id="sym-41529"></a>

## UMovieSceneControlRigParameterSection::ConvertMaskArrayToNameSet

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 615 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::ConvertMaskArrayToNameSet()
```

[Разбор связанной реализации](symbols-0037.md#sym-36798)

<a id="sym-41530"></a>

## UMovieSceneControlRigParameterSection::MaskOutIfThereAreMaskedControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 616 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::MaskOutIfThereAreMaskedControls(const FName & InControlName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36736)

<a id="sym-41531"></a>

## UMovieSceneControlRigParameterSection::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 619 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::BeginDestroy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36712)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-41532"></a>

## UMovieSceneControlRigParameterSection::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 620 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36713)

<a id="sym-41533"></a>

## UMovieSceneControlRigParameterSection::PostEditImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 621 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::PostEditImport()
```

[Разбор связанной реализации](symbols-0037.md#sym-36719)

<a id="sym-41534"></a>

## UMovieSceneControlRigParameterSection::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 622 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::PostLoad()
```

[Разбор связанной реализации](symbols-0037.md#sym-36720)

<a id="sym-41535"></a>

## UMovieSceneControlRigParameterSection::OnBindingIDsUpdated

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 623 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::OnBindingIDsUpdated(const TMap<UE::MovieScene::FFixedObjectBindingID,UE::MovieScene::FFixedObjectBindingID> & OldFixedToNewFixedMap,FMovieSceneSequenceID LocalSequenceID,TSharedRef<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36706)

<a id="sym-41536"></a>

## UMovieSceneControlRigParameterSection::GetReferencedBindings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 624 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::GetReferencedBindings(TArray<FGuid> & OutBindings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36707)

<a id="sym-41537"></a>

## UMovieSceneControlRigParameterSection::PreSave

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 625 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0037.md#sym-36708)

<a id="sym-41538"></a>

## UMovieSceneControlRigParameterSection::IsBlendingHandledExternally

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 626 · function

```
bool UMovieSceneControlRigParameterSection::IsBlendingHandledExternally() const
```

AST · строки 626–629

```
628 Возвращает BlendType.Get() == EMovieSceneBlendType::Absolute
```

<a id="sym-41539"></a>

## UMovieSceneControlRigParameterSection::PostDuplicate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 632 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0037.md#sym-36714)

<a id="sym-41540"></a>

## UMovieSceneControlRigParameterSection::PostTransacted

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 633 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0037.md#sym-36715)

<a id="sym-41541"></a>

## UMovieSceneControlRigParameterSection::HandleOverrideAssetsChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 636 · prototype

```
void UMovieSceneControlRigParameterSection::HandleOverrideAssetsChanged(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36716)

<a id="sym-41542"></a>

## UMovieSceneControlRigParameterSection::HandleOverrideAssetChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 637 · prototype

```
void UMovieSceneControlRigParameterSection::HandleOverrideAssetChanged(const UControlRigOverrideAsset * InOverrideAsset)
```

[Разбор связанной реализации](symbols-0037.md#sym-36718)

<a id="sym-41543"></a>

## UMovieSceneControlRigParameterSection::UpdateOverrideAssetDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 638 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::UpdateOverrideAssetDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36717)

<a id="sym-41544"></a>

## UMovieSceneControlRigParameterSection::PostLoadConstraintChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 642 · prototype

```
void UMovieSceneControlRigParameterSection::PostLoadConstraintChannels()
```

[Разбор связанной реализации](symbols-0037.md#sym-36721)

<a id="sym-41545"></a>

## UMovieSceneControlRigParameterSection::IsDifferentThanLastControlsUsedToReconstruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 657 · prototype

```
UE_API bool UMovieSceneControlRigParameterSection::IsDifferentThanLastControlsUsedToReconstruct(const TArray<FRigControlElement * > & NewControls) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36766)

Комментарий исходника

```
Returns true if NewControls differs from the last controls used to reconstruct (hash comparison).
```

<a id="sym-41546"></a>

## UMovieSceneControlRigParameterSection::GetLastControlsHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 661 · function

```
uint32 UMovieSceneControlRigParameterSection::GetLastControlsHash() const
```

AST · строки 661–661

```
661 Возвращает LastControlsHash
```

<a id="sym-41547"></a>

## UMovieSceneControlRigParameterSection::StoreLastControlsUsedToReconstruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 664 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::StoreLastControlsUsedToReconstruct(const TArray<FRigControlElement * > & NewControls)
```

[Разбор связанной реализации](symbols-0037.md#sym-36767)

<a id="sym-41548"></a>

## UMovieSceneControlRigParameterSection::ComputeControlsHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 667 · prototype

```
uint32 UMovieSceneControlRigParameterSection::ComputeControlsHash(const TArray<FRigControlElement * > & Controls)
```

[Разбор связанной реализации](symbols-0037.md#sym-36765)

Комментарий исходника

```
Computes a hash from an array of control elements (name + type).
```

<a id="sym-41549"></a>

## UMovieSceneControlRigParameterSection::HACK_CheckForDupParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 679 · function

```
bool UMovieSceneControlRigParameterSection::HACK_CheckForDupParameters(TArray<T> & InParameterArray)
```

AST · строки 679–695

```
681 Объявляет — TSet<FName> ExistingNames;
682 Объявляет — TArray<int32> IndicesToRemove;
683 Перебор — for (T& Parameter : InParameterArray)
685   Если (ExistingNames.Contains(Parameter.ParameterName))
687     Возвращает true
689   Иначе
691     Вызывает ExistingNames.Add(Parameter.ParameterName)
694 Возвращает false
```

<a id="sym-41550"></a>

## UMovieSceneControlRigParameterSection::HACK_CleanForEachParameter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 699 · function

```
bool UMovieSceneControlRigParameterSection::HACK_CleanForEachParameter(TArray<T> & InParameterArray)
```

AST · строки 699–721

```
701 Объявляет — TSet<FName> ExistingNames;
702 Объявляет — int32 Index = 0;
703 Объявляет — TArray<int32> IndicesToRemove;
704 Перебор — for (T& Parameter : InParameterArray)
706   Если (ExistingNames.Contains(Parameter.ParameterName))
708     Вызывает IndicesToRemove.Insert(Index,0)
710   Иначе
712     Вызывает ExistingNames.Add(Parameter.ParameterName)
714   Операция — ++Index
716 Перебор — for (int32 RemoveIndex : IndicesToRemove)
718   Вызывает InParameterArray.RemoveAt(RemoveIndex)
720 Возвращает IndicesToRemove.Num() > 0
```

<a id="sym-41551"></a>

## UMovieSceneControlRigParameterSection::HACK_FixMultipleParamsWithSameName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterSection.h, строка 722 · prototype

```
UE_API void UMovieSceneControlRigParameterSection::HACK_FixMultipleParamsWithSameName()
```

[Разбор связанной реализации](symbols-0037.md#sym-36770)

<a id="sym-41552"></a>

## FMovieSceneControlRigParameterTemplate::FMovieSceneControlRigParameterTemplate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 19 · function

```
FMovieSceneControlRigParameterTemplate::FMovieSceneControlRigParameterTemplate()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-41553"></a>

## FMovieSceneControlRigParameterTemplate::FMovieSceneControlRigParameterTemplate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 20 · prototype

```
FMovieSceneControlRigParameterTemplate::FMovieSceneControlRigParameterTemplate(const UMovieSceneControlRigParameterSection & Section,const UMovieSceneControlRigParameterTrack & Track)
```

[Разбор связанной реализации](symbols-0037.md#sym-36911)

<a id="sym-41554"></a>

## FMovieSceneControlRigParameterTemplate::GetAnimTypeID

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 21 · prototype

```
FMovieSceneAnimTypeID FMovieSceneControlRigParameterTemplate::GetAnimTypeID()
```

[Разбор связанной реализации](symbols-0037.md#sym-36930)

<a id="sym-41555"></a>

## FMovieSceneControlRigParameterTemplate::GetScriptStructImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 30 · function

```
UScriptStruct & FMovieSceneControlRigParameterTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 30–30

```
30 Возвращает *StaticStruct()
```

<a id="sym-41556"></a>

## FMovieSceneControlRigParameterTemplate::Evaluate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 31 · prototype

```
void FMovieSceneControlRigParameterTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36928)

<a id="sym-41557"></a>

## FMovieSceneControlRigParameterTemplate::Interrogate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 32 · prototype

```
void FMovieSceneControlRigParameterTemplate::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & Container,UObject * BindingOverride) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36932)

<a id="sym-41558"></a>

## FMovieSceneControlRigParameterTemplate::EvaluateCurvesWithMasks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTemplate.h, строка 35 · prototype

```
void FMovieSceneControlRigParameterTemplate::EvaluateCurvesWithMasks(const FMovieSceneContext & Context,struct FEvaluatedControlRigParameterSectionChannelMasks & InMasks,FEvaluatedControlRigParameterSectionValues & Values) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36929)

<a id="sym-41559"></a>

## FControlRotationOrder::FControlRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 28 · prototype

```
UE_API FControlRotationOrder::FControlRotationOrder()
```

[Разбор связанной реализации](symbols-0037.md#sym-36935)

<a id="sym-41560"></a>

## UMovieSceneControlRigParameterTrack::ShouldUseLegacyTemplate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 55 · prototype

```
bool UMovieSceneControlRigParameterTrack::ShouldUseLegacyTemplate()
```

[Разбор связанной реализации](symbols-0037.md#sym-36933)

<a id="sym-41561"></a>

## UMovieSceneControlRigParameterTrack::ShouldCacheLegacyTemplate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 56 · prototype

```
bool UMovieSceneControlRigParameterTrack::ShouldCacheLegacyTemplate()
```

[Разбор связанной реализации](symbols-0037.md#sym-36934)

<a id="sym-41562"></a>

## UMovieSceneControlRigParameterTrack::CreateTemplateForSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 59 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneControlRigParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36938)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-41563"></a>

## UMovieSceneControlRigParameterTrack::SupportsType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 60 · prototype

```
bool UMovieSceneControlRigParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36939)

<a id="sym-41564"></a>

## UMovieSceneControlRigParameterTrack::CreateNewSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 61 · prototype

```
UMovieSceneSection * UMovieSceneControlRigParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0037.md#sym-36946)

<a id="sym-41565"></a>

## UMovieSceneControlRigParameterTrack::RemoveAllAnimationData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 62 · prototype

```
void UMovieSceneControlRigParameterTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0037.md#sym-36952)

<a id="sym-41566"></a>

## UMovieSceneControlRigParameterTrack::HasSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 63 · prototype

```
bool UMovieSceneControlRigParameterTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36953)

<a id="sym-41567"></a>

## UMovieSceneControlRigParameterTrack::AddSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 64 · prototype

```
void UMovieSceneControlRigParameterTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0037.md#sym-36954)

<a id="sym-41568"></a>

## UMovieSceneControlRigParameterTrack::RemoveSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 65 · prototype

```
void UMovieSceneControlRigParameterTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0037.md#sym-36955)

<a id="sym-41569"></a>

## UMovieSceneControlRigParameterTrack::RemoveSectionAt

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 66 · prototype

```
void UMovieSceneControlRigParameterTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0037.md#sym-36956)

<a id="sym-41570"></a>

## UMovieSceneControlRigParameterTrack::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 67 · prototype

```
bool UMovieSceneControlRigParameterTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36957)

<a id="sym-41571"></a>

## UMovieSceneControlRigParameterTrack::GetAllSections

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 68 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneControlRigParameterTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36958)

<a id="sym-41572"></a>

## UMovieSceneControlRigParameterTrack::GetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 69 · function

```
FName UMovieSceneControlRigParameterTrack::GetTrackName() const
```

AST · строки 69–69

```
69 Возвращает TrackName
```

<a id="sym-41573"></a>

## UMovieSceneControlRigParameterTrack::OnRemovedFromMovieSceneImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 70 · prototype

```
void UMovieSceneControlRigParameterTrack::OnRemovedFromMovieSceneImpl()
```

[Разбор связанной реализации](symbols-0037.md#sym-36959)

<a id="sym-41574"></a>

## UMovieSceneControlRigParameterTrack::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 73 · prototype

```
void UMovieSceneControlRigParameterTrack::PostLoad()
```

[Разбор связанной реализации](symbols-0037.md#sym-36973)

Комментарий исходника

```
UObject
```

<a id="sym-41575"></a>

## UMovieSceneControlRigParameterTrack::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 74 · prototype

```
void UMovieSceneControlRigParameterTrack::BeginDestroy()
```

[Разбор связанной реализации](symbols-0037.md#sym-36937)

<a id="sym-41576"></a>

## UMovieSceneControlRigParameterTrack::DeclareConstructClasses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 76 · prototype

```
void UMovieSceneControlRigParameterTrack::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0037.md#sym-36987)

<a id="sym-41577"></a>

## UMovieSceneControlRigParameterTrack::PostEditImport

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 78 · prototype

```
void UMovieSceneControlRigParameterTrack::PostEditImport()
```

[Разбор связанной реализации](symbols-0037.md#sym-36992)

<a id="sym-41578"></a>

## UMovieSceneControlRigParameterTrack::GetDefaultDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 80 · prototype

```
FText UMovieSceneControlRigParameterTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36960)

<a id="sym-41579"></a>

## UMovieSceneControlRigParameterTrack::GetNodeAndChannelMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 84 · prototype

```
TArray<FRigControlFBXNodeAndChannels> * UMovieSceneControlRigParameterTrack::GetNodeAndChannelMappings(UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0038.md#sym-37013)

Комментарий исходника

```
INodeAndMappingsInterface
```

<a id="sym-41580"></a>

## UMovieSceneControlRigParameterTrack::GetSelectedNodes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 85 · prototype

```
void UMovieSceneControlRigParameterTrack::GetSelectedNodes(TArray<FName> & OutSelectedNodes)
```

[Разбор связанной реализации](symbols-0038.md#sym-37003)

<a id="sym-41581"></a>

## UMovieSceneControlRigParameterTrack::GetFbxCurveDataFromChannelMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 87 · prototype

```
bool UMovieSceneControlRigParameterTrack::GetFbxCurveDataFromChannelMetadata(const FMovieSceneChannelMetaData & MetaData,FControlRigFbxCurveData & OutCurveData)
```

[Разбор связанной реализации](symbols-0038.md#sym-37006)

<a id="sym-41582"></a>

## UMovieSceneControlRigParameterTrack::BindControlRigDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 90 · prototype

```
void UMovieSceneControlRigParameterTrack::BindControlRigDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36980)

<a id="sym-41583"></a>

## UMovieSceneControlRigParameterTrack::UnbindControlRigDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 92 · prototype

```
void UMovieSceneControlRigParameterTrack::UnbindControlRigDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36981)

<a id="sym-41584"></a>

## UMovieSceneControlRigParameterTrack::BindGameWorldControlRigDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 93 · prototype

```
void UMovieSceneControlRigParameterTrack::BindGameWorldControlRigDelegates(UControlRig * GameWorldControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36982)

<a id="sym-41585"></a>

## UMovieSceneControlRigParameterTrack::UnbindGameWorldControlRigDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 94 · prototype

```
void UMovieSceneControlRigParameterTrack::UnbindGameWorldControlRigDelegates(UControlRig * GameWorldControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36983)

<a id="sym-41586"></a>

## UMovieSceneControlRigParameterTrack::HandleOnPreConstruct_AnyThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 97 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleOnPreConstruct_AnyThread(UControlRig * Subject,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36984)

Комментарий исходника

```
UControlRig Delegates
```

<a id="sym-41587"></a>

## UMovieSceneControlRigParameterTrack::HandleOnPostConstructed_GameThread

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 98 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleOnPostConstructed_GameThread()
```

[Разбор связанной реализации](symbols-0037.md#sym-36985)

<a id="sym-41588"></a>

## UMovieSceneControlRigParameterTrack::HandleOnPostConstructed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 99 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleOnPostConstructed(UControlRig * Subject,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36986)

<a id="sym-41589"></a>

## UMovieSceneControlRigParameterTrack::BindPIEDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 103 · prototype

```
void UMovieSceneControlRigParameterTrack::BindPIEDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36988)

<a id="sym-41590"></a>

## UMovieSceneControlRigParameterTrack::UnbindPIEDelegates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 104 · prototype

```
void UMovieSceneControlRigParameterTrack::UnbindPIEDelegates()
```

[Разбор связанной реализации](symbols-0037.md#sym-36989)

<a id="sym-41591"></a>

## UMovieSceneControlRigParameterTrack::HandlePackageDone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 105 · prototype

```
void UMovieSceneControlRigParameterTrack::HandlePackageDone(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-0037.md#sym-36990)

<a id="sym-41592"></a>

## UMovieSceneControlRigParameterTrack::HandleControlRigPackageDone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 107 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleControlRigPackageDone(URigVMHost * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36991)

Комментарий исходника

```
control Rigs are ready only after its package is fully end-loaded
```

<a id="sym-41593"></a>

## UMovieSceneControlRigParameterTrack::CreateControlRigSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 112 · prototype

```
UMovieSceneSection * UMovieSceneControlRigParameterTrack::CreateControlRigSection(FFrameNumber StartTime,UControlRig * InControlRig,bool bInOwnsControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36961)

Комментарий исходника

```
Add a section at that start time
```

<a id="sym-41594"></a>

## UMovieSceneControlRigParameterTrack::ReplaceControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 114 · prototype

```
void UMovieSceneControlRigParameterTrack::ReplaceControlRig(UControlRig * NewControlRig,bool RecreateChannels)
```

[Разбор связанной реализации](symbols-0037.md#sym-36995)

<a id="sym-41595"></a>

## UMovieSceneControlRigParameterTrack::RenameParameterName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 116 · prototype

```
void UMovieSceneControlRigParameterTrack::RenameParameterName(const FName & OldParameterName,const FName & NewParameterName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36993)

<a id="sym-41596"></a>

## UMovieSceneControlRigParameterTrack::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 119 · function

```
UControlRig * UMovieSceneControlRigParameterTrack::GetControlRig() const
```

AST · строки 119–119

```
119 Возвращает ControlRig
```

<a id="sym-41597"></a>

## UMovieSceneControlRigParameterTrack::FindAllSections

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 127 · prototype

```
TArray<UMovieSceneSection *,TInlineAllocator<4>> UMovieSceneControlRigParameterTrack::FindAllSections(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0037.md#sym-36962)

Комментарий исходника

```
Find all sections at the current time.

@param Time  The Time relative to the owning movie scene where the section should be
@Return All sections at that time
```

<a id="sym-41598"></a>

## UMovieSceneControlRigParameterTrack::FindSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 135 · prototype

```
class:UMovieSceneSection * UMovieSceneControlRigParameterTrack::FindSection(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0037.md#sym-36963)

Комментарий исходника

```
Finds a section at the current time.

@param Time The time relative to the owning movie scene where the section should be
@return The found section.
```

<a id="sym-41599"></a>

## UMovieSceneControlRigParameterTrack::FindOrExtendSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 144 · prototype

```
class:UMovieSceneSection * UMovieSceneControlRigParameterTrack::FindOrExtendSection(FFrameNumber Time,float & OutWeight)
```

[Разбор связанной реализации](symbols-0037.md#sym-36964)

Комментарий исходника

```
Finds a section at the current time or extends an existing one

@param Time The time relative to the owning movie scene where the section should be
@param OutWeight The weight of the section if found
@return The found section.
```

<a id="sym-41600"></a>

## UMovieSceneControlRigParameterTrack::FindOrAddSection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 153 · prototype

```
class:UMovieSceneSection * UMovieSceneControlRigParameterTrack::FindOrAddSection(FFrameNumber Time,bool & bSectionAdded)
```

[Разбор связанной реализации](symbols-0037.md#sym-36965)

Комментарий исходника

```
Finds a section at the current time.

@param Time The time relative to the owning movie scene where the section should be
@param bSectionAdded Whether a section was added or not
@return The found section, or the new section.
```

<a id="sym-41601"></a>

## UMovieSceneControlRigParameterTrack::SetSectionToKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 161 · prototype

```
void UMovieSceneControlRigParameterTrack::SetSectionToKey(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0037.md#sym-36969)

<a id="sym-41602"></a>

## UMovieSceneControlRigParameterTrack::GetSectionToKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 167 · prototype

```
UMovieSceneSection * UMovieSceneControlRigParameterTrack::GetSectionToKey() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36971)

Комментарий исходника

```
Finds a section we want to key and receive globally changed values.
@return The Section that changes.
```

<a id="sym-41603"></a>

## UMovieSceneControlRigParameterTrack::GetSectionsToKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 173 · prototype

```
TArray<TWeakObjectPtr<UMovieSceneSection>> UMovieSceneControlRigParameterTrack::GetSectionsToKey() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36966)

Комментарий исходника

```
Get multiple sections to key
@return multiple sections to key
```

<a id="sym-41604"></a>

## UMovieSceneControlRigParameterTrack::GetSectionToKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 178 · prototype

```
UMovieSceneSection * UMovieSceneControlRigParameterTrack::GetSectionToKey(const FName & InControlName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36967)

Комментарий исходника

```
Control rig supports per control sections to key needed for anim layer workflows
```

<a id="sym-41605"></a>

## UMovieSceneControlRigParameterTrack::SetSectionToKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 179 · prototype

```
void UMovieSceneControlRigParameterTrack::SetSectionToKey(UMovieSceneSection * InSection,const FName & inControlName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36968)

<a id="sym-41606"></a>

## UMovieSceneControlRigParameterTrack::SetTrackName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 181 · function

```
void UMovieSceneControlRigParameterTrack::SetTrackName(FName InName)
```

Выполняет присваивание TrackName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в TrackName значение InName
```

<a id="sym-41607"></a>

## UMovieSceneControlRigParameterTrack::SpaceChannelAdded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 183 · function

```
UMovieSceneControlRigParameterSection::FSpaceChannelAddedEvent & UMovieSceneControlRigParameterTrack::SpaceChannelAdded()
```

Границы Ctags · строки 183–183

```
183 Возвращает OnSpaceChannelAdded
```

<a id="sym-41608"></a>

## UMovieSceneControlRigParameterTrack::ConstraintChannelAdded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 184 · function

```
IMovieSceneConstrainedSection::FConstraintChannelAddedEvent & UMovieSceneControlRigParameterTrack::ConstraintChannelAdded()
```

Границы Ctags · строки 184–184

```
184 Возвращает OnConstraintChannelAdded
```

<a id="sym-41609"></a>

## UMovieSceneControlRigParameterTrack::UpdateControlRigSettingsOverrides

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 186 · prototype

```
void UMovieSceneControlRigParameterTrack::UpdateControlRigSettingsOverrides(const FInstancedPropertyBag & InNewOverrides)
```

[Разбор связанной реализации](symbols-0037.md#sym-36997)

<a id="sym-41610"></a>

## UMovieSceneControlRigParameterTrack::ApplyControlRigSettingsOverrides

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 187 · prototype

```
void UMovieSceneControlRigParameterTrack::ApplyControlRigSettingsOverrides(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36998)

<a id="sym-41611"></a>

## UMovieSceneControlRigParameterTrack::RecreateControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 188 · prototype

```
void UMovieSceneControlRigParameterTrack::RecreateControlRig()
```

[Разбор связанной реализации](symbols-0037.md#sym-36999)

<a id="sym-41612"></a>

## UMovieSceneControlRigParameterTrack::GetCurrentRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 191 · prototype

```
FInstancedPropertyBag UMovieSceneControlRigParameterTrack::GetCurrentRigSettings()
```

[Разбор связанной реализации](symbols-0038.md#sym-37007)

<a id="sym-41613"></a>

## UMovieSceneControlRigParameterTrack::SyncRigSettingsToCurrentRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 192 · prototype

```
void UMovieSceneControlRigParameterTrack::SyncRigSettingsToCurrentRig(FInstancedPropertyBag & InSettings)
```

[Разбор связанной реализации](symbols-0038.md#sym-37008)

<a id="sym-41614"></a>

## UMovieSceneControlRigParameterTrack::BuildNewRigSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 193 · prototype

```
FInstancedPropertyBag UMovieSceneControlRigParameterTrack::BuildNewRigSettings(const TMap<FName,FString> & InSettingsToOverride)
```

[Разбор связанной реализации](symbols-0038.md#sym-37009)

<a id="sym-41615"></a>

## UMovieSceneControlRigParameterTrack::GetControlsWithDifferentRotationOrders

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 196 · prototype

```
TArray<FName> UMovieSceneControlRigParameterTrack::GetControlsWithDifferentRotationOrders() const
```

[Разбор связанной реализации](symbols-0037.md#sym-37000)

<a id="sym-41616"></a>

## UMovieSceneControlRigParameterTrack::ResetControlsToSettingsRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 197 · prototype

```
void UMovieSceneControlRigParameterTrack::ResetControlsToSettingsRotationOrder(const TArray<FName> & Names,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::SmartAuto)
```

[Разбор связанной реализации](symbols-0038.md#sym-37001)

<a id="sym-41617"></a>

## UMovieSceneControlRigParameterTrack::ChangeControlRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 200 · prototype

```
void UMovieSceneControlRigParameterTrack::ChangeControlRotationOrder(const FName & InControlName,const TOptional<EEulerRotationOrder> & NewOrder,EMovieSceneKeyInterpolation Interpolation=EMovieSceneKeyInterpolation::SmartAuto)
```

[Разбор связанной реализации](symbols-0038.md#sym-37002)

Комментарий исходника

```
if order is not set then it uses the default FRotator conversions
```

<a id="sym-41618"></a>

## UMovieSceneControlRigParameterTrack::GetPriorityOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 203 · prototype

```
int32 UMovieSceneControlRigParameterTrack::GetPriorityOrder() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37004)

<a id="sym-41619"></a>

## UMovieSceneControlRigParameterTrack::SetPriorityOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 204 · prototype

```
void UMovieSceneControlRigParameterTrack::SetPriorityOrder(int32 InPriorityIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37005)

<a id="sym-41620"></a>

## UMovieSceneControlRigParameterTrack::GetControlRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 213 · prototype

```
TOptional<EEulerRotationOrder> UMovieSceneControlRigParameterTrack::GetControlRotationOrder(const FRigControlElement * ControlElement,bool bCurrent) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36996)

Комментарий исходника

```
get the rotation orderm will not be set if it's default FRotator order. If bCurrent is true, it uses what's set
if false it uses the default setting from the current control rig.
```

<a id="sym-41621"></a>

## UMovieSceneControlRigParameterTrack::HandleOnSpaceAdded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 217 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleOnSpaceAdded(UMovieSceneControlRigParameterSection * Section,const FName & InControlName,FMovieSceneControlRigSpaceChannel * Channel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36947)

Комментарий исходника

```
we register this with sections.
```

<a id="sym-41622"></a>

## UMovieSceneControlRigParameterTrack::HandleOnConstraintAdded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 222 · prototype

```
void UMovieSceneControlRigParameterTrack::HandleOnConstraintAdded(IMovieSceneConstrainedSection * InSection,FMovieSceneConstraintChannel * InChannel) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36948)

<a id="sym-41623"></a>

## UMovieSceneControlRigParameterTrack::RemoveAllConstraints

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 227 · prototype

```
void UMovieSceneControlRigParameterTrack::RemoveAllConstraints() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36949)

<a id="sym-41624"></a>

## UMovieSceneControlRigParameterTrack::ReconstructControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 229 · prototype

```
void UMovieSceneControlRigParameterTrack::ReconstructControlRig()
```

[Разбор связанной реализации](symbols-0037.md#sym-36972)

<a id="sym-41625"></a>

## UMovieSceneControlRigParameterTrack::CheckForNameChanges

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 232 · prototype

```
void UMovieSceneControlRigParameterTrack::CheckForNameChanges()
```

[Разбор связанной реализации](symbols-0037.md#sym-36940)

Комментарий исходника

```
look for name changes in particularly with modular rigs so we can update the rotation order map
```

<a id="sym-41626"></a>

## UMovieSceneControlRigParameterTrack::OnPreBeginPIE

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 235 · prototype

```
void UMovieSceneControlRigParameterTrack::OnPreBeginPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0037.md#sym-36941)

<a id="sym-41627"></a>

## UMovieSceneControlRigParameterTrack::OnEndPIE

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 236 · prototype

```
void UMovieSceneControlRigParameterTrack::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0037.md#sym-36942)

<a id="sym-41628"></a>

## UMovieSceneControlRigParameterTrack::OnShutdownPIE

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 237 · prototype

```
void UMovieSceneControlRigParameterTrack::OnShutdownPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0037.md#sym-36944)

<a id="sym-41629"></a>

## UMovieSceneControlRigParameterTrack::OnCleanupGameControlRigs

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 238 · prototype

```
void UMovieSceneControlRigParameterTrack::OnCleanupGameControlRigs()
```

[Разбор связанной реализации](symbols-0037.md#sym-36945)

<a id="sym-41630"></a>

## UMovieSceneControlRigParameterTrack::GetGameWorldControlRig

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 280 · prototype

```
UControlRig * UMovieSceneControlRigParameterTrack::GetGameWorldControlRig(UWorld * InWorld,UObject * InBoundObject)
```

[Разбор связанной реализации](symbols-0038.md#sym-37011)

<a id="sym-41631"></a>

## UMovieSceneControlRigParameterTrack::IsAGameInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 281 · prototype

```
bool UMovieSceneControlRigParameterTrack::IsAGameInstance(const UControlRig * InControlRig,const bool bCheckValidWorld=false) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37012)

<a id="sym-41632"></a>

## UMovieSceneControlRigParameterTrack::GetLegacyEvaluationTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 283 · prototype

```
const TUniquePtr<FMovieSceneEvaluationTrack> & UMovieSceneControlRigParameterTrack::GetLegacyEvaluationTrack() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37015)

<a id="sym-41633"></a>

## FScopedLegacyEvaluationTrack::FScopedLegacyEvaluationTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 305 · prototype

```
FScopedLegacyEvaluationTrack::FScopedLegacyEvaluationTrack(UMovieSceneControlRigParameterTrack * InTrack)
```

[Разбор связанной реализации](symbols-0038.md#sym-37016)

<a id="sym-41634"></a>

## FScopedLegacyEvaluationTrack::FScopedLegacyEvaluationTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 306 · prototype

```
FScopedLegacyEvaluationTrack::FScopedLegacyEvaluationTrack(const UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0038.md#sym-37017)

<a id="sym-41635"></a>

## FScopedLegacyEvaluationTrack::~FScopedLegacyEvaluationTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 307 · prototype

```
FScopedLegacyEvaluationTrack::~FScopedLegacyEvaluationTrack()
```

[Разбор связанной реализации](symbols-0038.md#sym-37018)

<a id="sym-41636"></a>

## FScopedLegacyEvaluationTrack::UE_NONCOPYABLE

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 309 · prototype

```
FScopedLegacyEvaluationTrack::UE_NONCOPYABLE(FScopedLegacyEvaluationTrack)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-41637"></a>

## FControlRigParameterTrackSectionToKeyRestore::FControlRigParameterTrackSectionToKeyRestore

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 317 · function

```
FControlRigParameterTrackSectionToKeyRestore::FControlRigParameterTrackSectionToKeyRestore(UMovieSceneControlRigParameterTrack * InTrack,UMovieSceneSection * NewSectionToKey,TMap<FName,TWeakObjectPtr<UMovieSceneSection>> & NewSectionToKeyPerControl)
```

AST · строки 317–327

```
318 Инициализирует — : Track(InTrack)
320 Если (Track)
322   Записывает в OldSectionToKey значение Track->SectionToKey
323   Записывает в OldSectionToKeyPerControl значение Track->SectionToKeyPerControl
324   Записывает в Track->SectionToKey значение NewSectionToKey
325   Записывает в Track->SectionToKeyPerControl значение NewSectionToKeyPerControl
```

<a id="sym-41638"></a>

## FControlRigParameterTrackSectionToKeyRestore::~FControlRigParameterTrackSectionToKeyRestore

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 329 · function

```
FControlRigParameterTrackSectionToKeyRestore::~FControlRigParameterTrackSectionToKeyRestore()
```

AST · строки 329–336

```
331 Если (Track)
333   Записывает в Track->SectionToKey значение OldSectionToKey
334   Записывает в Track->SectionToKeyPerControl значение OldSectionToKeyPerControl
```

<a id="sym-41639"></a>

## FControlRigParameterTrackSectionToKeyRestore::FControlRigParameterTrackSectionToKeyRestore

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigParameterTrack.h, строка 338 · prototype

```
FControlRigParameterTrackSectionToKeyRestore::FControlRigParameterTrackSectionToKeyRestore()
```

Явное объявление · строки 338–338

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41640"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMovieSceneControlRigSpaceChannelSpaceNoLongerUsedEvent,FMovieSceneControlRigSpaceChannel *,const TArray<FRigElementKey> &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieSceneControlRigSpaceChannelSpaceNoLongerUsedEvent,FMovieSceneControlRigSpaceChannel *,const TArray<FRigElementKey> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-41641"></a>

## operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 39 · function

```
bool operator ==(const FMovieSceneControlRigSpaceBaseKey & A,const FMovieSceneControlRigSpaceBaseKey & B)
```

AST · строки 39–42

```
41 Возвращает A.SpaceType == B.SpaceType && (A.SpaceType != EMovieSceneControlRigSpaceType::ControlRig || A.ControlRigElement == B.ControlRigElement)
```

<a id="sym-41642"></a>

## operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 44 · function

```
bool operator !=(const FMovieSceneControlRigSpaceBaseKey & A,const FMovieSceneControlRigSpaceBaseKey & B)
```

AST · строки 44–47

```
46 Возвращает A.SpaceType != B.SpaceType || (A.SpaceType == EMovieSceneControlRigSpaceType::ControlRig && A.ControlRigElement != B.ControlRigElement)
```

<a id="sym-41643"></a>

## FMovieSceneControlRigSpaceBaseKey::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 49 · prototype

```
UE_API FName FMovieSceneControlRigSpaceBaseKey::GetName() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37039)

<a id="sym-41644"></a>

## FMovieSceneControlRigSpaceChannel::FMovieSceneControlRigSpaceChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 72 · function

```
FMovieSceneControlRigSpaceChannel::FMovieSceneControlRigSpaceChannel()
```

AST · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-41645"></a>

## FMovieSceneControlRigSpaceChannel::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 80 · function

```
TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey> FMovieSceneControlRigSpaceChannel::GetData()
```

AST · строки 80–83

```
82 Возвращает TMovieSceneChannelData<FMovieSceneControlRigSpaceBaseKey>(&KeyTimes, &KeyValues, this, &KeyHandles)
```

<a id="sym-41646"></a>

## FMovieSceneControlRigSpaceChannel::GetData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 90 · function

```
TMovieSceneChannelData<const FMovieSceneControlRigSpaceBaseKey> FMovieSceneControlRigSpaceChannel::GetData() const
```

AST · строки 90–93

```
92 Возвращает TMovieSceneChannelData<const FMovieSceneControlRigSpaceBaseKey>(&KeyTimes, &KeyValues)
```

<a id="sym-41647"></a>

## FMovieSceneControlRigSpaceChannel::Evaluate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 102 · prototype

```
UE_API bool FMovieSceneControlRigSpaceChannel::Evaluate(FFrameTime InTime,FMovieSceneControlRigSpaceBaseKey & OutValue) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37019)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-41648"></a>

## FMovieSceneControlRigSpaceChannel::GetKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 107 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0038.md#sym-37020)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-41649"></a>

## FMovieSceneControlRigSpaceChannel::GetKeyTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 108 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-0038.md#sym-37023)

<a id="sym-41650"></a>

## FMovieSceneControlRigSpaceChannel::SetKeyTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 109 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-0038.md#sym-37024)

<a id="sym-41651"></a>

## FMovieSceneControlRigSpaceChannel::DuplicateKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 110 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-0038.md#sym-37025)

<a id="sym-41652"></a>

## FMovieSceneControlRigSpaceChannel::DeleteKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 111 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-0038.md#sym-37026)

<a id="sym-41653"></a>

## FMovieSceneControlRigSpaceChannel::DeleteKeysFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 112 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-0038.md#sym-37027)

<a id="sym-41654"></a>

## FMovieSceneControlRigSpaceChannel::RemapTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 113 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-0038.md#sym-37028)

<a id="sym-41655"></a>

## FMovieSceneControlRigSpaceChannel::ComputeEffectiveRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 114 · prototype

```
UE_API TRange<FFrameNumber> FMovieSceneControlRigSpaceChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37029)

<a id="sym-41656"></a>

## FMovieSceneControlRigSpaceChannel::GetNumKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 115 · prototype

```
UE_API int32 FMovieSceneControlRigSpaceChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37030)

<a id="sym-41657"></a>

## FMovieSceneControlRigSpaceChannel::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 116 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::Reset()
```

[Разбор связанной реализации](symbols-0038.md#sym-37031)

<a id="sym-41658"></a>

## FMovieSceneControlRigSpaceChannel::Offset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 117 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-0038.md#sym-37032)

<a id="sym-41659"></a>

## FMovieSceneControlRigSpaceChannel::GetHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 118 · prototype

```
UE_API FKeyHandle FMovieSceneControlRigSpaceChannel::GetHandle(int32 Index)
```

[Разбор связанной реализации](symbols-0038.md#sym-37021)

<a id="sym-41660"></a>

## FMovieSceneControlRigSpaceChannel::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 119 · prototype

```
UE_API int32 FMovieSceneControlRigSpaceChannel::GetIndex(FKeyHandle Handle)
```

[Разбор связанной реализации](symbols-0038.md#sym-37022)

<a id="sym-41661"></a>

## FMovieSceneControlRigSpaceChannel::GetUniqueSpaceList

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 121 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::GetUniqueSpaceList(TArray<FRigElementKey> * OutList)
```

[Разбор связанной реализации](symbols-0038.md#sym-37033)

<a id="sym-41662"></a>

## FMovieSceneControlRigSpaceChannel::OnSpaceNoLongerUsed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 122 · function

```
FMovieSceneControlRigSpaceChannelSpaceNoLongerUsedEvent & FMovieSceneControlRigSpaceChannel::OnSpaceNoLongerUsed()
```

Границы Ctags · строки 122–122

```
122 Возвращает SpaceNoLongerUsedEvent
```

<a id="sym-41663"></a>

## FMovieSceneControlRigSpaceChannel::FindSpaceIntervals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 124 · prototype

```
UE_API TArray<FSpaceRange> FMovieSceneControlRigSpaceChannel::FindSpaceIntervals()
```

[Разбор связанной реализации](symbols-0038.md#sym-37034)

<a id="sym-41664"></a>

## FMovieSceneControlRigSpaceChannel::SetDefault

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 130 · prototype

```
void FMovieSceneControlRigSpaceChannel::SetDefault(const FMovieSceneControlRigSpaceBaseKey & InDefaultValue)
```

[Разбор связанной реализации](symbols-0038.md#sym-37036)

Комментарий исходника

```
Set this channel's default value that should be used when no keys are present
@param InDefaultValue The desired default value
```

<a id="sym-41665"></a>

## FMovieSceneControlRigSpaceChannel::GetDefault

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 136 · prototype

```
TOptional<FMovieSceneControlRigSpaceBaseKey> FMovieSceneControlRigSpaceChannel::GetDefault() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37037)

Комментарий исходника

```
Get this channel's default value that will be used when no keys are present
@return (Optional) The channel's default value
```

<a id="sym-41666"></a>

## FMovieSceneControlRigSpaceChannel::ClearDefault

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 141 · prototype

```
void FMovieSceneControlRigSpaceChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-0038.md#sym-37038)

Комментарий исходника

```
Clear the default value on this channel
```

<a id="sym-41667"></a>

## FMovieSceneControlRigSpaceChannel::BroadcastSpaceNoLongerUsed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 146 · prototype

```
UE_API void FMovieSceneControlRigSpaceChannel::BroadcastSpaceNoLongerUsed(const TArray<FRigElementKey> & BeforeKeys,const TArray<FRigElementKey> & AfterKeys)
```

[Разбор связанной реализации](symbols-0038.md#sym-37035)

<a id="sym-41668"></a>

## EvaluateChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 178 · function

```
bool EvaluateChannel(const FMovieSceneControlRigSpaceChannel * InChannel,FFrameTime InTime,FMovieSceneControlRigSpaceBaseKey & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает InChannel->Evaluate(InTime, OutValue)
```

<a id="sym-41669"></a>

## MovieSceneClipboard::GetKeyTypeName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSpaceChannel.h, строка 186 · function

```
FName MovieSceneClipboard::GetKeyTypeName()
```

AST · строки 186–189

```
188 Возвращает "FMovieSceneControlRigSpaceBaseKey"
```

<a id="sym-41670"></a>

## UE::MovieScene::FAnimatedControlRigParameterInfo::~FAnimatedControlRigParameterInfo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 43 · prototype

```
UE::MovieScene::FAnimatedControlRigParameterInfo::~FAnimatedControlRigParameterInfo()
```

[Разбор связанной реализации](symbols-0038.md#sym-37066)

<a id="sym-41671"></a>

## UE::MovieScene::CollectGarbageForOutput

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 46 · prototype

```
void UE::MovieScene::CollectGarbageForOutput(FAnimatedControlRigParameterInfo * Output)
```

[Разбор связанной реализации](symbols-0038.md#sym-37067)

<a id="sym-41672"></a>

## UE::MovieScene::FPreAnimatedControlRigState::SetSkelMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 54 · function

```
void UE::MovieScene::FPreAnimatedControlRigState::SetSkelMesh(USkeletalMeshComponent * InComponent)
```

AST · строки 54–58

```
56 Вызывает SkeletalMeshRestoreState.SaveState(InComponent)
57 Записывает в AnimationMode значение InComponent->GetAnimationMode()
```

<a id="sym-41673"></a>

## UE::MovieScene::FPreAnimatedControlRigTraits::CachePreAnimatedValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 67 · prototype

```
FPreAnimatedControlRigState UE::MovieScene::FPreAnimatedControlRigTraits::CachePreAnimatedValue(FObjectKey InObject)
```

[Разбор связанной реализации](symbols-0038.md#sym-37071)

<a id="sym-41674"></a>

## UE::MovieScene::FPreAnimatedControlRigTraits::RestorePreAnimatedValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 68 · prototype

```
void UE::MovieScene::FPreAnimatedControlRigTraits::RestorePreAnimatedValue(const FObjectKey & Object,FPreAnimatedControlRigState & State,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-0038.md#sym-37072)

<a id="sym-41675"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 88 · function

```
uint32 UE::MovieScene::FPreAnimatedControlRigParameterTraits::GetTypeHash(const FPreAnimatedParameterKey & In)
```

AST · строки 88–91

```
90 Возвращает GetTypeHash(In.Buffer) ^ GetTypeHash(In.ParameterName) + (uint32)In.bPersistent
```

<a id="sym-41676"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 93 · function

```
bool UE::MovieScene::FPreAnimatedControlRigParameterTraits::operator ==(const FPreAnimatedParameterKey & A,const FPreAnimatedParameterKey & B)
```

AST · строки 93–96

```
95 Возвращает A.Buffer == B.Buffer && A.ParameterName == B.ParameterName && A.bPersistent == B.bPersistent
```

<a id="sym-41677"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 98 · prototype

```
UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41678"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 99 · function

```
UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey(TSharedPtr<FPreAnimatedBufferPairs> InBuffer,FName InName)
```

AST · строки 99–103

```
100 Инициализирует — : Buffer(InBuffer) , ParameterName(InName) , bPersistent(false)
103 Пустое тело функции.
```

<a id="sym-41679"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 105 · prototype

```
UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey(FPreAnimatedParameterKey &&)
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41680"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 106 · prototype

```
FPreAnimatedParameterKey & UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::operator =(FPreAnimatedParameterKey &&)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-41681"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 109 · function

```
UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::FPreAnimatedParameterKey(const FPreAnimatedParameterKey & RHS)
```

AST · строки 109–118

```
110 Инициализирует — : Buffer(RHS.Buffer) , bPersistent(true)
114 Если (!RHS.bPersistent)
116   Вызывает Buffer->Persistent.CopyFrom(Buffer->Transient, ParameterName)
```

<a id="sym-41682"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 119 · function

```
FPreAnimatedParameterKey & UE::MovieScene::FPreAnimatedControlRigParameterTraits::FPreAnimatedParameterKey::operator =(const FPreAnimatedParameterKey & RHS)
```

Границы Ctags · строки 119–128

```
121 Записывает в Buffer значение RHS.Buffer
122 Записывает в bPersistent значение true
123 Если (!RHS.bPersistent)
125   Вызывает Buffer->Persistent.CopyFrom(Buffer->Transient, ParameterName)
127 Возвращает *this
```

<a id="sym-41683"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::GetBuffers

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 135 · prototype

```
TSharedPtr<FPreAnimatedBufferPairs> UE::MovieScene::FPreAnimatedControlRigParameterTraits::GetBuffers(UControlRig * Rig)
```

Реализация для этой записи пока не установлена.

<a id="sym-41684"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::CachePreAnimatedValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 137 · prototype

```
FPreAnimatedParameterKey UE::MovieScene::FPreAnimatedControlRigParameterTraits::CachePreAnimatedValue(UControlRig * Rig,FName ParameterName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37069)

<a id="sym-41685"></a>

## UE::MovieScene::FPreAnimatedControlRigParameterTraits::RestorePreAnimatedValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 138 · prototype

```
void UE::MovieScene::FPreAnimatedControlRigParameterTraits::RestorePreAnimatedValue(const TTuple<FObjectKey,FName> & Rig,FPreAnimatedParameterKey & ParameterBuffer,const FRestoreStateParams & Params)
```

[Разбор связанной реализации](symbols-0038.md#sym-37070)

<a id="sym-41686"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::UMovieSceneControlRigParameterEvaluatorSystem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 185 · prototype

```
UMovieSceneControlRigParameterEvaluatorSystem::UMovieSceneControlRigParameterEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0038.md#sym-37092)

<a id="sym-41687"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::GetRigFromTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 187 · prototype

```
UControlRig * UMovieSceneControlRigParameterEvaluatorSystem::GetRigFromTrack(UMovieSceneControlRigParameterTrack * Track) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37095)

<a id="sym-41688"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::FindParameters

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 189 · prototype

```
const UE::MovieScene::FControlRigParameterBuffer * UMovieSceneControlRigParameterEvaluatorSystem::FindParameters(UMovieSceneControlRigParameterTrack * Track) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37096)

<a id="sym-41689"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::IsRelevantImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 193 · prototype

```
bool UMovieSceneControlRigParameterEvaluatorSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37093)

<a id="sym-41690"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnLink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 194 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnLink()
```

[Разбор связанной реализации](symbols-0038.md#sym-37094)

<a id="sym-41691"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnUnlink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 195 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnUnlink()
```

[Разбор связанной реализации](symbols-0038.md#sym-37097)

<a id="sym-41692"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnSchedulePersistentTasks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 196 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0038.md#sym-37106)

<a id="sym-41693"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnRun

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 197 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0038.md#sym-37098)

<a id="sym-41694"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnInstantiation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 199 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnInstantiation()
```

[Разбор связанной реализации](symbols-0038.md#sym-37099)

<a id="sym-41695"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::OnEvaluation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 200 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::OnEvaluation(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0038.md#sym-37107)

<a id="sym-41696"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::InitializeBaseRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 204 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::InitializeBaseRigComponent(UObject * BoundObject,UE::MovieScene::FMovieSceneEntityID EntityID,UE::MovieScene::FRootInstanceHandle RootInstanceHandle,bool bWantsRestoreState,bool bHasWeight,bool bAnimMixerPoseProducer,UE::MovieScene::FControlRigSourceData ControlRigSource,UE::MovieScene::FBaseControlRigEvalData & OutBaseData,TMap<UControlRig *,UE::MovieScene::FBaseControlRigEvalData * > & OutBaseComponentTracker)
```

[Разбор связанной реализации](symbols-0038.md#sym-37108)

<a id="sym-41697"></a>

## UMovieSceneControlRigParameterEvaluatorSystem::RepairOrInvalidateStaleParameterEntities

Plugins/Animation/ControlRig/Source/ControlRig/Public/Sequencer/MovieSceneControlRigSystem.h, строка 222 · prototype

```
void UMovieSceneControlRigParameterEvaluatorSystem::RepairOrInvalidateStaleParameterEntities()
```

[Разбор связанной реализации](symbols-0038.md#sym-37104)

Комментарий исходника

```
Checks for parameter entities whose sections have been reconstructed since import
(due to procedural rigs adding controls during binding). Repairs stale entities by
updating their channel pointers to the newly-allocated arrays. If a channel no longer
exists, marks the entity with NeedsUnlink so it is removed.
```

<a id="sym-41698"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 53 · prototype

```
ENUM_CLASS_FLAGS(EModularRigHierarchyEditorConnectorVisibilityFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-41699"></a>

## UControlRigSettings::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 73 · function

```
UControlRigSettings * UControlRigSettings::Get()
```

AST · строки 73–73

```
73 Возвращает GetMutableDefault<UControlRigSettings>()
```

<a id="sym-41700"></a>

## UControlRigEditorSettings::GetModularRigHierarchyConnectorVisibilityFlags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 257 · prototype

```
UE_API EModularRigHierarchyEditorConnectorVisibilityFlags UControlRigEditorSettings::GetModularRigHierarchyConnectorVisibilityFlags() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37115)

Комментарий исходника

```
Gets the modular rig hierarchy connector visibility flags
```

<a id="sym-41701"></a>

## UControlRigEditorSettings::HasAnyModularRigHierarchyConnectorVisibilityFlags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 260 · prototype

```
UE_API bool UControlRigEditorSettings::HasAnyModularRigHierarchyConnectorVisibilityFlags(const EModularRigHierarchyEditorConnectorVisibilityFlags Flags) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37114)

Комментарий исходника

```
Returns true if these settings have any modular rig hierarchy connector visibility flags
```

<a id="sym-41702"></a>

## UControlRigEditorSettings::SetModularRigHierarchyConnectorVisibilityFlags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 263 · prototype

```
UE_API void UControlRigEditorSettings::SetModularRigHierarchyConnectorVisibilityFlags(const EModularRigHierarchyEditorConnectorVisibilityFlags Flags)
```

[Разбор связанной реализации](symbols-0038.md#sym-37116)

Комментарий исходника

```
Sets the modular rig hierarchy connector visibility flags
```

<a id="sym-41703"></a>

## UControlRigEditorSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 265 · function

```
void UControlRigEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 265–276

```
267 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
269 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
272   Вызывает SaveConfig()
275 Вызывает OnSettingChanged().Broadcast(this, PropertyChangedEvent)
```

<a id="sym-41704"></a>

## UControlRigEditorSettings::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Settings/ControlRigSettings.h, строка 279 · function

```
UControlRigEditorSettings * UControlRigEditorSettings::Get()
```

AST · строки 279–279

```
279 Возвращает GetMutableDefault<UControlRigEditorSettings>()
```

<a id="sym-41705"></a>

## FStructReference::FStructReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/StructReference.h, строка 16 · function

```
FStructReference::FStructReference()
```

AST · строки 16–18

```
17 Инициализирует — : StructPointer(nullptr)
18 Пустое тело функции.
```

<a id="sym-41706"></a>

## FStructReference::GetInternal

Plugins/Animation/ControlRig/Source/ControlRig/Public/StructReference.h, строка 23 · function

```
const StructType * FStructReference::GetInternal() const
```

AST · строки 23–26

```
25 Возвращает static_cast<const StructType*>(StructPointer)
```

<a id="sym-41707"></a>

## FStructReference::SetInternal

Plugins/Animation/ControlRig/Source/ControlRig/Public/StructReference.h, строка 30 · function

```
void FStructReference::SetInternal(const StructType * InStructPointer)
```

Выполняет присваивание StructPointer из InStructPointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в StructPointer значение InStructPointer
```

<a id="sym-41708"></a>

## FControlRigHierarchyMappings::FControlRigHierarchyMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 27 · prototype

```
FControlRigHierarchyMappings::FControlRigHierarchyMappings()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41709"></a>

## FControlRigHierarchyMappings::InitializeInstance

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 29 · prototype

```
UE_API void FControlRigHierarchyMappings::InitializeInstance()
```

[Разбор связанной реализации](symbols-0038.md#sym-37127)

<a id="sym-41710"></a>

## FControlRigHierarchyMappings::LinkToHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 31 · prototype

```
UE_API void FControlRigHierarchyMappings::LinkToHierarchy(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37128)

<a id="sym-41711"></a>

## FControlRigHierarchyMappings::CanExecute

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 33 · function

```
bool FControlRigHierarchyMappings::CanExecute() const
```

AST · строки 33–36

```
35 Возвращает !bEnablePoseAdapter || PoseAdapter.IsValid()
```

<a id="sym-41712"></a>

## FControlRigHierarchyMappings::IsPoseAdapterEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 38 · function

```
bool FControlRigHierarchyMappings::IsPoseAdapterEnabled() const
```

AST · строки 38–41

```
40 Возвращает bEnablePoseAdapter
```

<a id="sym-41713"></a>

## FControlRigHierarchyMappings::ResetRefPoseSetterHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 43 · function

```
void FControlRigHierarchyMappings::ResetRefPoseSetterHash()
```

Передаёт управление RefPoseSetterHash.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RefPoseSetterHash.Reset()
```

<a id="sym-41714"></a>

## FControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 48 · prototype

```
UE_API void FControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded(UControlRig * ControlRig,const UObject * InstanceObject,const USkeletalMeshComponent * SkeletalMeshComponent,const FBoneContainer & RequiredBones,bool bInSetRefPoseFromSkeleton,bool bIncludePoseInHash)
```

[Разбор связанной реализации](symbols-0038.md#sym-37129)

<a id="sym-41715"></a>

## FControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 55 · prototype

```
UE_API void FControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const FBoneContainer & InRequiredBones,const TArray<FBoneReference> & InInputBonesToTransfer,const TArray<FBoneReference> & InOutputBonesToTransfer,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0038.md#sym-37130)

<a id="sym-41716"></a>

## FControlRigHierarchyMappings::UpdateInput

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 64 · prototype

```
UE_API void FControlRigHierarchyMappings::UpdateInput(UControlRig * ControlRig,FPoseContext & InOutput,const FControlRigIOSettings & InInputSettings,const FControlRigIOSettings & InOutputSettings,TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferInputPose,bool bInResetInputPoseToInitial,bool bInTransferPoseInGlobalSpace,bool bInTransferInputCurves)
```

[Разбор связанной реализации](symbols-0038.md#sym-37131)

<a id="sym-41717"></a>

## FControlRigHierarchyMappings::UpdateOutput

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 75 · prototype

```
UE_API void FControlRigHierarchyMappings::UpdateOutput(UControlRig * ControlRig,FPoseContext & InOutput,const FControlRigIOSettings & InOutputSettings,TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferPoseInGlobalSpace)
```

[Разбор связанной реализации](symbols-0038.md#sym-37133)

<a id="sym-41718"></a>

## FControlRigHierarchyMappings::GetControlRigBoneInputMappingByIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 82 · function

```
const TArray<TPair<uint16,uint16>> & FControlRigHierarchyMappings::GetControlRigBoneInputMappingByIndex() const
```

Границы Ctags · строки 82–85

```
84 Возвращает ControlRigBoneInputMappingByIndex
```

<a id="sym-41719"></a>

## FControlRigHierarchyMappings::GetControlRigBoneOutputMappingByIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 87 · function

```
TArray<TPair<uint16,uint16>> & FControlRigHierarchyMappings::GetControlRigBoneOutputMappingByIndex()
```

Границы Ctags · строки 87–90

```
89 Возвращает ControlRigBoneOutputMappingByIndex
```

<a id="sym-41720"></a>

## FControlRigHierarchyMappings::GetControlRigBoneInputMappingByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 92 · function

```
const TMap<FName,uint16> & FControlRigHierarchyMappings::GetControlRigBoneInputMappingByName() const
```

Границы Ctags · строки 92–95

```
94 Возвращает ControlRigBoneInputMappingByName
```

<a id="sym-41721"></a>

## FControlRigHierarchyMappings::GetControlRigBoneOutputMappingByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 97 · function

```
TMap<FName,uint16> & FControlRigHierarchyMappings::GetControlRigBoneOutputMappingByName()
```

Границы Ctags · строки 97–100

```
99 Возвращает ControlRigBoneOutputMappingByName
```

<a id="sym-41722"></a>

## FControlRigHierarchyMappings::CheckPoseAdapter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 102 · prototype

```
UE_API bool FControlRigHierarchyMappings::CheckPoseAdapter() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37138)

<a id="sym-41723"></a>

## FControlRigHierarchyMappings::IsUpdateToDate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 103 · prototype

```
UE_API bool FControlRigHierarchyMappings::IsUpdateToDate(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37139)

<a id="sym-41724"></a>

## FControlRigHierarchyMappings::PerformUpdateToDate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 104 · prototype

```
UE_API void FControlRigHierarchyMappings::PerformUpdateToDate(UControlRig * ControlRig,URigHierarchy * InHierarchy,const FBoneContainer & InRequiredBones,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0038.md#sym-37140)

<a id="sym-41725"></a>

## FControlRigHierarchyMappings::SetEnablePoseAdapter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 112 · prototype

```
UE_API void FControlRigHierarchyMappings::SetEnablePoseAdapter(bool bInEnablePoseAdapter)
```

[Разбор связанной реализации](symbols-0038.md#sym-37141)

<a id="sym-41726"></a>

## FControlRigHierarchyMappings::UpdateInputOutputMappingIfRequiredImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigHierarchyMappings.h, строка 115 · prototype

```
UE_API void FControlRigHierarchyMappings::UpdateInputOutputMappingIfRequiredImpl(UControlRig * InControlRig,URigHierarchy * InHierarchy,const FBoneContainer & InRequiredBones,const TArray<FBoneReference> & InInputBonesToTransfer,const TArray<FBoneReference> & InOutputBonesToTransfer,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer)
```

[Разбор связанной реализации](symbols-0038.md#sym-37136)

Комментарий исходника

```
Update IO whithout PoseAdapter
```

<a id="sym-41727"></a>

## FControlRigIOSettings::FControlRigIOSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigIOSettings.h, строка 13 · function

```
FControlRigIOSettings::FControlRigIOSettings()
```

AST · строки 13–16

```
14 Инициализирует — : bUpdatePose(true) , bUpdateCurves(true)
16 Пустое тело функции.
```

<a id="sym-41728"></a>

## FControlRigIOSettings::MakeEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigIOSettings.h, строка 18 · function

```
FControlRigIOSettings FControlRigIOSettings::MakeEnabled()
```

Возвращает результат FControlRigIOSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FControlRigIOSettings()
```

<a id="sym-41729"></a>

## FControlRigIOSettings::MakeDisabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigIOSettings.h, строка 23 · function

```
FControlRigIOSettings FControlRigIOSettings::MakeDisabled()
```

AST · строки 23–28

```
25 Объявляет — FControlRigIOSettings Settings;
26 Записывает в Settings.bUpdatePose значение Settings.bUpdateCurves = false
27 Возвращает Settings
```

<a id="sym-41730"></a>

## FRigControlCopy::FRigControlCopy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 27 · function

```
FRigControlCopy::FRigControlCopy()
```

AST · строки 27–38

```
28 Инициализирует — : Name(NAME_None) , ControlType(ERigControlType::Transform) , ParentKey() , Value() , OffsetTransform(FTransform::Identity) , ParentTransform(FTransform::Identity) , LocalTransform(FTransform::Identity) , GlobalTransform(FTransform::Identity)
37 Пустое тело функции.
```

<a id="sym-41731"></a>

## FRigControlCopy::FRigControlCopy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 40 · function

```
FRigControlCopy::FRigControlCopy(FRigControlElement * InControlElement,URigHierarchy * InHierarchy,bool bGetValues=true)
```

AST · строки 40–54

```
42 Записывает в Name значение InControlElement->GetFName()
43 Записывает в ControlType значение InControlElement->Settings.ControlType
44 Если (bGetValues)
46   Записывает в Value значение InHierarchy->GetControlValue(InControlElement, ERigControlValueType::Current)
47   Записывает в ParentKey значение InHierarchy->GetFirstParent(InControlElement->GetKey())
48   Записывает в OffsetTransform значение InHierarchy->GetControlOffsetTransform(InControlElement, ERigTransformType::CurrentLocal)
50   Записывает в ParentTransform значение InHierarchy->GetParentTransform(InControlElement, ERigTransformType::CurrentGlobal)
51   Записывает в LocalTransform значение InHierarchy->GetTransform(InControlElement, ERigTransformType::CurrentLocal)
52   Записывает в GlobalTransform значение InHierarchy->GetTransform(InControlElement, ERigTransformType::CurrentGlobal)
```

<a id="sym-41732"></a>

## FControlRigControlPose::FControlRigControlPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 90 · function

```
GENERATED_USTRUCT_BODY () FControlRigControlPose::FControlRigControlPose()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-41733"></a>

## FControlRigControlPose::FControlRigControlPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 91 · function

```
FControlRigControlPose::FControlRigControlPose(UControlRig * InControlRig,bool bUseAll)
```

Передаёт управление SavePose с аргументами InControlRig, bUseAll. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает SavePose(InControlRig, bUseAll)
```

<a id="sym-41734"></a>

## FControlRigControlPose::~FControlRigControlPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 95 · prototype

```
FControlRigControlPose::~FControlRigControlPose()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41735"></a>

## FControlRigControlPose::SavePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 97 · prototype

```
UE_API void FControlRigControlPose::SavePose(UControlRig * ControlRig,bool bUseAll,bool bSaveValues=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37142)

<a id="sym-41736"></a>

## FControlRigControlPose::PastePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 98 · prototype

```
UE_API void FControlRigControlPose::PastePose(UControlRig * ControlRig,bool bDoKey,bool bDoMirror)
```

[Разбор связанной реализации](symbols-0038.md#sym-37143)

<a id="sym-41737"></a>

## FControlRigControlPose::SetControlMirrorTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 99 · prototype

```
UE_API void FControlRigControlPose::SetControlMirrorTransform(bool bDoLocalSpace,UControlRig * ControlRig,const FName & Name,bool bIsMatched,const FTransform & GlobalTrnnsform,const FTransform & LocalTransform,bool bNotify,const FRigControlModifiedContext & Context,bool bSetupUndo)
```

[Разбор связанной реализации](symbols-0038.md#sym-37144)

<a id="sym-41738"></a>

## FControlRigControlPose::PastePoseInternal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 101 · prototype

```
UE_API void FControlRigControlPose::PastePoseInternal(UControlRig * ControlRig,bool bDoKey,bool bDoMirror,const TArray<FRigControlCopy> & ControlsToPaste)
```

[Разбор связанной реализации](symbols-0038.md#sym-37148)

<a id="sym-41739"></a>

## FControlRigControlPose::BlendWithInitialPoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 102 · prototype

```
UE_API void FControlRigControlPose::BlendWithInitialPoses(FControlRigControlPose & InitialPose,UControlRig * ControlRig,bool bDoKey,bool bDoMirror,float BlendValue,bool bDoAdditive=false)
```

[Разбор связанной реализации](symbols-0038.md#sym-37149)

<a id="sym-41740"></a>

## FControlRigControlPose::ContainsName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 104 · prototype

```
UE_API bool FControlRigControlPose::ContainsName(const FName & Name) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37151)

<a id="sym-41741"></a>

## FControlRigControlPose::ReplaceControlName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 105 · prototype

```
UE_API void FControlRigControlPose::ReplaceControlName(const FName & Name,const FName & NewName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37152)

<a id="sym-41742"></a>

## FControlRigControlPose::GetControlNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 106 · prototype

```
UE_API TArray<FName> FControlRigControlPose::GetControlNames() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37153)

<a id="sym-41743"></a>

## FControlRigControlPose::SetUpControlMap

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 108 · prototype

```
UE_API void FControlRigControlPose::SetUpControlMap()
```

[Разбор связанной реализации](symbols-0038.md#sym-37154)

<a id="sym-41744"></a>

## FControlRigControlPose::GetPoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 109 · function

```
TArray<FRigControlCopy> FControlRigControlPose::GetPoses() const
```

AST · строки 109–109

```
109 Возвращает CopyOfControls
```

<a id="sym-41745"></a>

## UControlRigPoseAsset::PostLoad

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 131 · prototype

```
UE_API void UControlRigPoseAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0038.md#sym-37156)

Комментарий исходника

```
UOBJECT
```

<a id="sym-41746"></a>

## UControlRigPoseAsset::SavePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 134 · prototype

```
UE_API void UControlRigPoseAsset::SavePose(UControlRig * InControlRig,bool bUseAll,bool bSaveValues=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37157)

<a id="sym-41747"></a>

## UControlRigPoseAsset::PastePose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 137 · prototype

```
UE_API void UControlRigPoseAsset::PastePose(UControlRig * InControlRig,bool bDoKey=false,bool bDoMirror=false,bool bDoAdditive=false)
```

[Разбор связанной реализации](symbols-0038.md#sym-37158)

<a id="sym-41748"></a>

## UControlRigPoseAsset::SelectControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 140 · prototype

```
UE_API void UControlRigPoseAsset::SelectControls(UControlRig * InControlRig,bool bDoMirror=false,bool bClearSelection=true)
```

[Разбор связанной реализации](symbols-0038.md#sym-37159)

<a id="sym-41749"></a>

## UControlRigPoseAsset::GetCurrentPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 142 · prototype

```
UE_API TArray<FRigControlCopy> UControlRigPoseAsset::GetCurrentPose(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0038.md#sym-37161)

<a id="sym-41750"></a>

## UControlRigPoseAsset::GetCurrentPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 145 · prototype

```
UE_API void UControlRigPoseAsset::GetCurrentPose(UControlRig * InControlRig,FControlRigControlPose & OutPose)
```

[Разбор связанной реализации](symbols-0038.md#sym-37160)

<a id="sym-41751"></a>

## UControlRigPoseAsset::GetControlNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 148 · prototype

```
UE_API TArray<FName> UControlRigPoseAsset::GetControlNames() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37163)

<a id="sym-41752"></a>

## UControlRigPoseAsset::ReplaceControlName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 151 · prototype

```
UE_API void UControlRigPoseAsset::ReplaceControlName(const FName & CurrentName,const FName & NewName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37164)

<a id="sym-41753"></a>

## UControlRigPoseAsset::SetUpMirrorMatchTable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 155 · function

```
void UControlRigPoseAsset::SetUpMirrorMatchTable(UControlRig * InControlRig)
```

Границы Ctags · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-41754"></a>

## UControlRigPoseAsset::DoesMirrorMatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 159 · prototype

```
UE_API bool UControlRigPoseAsset::DoesMirrorMatch(UControlRig * ControlRig,const FName & ControlName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37165)

<a id="sym-41755"></a>

## UControlRigPoseAsset::BlendWithInitialPoses

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPose.h, строка 161 · prototype

```
UE_API void UControlRigPoseAsset::BlendWithInitialPoses(FControlRigControlPose & InitialPose,UControlRig * ControlRig,bool bDoKey,bool bdoMirror,float BlendValue,bool bDoAdditive=false)
```

[Разбор связанной реализации](symbols-0038.md#sym-37162)

<a id="sym-41756"></a>

## FControlRigPoseAdapter::FControlRigPoseAdapter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 22 · prototype

```
FControlRigPoseAdapter::FControlRigPoseAdapter()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41757"></a>

## FControlRigPoseAdapter::PostLinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 25 · prototype

```
UE_API void FControlRigPoseAdapter::PostLinked(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37166)

Комментарий исходника

```
--- FRigHierarchyPoseAdapter overrides start ---
```

<a id="sym-41758"></a>

## FControlRigPoseAdapter::PreUnlinked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 26 · prototype

```
UE_API void FControlRigPoseAdapter::PreUnlinked(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37168)

<a id="sym-41759"></a>

## FControlRigPoseAdapter::IsUpdateToDate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 27 · prototype

```
UE_API bool FControlRigPoseAdapter::IsUpdateToDate(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37169)

<a id="sym-41760"></a>

## FControlRigPoseAdapter::GetBonesToResetToInitial

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 30 · function

```
const TArray<int32> & FControlRigPoseAdapter::GetBonesToResetToInitial() const
```

Границы Ctags · строки 30–33

```
32 Возвращает BonesToResetToInitial
```

<a id="sym-41761"></a>

## FControlRigPoseAdapter::GetLocalPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 35 · function

```
const TArray<FTransform> & FControlRigPoseAdapter::GetLocalPose() const
```

Границы Ctags · строки 35–38

```
37 Возвращает LocalPose
```

<a id="sym-41762"></a>

## FControlRigPoseAdapter::GetGlobalPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 40 · function

```
const TArray<FTransform> & FControlRigPoseAdapter::GetGlobalPose() const
```

Границы Ctags · строки 40–43

```
42 Возвращает GlobalPose
```

<a id="sym-41763"></a>

## FControlRigPoseAdapter::CopyBonesFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 45 · function

```
void FControlRigPoseAdapter::CopyBonesFrom(const FCompactPose & InPose)
```

Передаёт управление InPose.CopyBonesTo с аргументами LocalPose. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает InPose.CopyBonesTo(LocalPose)
```

<a id="sym-41764"></a>

## FControlRigPoseAdapter::GetHierarchyCurveLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 50 · function

```
const TMap<FName,int32> & FControlRigPoseAdapter::GetHierarchyCurveLookup() const
```

Границы Ctags · строки 50–53

```
52 Возвращает HierarchyCurveLookup
```

<a id="sym-41765"></a>

## FControlRigPoseAdapter::GetTransferInLocalSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 55 · function

```
bool FControlRigPoseAdapter::GetTransferInLocalSpace() const
```

AST · строки 55–58

```
57 Возвращает bTransferInLocalSpace
```

<a id="sym-41766"></a>

## FControlRigPoseAdapter::SetHierarchyCurvesLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 60 · prototype

```
UE_API void FControlRigPoseAdapter::SetHierarchyCurvesLookup(const TArray<FRigBaseElement * > & InHierarchyCurves)
```

[Разбор связанной реализации](symbols-0038.md#sym-37171)

<a id="sym-41767"></a>

## FControlRigPoseAdapter::GetPoseCurveToHierarchyCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 62 · function

```
const TArray<int32> & FControlRigPoseAdapter::GetPoseCurveToHierarchyCurve() const
```

Границы Ctags · строки 62–65

```
64 Возвращает PoseCurveToHierarchyCurve
```

<a id="sym-41768"></a>

## FControlRigPoseAdapter::SetPoseCurveToHierarchyCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 67 · prototype

```
UE_API void FControlRigPoseAdapter::SetPoseCurveToHierarchyCurve(const TArray<FRigBaseElement * > & InHierarchyCurves,const FBlendedCurve & InCurve)
```

[Разбор связанной реализации](symbols-0038.md#sym-37172)

<a id="sym-41769"></a>

## FControlRigPoseAdapter::UpdateInputOutputMappingIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 69 · prototype

```
UE_API void FControlRigPoseAdapter::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const FBoneContainer & InRequiredBones,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0038.md#sym-37170)

<a id="sym-41770"></a>

## FControlRigPoseAdapter::ConvertToLocalPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 76 · prototype

```
UE_API void FControlRigPoseAdapter::ConvertToLocalPose()
```

[Разбор связанной реализации](symbols-0038.md#sym-37175)

<a id="sym-41771"></a>

## FControlRigPoseAdapter::ConvertToGlobalPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 77 · prototype

```
UE_API void FControlRigPoseAdapter::ConvertToGlobalPose()
```

[Разбор связанной реализации](symbols-0038.md#sym-37176)

<a id="sym-41772"></a>

## FControlRigPoseAdapter::GetLocalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 78 · prototype

```
UE_API const FTransform & FControlRigPoseAdapter::GetLocalTransform(int32 InIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37177)

<a id="sym-41773"></a>

## FControlRigPoseAdapter::GetGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 79 · prototype

```
UE_API const FTransform & FControlRigPoseAdapter::GetGlobalTransform(int32 InIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37178)

<a id="sym-41774"></a>

## FControlRigPoseAdapter::UpdateDirtyStates

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 81 · prototype

```
UE_API void FControlRigPoseAdapter::UpdateDirtyStates(const TOptional<bool> InLocalIsPrimary=TOptional<bool> ())
```

[Разбор связанной реализации](symbols-0038.md#sym-37179)

<a id="sym-41775"></a>

## FControlRigPoseAdapter::ComputeDependentTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 82 · prototype

```
UE_API void FControlRigPoseAdapter::ComputeDependentTransforms()
```

[Разбор связанной реализации](symbols-0038.md#sym-37180)

<a id="sym-41776"></a>

## FControlRigPoseAdapter::MarkDependentsDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 83 · prototype

```
UE_API void FControlRigPoseAdapter::MarkDependentsDirty()
```

[Разбор связанной реализации](symbols-0038.md#sym-37181)

<a id="sym-41777"></a>

## FControlRigPoseAdapter::UnlinkTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 85 · prototype

```
UE_API void FControlRigPoseAdapter::UnlinkTransformStorage()
```

[Разбор связанной реализации](symbols-0038.md#sym-37174)

<a id="sym-41778"></a>

## FControlRigPoseAdapter::FDependentTransform::FDependentTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 90 · function

```
FControlRigPoseAdapter::FDependentTransform::FDependentTransform()
```

AST · строки 90–95

```
91 Инициализирует — : KeyAndIndex() , TransformType(ERigTransformType::InitialLocal) , StorageType(ERigTransformStorageType::Pose) , DirtyState(nullptr)
95 Пустое тело функции.
```

<a id="sym-41779"></a>

## FControlRigPoseAdapter::FDependentTransform::FDependentTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseAdapter.h, строка 97 · function

```
FControlRigPoseAdapter::FDependentTransform::FDependentTransform(const FRigElementKeyAndIndex & InKeyAndIndex,ERigTransformType::Type InTransformType,ERigTransformStorageType::Type InStorageType,FRigLocalAndGlobalDirtyState * InDirtyState)
```

AST · строки 97–102

```
98 Инициализирует — : KeyAndIndex(InKeyAndIndex) , TransformType(InTransformType) , StorageType(InStorageType) , DirtyState(InDirtyState)
102 Пустое тело функции.
```

<a id="sym-41780"></a>

## UControlRigPoseMirrorSettings::UControlRigPoseMirrorSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorSettings.h, строка 22 · prototype

```
UE_API UControlRigPoseMirrorSettings::UControlRigPoseMirrorSettings()
```

[Разбор связанной реализации](symbols-0038.md#sym-37182)

<a id="sym-41781"></a>

## UControlRigPoseMirrorSettings::PostEditChangeProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorSettings.h, строка 44 · prototype

```
void UControlRigPoseMirrorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0038.md#sym-37183)

<a id="sym-41782"></a>

## FControlRigPoseMirrorTable::FControlRigPoseMirrorTable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 35 · function

```
FControlRigPoseMirrorTable::FControlRigPoseMirrorTable()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-41783"></a>

## FControlRigPoseMirrorTable::~FControlRigPoseMirrorTable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 36 · prototype

```
FControlRigPoseMirrorTable::~FControlRigPoseMirrorTable()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41784"></a>

## FControlRigPoseMirrorTable::GetControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 39 · prototype

```
UE_API FRigControlCopy * FControlRigPoseMirrorTable::GetControl(const UControlRig * ControlRig,FControlRigControlPose & Pose,FName ControlrigName,bool bDoMiror)
```

[Разбор связанной реализации](symbols-0038.md#sym-37190)

Комментарий исходника

```
Get the matched control with the given name
```

<a id="sym-41785"></a>

## FControlRigPoseMirrorTable::IsMatched

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 42 · prototype

```
UE_API bool FControlRigPoseMirrorTable::IsMatched(const UControlRig * ControlRig,const FName & ControlName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37191)

Комментарий исходника

```
Whether or not the Control with this name is matched
```

<a id="sym-41786"></a>

## FControlRigPoseMirrorTable::GetMirrorTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 45 · prototype

```
UE_API void FControlRigPoseMirrorTable::GetMirrorTransform(const FRigControlCopy & ControlCopy,bool bDoLocal,bool bIsMatched,FTransform & OutGlobalTransform,FTransform & OutLocalTransform) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37192)

<a id="sym-41787"></a>

## FControlRigPoseMirrorTable::GetMirrorTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 48 · prototype

```
UE_API void FControlRigPoseMirrorTable::GetMirrorTransform(const FRigControlCopy & ControlCopy,const FControlRigPoseMirrorContext & InContext,FTransform & OutGlobalTransform,FTransform & OutLocalTransform) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37193)

Комментарий исходника

```
Return the Mirrored Global(In Control Rig Space) and Mirrored Local
```

<a id="sym-41788"></a>

## FControlRigPoseMirrorTable::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 50 · prototype

```
UE_API void FControlRigPoseMirrorTable::Reset()
```

[Разбор связанной реализации](symbols-0038.md#sym-37188)

<a id="sym-41789"></a>

## FControlRigPoseMirrorTable::GetMirrorString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 52 · prototype

```
UE_API FString FControlRigPoseMirrorTable::GetMirrorString(const FString & InNameString,const TArray<FMirrorFindReplaceExpression> & MirrorFindReplaceExpressions)
```

[Разбор связанной реализации](symbols-0038.md#sym-37187)

<a id="sym-41790"></a>

## FControlRigPoseMirrorTable::SetUpMirrorTable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseMirrorTable.h, строка 55 · prototype

```
void FControlRigPoseMirrorTable::SetUpMirrorTable(const UControlRig * ControlRig)
```

[Разбор связанной реализации](symbols-0038.md#sym-37189)

Комментарий исходника

```
Set up the Mirror Table
```

<a id="sym-41791"></a>

## UControlRigPoseProjectSettings::UControlRigPoseProjectSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseProjectSettings.h, строка 21 · prototype

```
UE_API UControlRigPoseProjectSettings::UControlRigPoseProjectSettings()
```

[Разбор связанной реализации](symbols-0038.md#sym-37194)

<a id="sym-41792"></a>

## UControlRigPoseProjectSettings::GetAssetPaths

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigPoseProjectSettings.h, строка 24 · prototype

```
UE_API TArray<FString> UControlRigPoseProjectSettings::GetAssetPaths() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37195)

Комментарий исходника

```
The pose asset path
```

<a id="sym-41793"></a>

## FControlRigToolAsset::SaveAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigToolAsset.h, строка 22 · function

```
UObject * FControlRigToolAsset::SaveAsset(UControlRig * InControlRig,const FString & CurrentPath,const FString & InString,bool bUseAllControls)
```

AST · строки 22–77

```
24 Если (InControlRig)
26   Объявляет — FString InPackageName = CurrentPath;
27   Обновляет InPackageName операцией += с FString("/") + InString
28   Если (!FPackageName::IsValidLongPackageName(InPackageName))
30     Объявляет — FText ErrorText = FText::Format(NSLOCTEXT("ControlRigToolAsset", "InvalidPathError", "{0} is not a valid asset path."), FText::FromString(InPackageName));
31     Объявляет — FNotificationInfo NotifyInfo(ErrorText);
32     Записывает в NotifyInfo.ExpireDuration значение 5.0f
33     Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)->SetCompletionState(SNotificationItem::CS_Fail)
34     Возвращает nullptr
37   Объявляет — int32 UniqueIndex = 1;
38   Объявляет — int32 BasePackageLength = InPackageName.Len();
41   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
42   Объявляет — TArray<FAssetData> OutAssetData;
43   Вызывает AssetRegistry.GetAssetsByPackageName(*InPackageName, OutAssetData)
44   Цикл с условием — while (OutAssetData.Num() > 0)
46     Объявляет — int32 TrimCount = InPackageName.Len() - BasePackageLength;
47     Если (TrimCount > 0)
49       Вызывает InPackageName.RemoveAt(BasePackageLength, TrimCount, EAllowShrinking::No)
52     Обновляет InPackageName операцией += с FString::Printf(TEXT("_%04d"), UniqueIndex++)
53     Вызывает OutAssetData.Empty()
54     Вызывает AssetRegistry.GetAssetsByPackageName(*InPackageName, OutAssetData)
58   Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(InPackageName);
59   Объявляет — UPackage* NewPackage = CreatePackage(*InPackageName);
63   Объявляет — Type* Asset = NewObject<Type>(NewPackage, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
64   Объявляет — USkeletalMesh* SkelMesh = nullptr;
65   Если (USkeletalMeshComponent* RigMeshComp = Cast<USkeletalMeshComponent>(InControlRig->GetObjectBinding()->GetBoundObject()))
67     Записывает в SkelMesh значение RigMeshComp->GetSkeletalMeshAsset()
70   Вызывает Asset->SavePose(InControlRig, bUseAllControls)
71   Вызывает Asset->MarkPackageDirty()
72   Вызывает FAssetRegistryModule::AssetCreated(Asset)
73   Возвращает Asset
76 Возвращает nullptr
```

<a id="sym-41794"></a>

## FControlRigVariableMappings::FControlRigCurveMapping::FControlRigCurveMapping

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 27 · prototype

```
FControlRigVariableMappings::FControlRigCurveMapping::FControlRigCurveMapping()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41795"></a>

## FControlRigVariableMappings::FControlRigCurveMapping::FControlRigCurveMapping

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 29 · function

```
FControlRigVariableMappings::FControlRigCurveMapping::FControlRigCurveMapping(FName InSourceName,FName InTargetName)
```

AST · строки 29–32

```
30 Инициализирует — : Name(InTargetName) , SourceName(InSourceName)
32 Пустое тело функции.
```

<a id="sym-41796"></a>

## FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 51 · prototype

```
FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41797"></a>

## FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 52 · function

```
FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData(const FName & InTargetName,uint8 * InTargetMemory,const FProperty * InProperty,const uint8 * InSourceMemory,ECustomPropertyType InType)
```

AST · строки 52–58

```
53 Инициализирует — : TargetName(InTargetName) , TargetMemory(InTargetMemory) , Property(InProperty) , SourceMemory(InSourceMemory) , Type(InType)
58 Пустое тело функции.
```

<a id="sym-41798"></a>

## FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 59 · function

```
FControlRigVariableMappings::FCustomPropertyData::FCustomPropertyData(const FName & InTargetName,uint8 * InTargetMemory,const FProperty * InProperty,const uint8 * InSourceMemory,ECustomPropertyType InType,ERigControlType InControlType)
```

AST · строки 59–66

```
60 Инициализирует — : TargetName(InTargetName) , TargetMemory(InTargetMemory) , Property(InProperty) , SourceMemory(InSourceMemory) , Type(InType) , ControlType(InControlType)
66 Пустое тело функции.
```

<a id="sym-41799"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::FCustomPropertyMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 78 · prototype

```
FControlRigVariableMappings::FCustomPropertyMappings::FCustomPropertyMappings()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41800"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::FCustomPropertyMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 79 · function

```
FControlRigVariableMappings::FCustomPropertyMappings::FCustomPropertyMappings(int32 ReserveSize)
```

Передаёт управление Mappings.Reserve с аргументами ReserveSize. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Mappings.Reserve(ReserveSize)
```

<a id="sym-41801"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 84 · function

```
void FControlRigVariableMappings::FCustomPropertyMappings::Reset(int32 NewSize=0)
```

Передаёт управление Mappings.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает Mappings.Reset(NewSize)
```

<a id="sym-41802"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::AddVariable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 86 · function

```
void FControlRigVariableMappings::FCustomPropertyMappings::AddVariable(const FName & TargetName,uint8 * TargetMemory,const FProperty * Property,const uint8 * SourceMemory)
```

AST · строки 86–89

```
88 Вызывает Mappings.Add(FCustomPropertyData(TargetName, TargetMemory, Property, SourceMemory, FCustomPropertyData::ECustomPropertyType::Variable))
```

<a id="sym-41803"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::AddControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 90 · function

```
void FControlRigVariableMappings::FCustomPropertyMappings::AddControl(ERigControlType InControlType,const FName & TargetName,uint8 * TargetMemory,const FProperty * Property,const uint8 * SourceMemory)
```

AST · строки 90–93

```
92 Вызывает Mappings.Add(FCustomPropertyData(TargetName, TargetMemory, Property, SourceMemory, FCustomPropertyData::ECustomPropertyType::Control, InControlType))
```

<a id="sym-41804"></a>

## FControlRigVariableMappings::FCustomPropertyMappings::GetMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 95 · function

```
const TArray<FCustomPropertyData> & FControlRigVariableMappings::FCustomPropertyMappings::GetMappings() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Mappings
```

<a id="sym-41805"></a>

## FControlRigVariableMappings::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 101 · prototype

```
UE_API void FControlRigVariableMappings::InitializeProperties(const UClass * InSourceClass,UObject * TargetInstance,FControlRigAssetStrongReference InTargetClass,const TArray<FName> & SourcePropertyNames,TArray<FName> & DestPropertyNames)
```

[Разбор связанной реализации](symbols-0038.md#sym-37200)

<a id="sym-41806"></a>

## FControlRigVariableMappings::InitializeProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 106 · prototype

```
UE_API void FControlRigVariableMappings::InitializeProperties(const UClass * InSourceClass,UObject * TargetInstance,UClass * InTargetClass,const TArray<FName> & SourcePropertyNames,TArray<FName> & DestPropertyNames)
```

[Разбор связанной реализации](symbols-0038.md#sym-37201)

<a id="sym-41807"></a>

## FControlRigVariableMappings::RequiresInitAfterConstruction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 112 · prototype

```
UE_API bool FControlRigVariableMappings::RequiresInitAfterConstruction() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37202)

<a id="sym-41808"></a>

## FControlRigVariableMappings::InitializeCustomProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 114 · prototype

```
UE_API void FControlRigVariableMappings::InitializeCustomProperties(UControlRig * TargetControlRig,const FCustomPropertyMappings & CustomPropertyMapping)
```

[Разбор связанной реализации](symbols-0038.md#sym-37203)

<a id="sym-41809"></a>

## FControlRigVariableMappings::ResetCustomProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 115 · prototype

```
UE_API void FControlRigVariableMappings::ResetCustomProperties(int32 NewSize=0)
```

[Разбор связанной реализации](symbols-0038.md#sym-37204)

<a id="sym-41810"></a>

## FControlRigVariableMappings::PropagateInputProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 117 · prototype

```
UE_API void FControlRigVariableMappings::PropagateInputProperties(const UObject * InSourceInstance,UControlRig * InTargetInstance,TArray<FName> & InDestPropertyNames)
```

[Разбор связанной реализации](symbols-0038.md#sym-37205)

<a id="sym-41811"></a>

## FControlRigVariableMappings::PropagateCustomInputProperties

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 118 · prototype

```
UE_API void FControlRigVariableMappings::PropagateCustomInputProperties(UControlRig * InTargetControlRig)
```

[Разбор связанной реализации](symbols-0038.md#sym-37207)

<a id="sym-41812"></a>

## FControlRigVariableMappings::UpdateCurveInputs

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 120 · prototype

```
UE_API void FControlRigVariableMappings::UpdateCurveInputs(UControlRig * InControlRig,const TMap<FName,FName> & InputMapping,const FBlendedCurve & CurveData) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37209)

<a id="sym-41813"></a>

## FControlRigVariableMappings::UpdateCurveOutputs

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 122 · prototype

```
UE_API void FControlRigVariableMappings::UpdateCurveOutputs(UControlRig * InControlRig,const TMap<FName,FName> & OutputMapping,FBlendedCurve & InCurveData) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37211)

<a id="sym-41814"></a>

## FControlRigVariableMappings::ResetCurvesInputToControlCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 124 · function

```
void FControlRigVariableMappings::ResetCurvesInputToControlCache()
```

Передаёт управление CurveInputToControlIndex.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает CurveInputToControlIndex.Reset()
```

<a id="sym-41815"></a>

## FControlRigVariableMappings::CacheCurveMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 129 · prototype

```
UE_API void FControlRigVariableMappings::CacheCurveMappings(const TMap<FName,FName> & InInputMappings,const TMap<FName,FName> & InOutputMappings,URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37264)

<a id="sym-41816"></a>

## FControlRigVariableMappings::GetInputCurveMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 131 · function

```
const FCurveMappings & FControlRigVariableMappings::GetInputCurveMappings()
```

Границы Ctags · строки 131–134

```
133 Возвращает InputCurveMappings
```

<a id="sym-41817"></a>

## FControlRigVariableMappings::GetOutputCurveMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 136 · function

```
const FCurveMappings & FControlRigVariableMappings::GetOutputCurveMappings()
```

Границы Ctags · строки 136–139

```
138 Возвращает OutputCurveMappings
```

<a id="sym-41818"></a>

## FControlRigVariableMappings::AddControlFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 149 · prototype

```
UE_API void FControlRigVariableMappings::AddControlFunction(FRigControlElement * InControlElement,FProperty * InSourceProperty,URigHierarchy * InTargetHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37214)

Комментарий исходника

```
Cached functions used to copy property values to avoid looking for them for every PropagateInputProperties calls.
They are stored in InitializeProperties and basically represent 'set value' functions on controls and variables.
```

<a id="sym-41819"></a>

## FControlRigVariableMappings::AddUpdateFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 150 · prototype

```
UE_API void FControlRigVariableMappings::AddUpdateFunction(PropertyUpdateFunction && InFunction)
```

[Разбор связанной реализации](symbols-0038.md#sym-37224)

<a id="sym-41820"></a>

## FControlRigVariableMappings::AddCustomUpdateFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 151 · prototype

```
UE_API void FControlRigVariableMappings::AddCustomUpdateFunction(CustomPropertyUpdateFunction && InFunction)
```

[Разбор связанной реализации](symbols-0038.md#sym-37225)

<a id="sym-41821"></a>

## FControlRigVariableMappings::AddVariableFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 152 · prototype

```
UE_API void FControlRigVariableMappings::AddVariableFunction(const FRigVMExternalVariable & InVariable,FProperty * InSourceProperty)
```

[Разбор связанной реализации](symbols-0038.md#sym-37226)

<a id="sym-41822"></a>

## FControlRigVariableMappings::AddCustomControlFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 157 · prototype

```
UE_API void FControlRigVariableMappings::AddCustomControlFunction(FRigControlElement * InControlElement,ERigControlType InControlType,const uint8 * InSourcePropertyMemory,URigHierarchy * InTargetHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37240)

Комментарий исходника

```
Cached functions for non property based source data
```

<a id="sym-41823"></a>

## FControlRigVariableMappings::AddCustomVariableFunction

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 158 · prototype

```
UE_API void FControlRigVariableMappings::AddCustomVariableFunction(const FRigVMExternalVariable & InVariable,const FProperty * InSourceProperty,const uint8 * InSourcePropertyMemory)
```

[Разбор связанной реализации](symbols-0038.md#sym-37250)

<a id="sym-41824"></a>

## FControlRigVariableMappings::PropagateInputPropertiesNoCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 161 · prototype

```
UE_API void FControlRigVariableMappings::PropagateInputPropertiesNoCache(const UObject * InSourceInstance,const UControlRig * InTargetControlRig,URigHierarchy * InTargetHierarchy,TArray<FName> & InDestPropertyNames)
```

[Разбор связанной реализации](symbols-0038.md#sym-37213)

Комментарий исходника

```
This function is used to copy the property values going thru the hierarchy without any caching mechanism.
```

<a id="sym-41825"></a>

## FControlRigVariableMappings::CacheCurveMappings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/ControlRigVariableMappings.h, строка 163 · prototype

```
UE_API void FControlRigVariableMappings::CacheCurveMappings(const TMap<FName,FName> & InMapping,FControlRigVariableMappings::FCurveMappings & InCurveMappings,URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0038.md#sym-37265)

<a id="sym-41826"></a>

## UE::AIE::FMirrorItem::FMirrorItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/MirrorCalculator.h, строка 25 · prototype

```
UE::AIE::FMirrorItem::FMirrorItem()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41827"></a>

## UE::AIE::FMirrorItem::FMirrorItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/MirrorCalculator.h, строка 26 · function

```
UE::AIE::FMirrorItem::FMirrorItem(const FVector & InLocation)
```

AST · строки 26–26

```
26 Инициализирует — : Location(InLocation)
26 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-41828"></a>

## UE::AIE::FMirrorItem::FMirrorItem

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/MirrorCalculator.h, строка 27 · prototype

```
UE::AIE::FMirrorItem::FMirrorItem(const FMirrorItem &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41829"></a>

## UE::AIE::FMirrorCalculator::FindMirroredItems

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/MirrorCalculator.h, строка 50 · prototype

```
bool UE::AIE::FMirrorCalculator::FindMirroredItems(const TArray<FMirrorItem> & Items,FMirrorItemResults & OutMirrorItemResults,TEnumAsByte<EAxis::Type> MirrorAxis=EAxis::X,double AxisLocation=0.0,double Tolerance=1e-3f)
```

[Разбор связанной реализации](symbols-0038.md#sym-37266)

Комментарий исходника

```
Calculate the mirror results given a set of FMirrorItems, the axis, and plane location.
Will return true if at least one item is mirrored
```

<a id="sym-41830"></a>

## UE::AIE::FMirrorCalculator::IsMirror

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tools/MirrorCalculator.h, строка 57 · function

```
bool UE::AIE::FMirrorCalculator::IsMirror(const FMirrorItem & ItemLess,const FMirrorItem & ItemGreater,double AxisLocation,double Tolerance,int32 MirrorIndex,int32 OtherIndex[2])
```

AST · строки 57–63

```
60 Возвращает (FMath::IsNearlyEqual(AxisLocation - ItemLess.Location[MirrorIndex], ItemGreater.Location[MirrorIndex] - AxisLocation, Tolerance) && FMath::IsNearlyEqual(ItemLess.Location[OtherIndex[0]], ItemGreater.Location[OtherIndex[0]], Tolerance) && FMath::IsNearlyEqual(ItemLess.Location[OtherIndex[1]], ItemGreater.Location[OtherIndex[1]], Tolerance))
```

<a id="sym-41831"></a>

## FComposedSampleTrack::FComposedSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 13 · function

```
FComposedSampleTrack::FComposedSampleTrack()
```

AST · строки 13–18

```
15 Записывает в FSampleTrackBase::Mode значение FSampleTrackBase::EMode_Singleton
16 Вызывает FSampleTrack<T>::ValuesStorage.AddDefaulted(1)
17 Вызывает FSampleTrack<T>::UpdateValueArrayView()
```

<a id="sym-41832"></a>

## FComposedSampleTrack::FComposedSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 20 · function

```
FComposedSampleTrack::FComposedSampleTrack(const FName & InName)
```

AST · строки 20–26

```
21 Инициализирует — : FSampleTrack<T>(InName)
23 Записывает в FSampleTrackBase::Mode значение FSampleTrackBase::EMode_Singleton
24 Вызывает FSampleTrack<T>::ValuesStorage.AddDefaulted(1)
25 Вызывает FSampleTrack<T>::UpdateValueArrayView()
```

<a id="sym-41833"></a>

## FComposedSampleTrack::IsComposed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 28 · function

```
bool FComposedSampleTrack::IsComposed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-41834"></a>

## FComposedSampleTrack::GetChildTrackTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 30 · function

```
TArray<FSampleTrackBase::ETrackType> FComposedSampleTrack::GetChildTrackTypes() const
```

AST · строки 30–33

```
32 Возвращает {}
```

<a id="sym-41835"></a>

## FComposedSampleTrack::GetChildTrackNameSuffix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 35 · function

```
FString FComposedSampleTrack::GetChildTrackNameSuffix(int32 InChildTrackIndex) const
```

AST · строки 35–38

```
37 Возвращает FSampleTrack<T>::GetChildTrackNameSuffix(InChildTrackIndex)
```

<a id="sym-41836"></a>

## FComposedSampleTrack::~FComposedSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 40 · prototype

```
FComposedSampleTrack::~FComposedSampleTrack()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41837"></a>

## FComposedSampleTrack::GetValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 43 · function

```
T FComposedSampleTrack::GetValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

AST · строки 43–47

```
46 Возвращает FSampleTrack<T>::GetValueAtTimeIndex(InTimeIndex, InOutIndex)
```

<a id="sym-41838"></a>

## FComposedSampleTrack::AddSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 50 · function

```
void FComposedSampleTrack::AddSample(const T & InValue,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 50–53

```
51 Пустое тело функции.
```

<a id="sym-41839"></a>

## FComposedSampleTrack::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 55 · function

```
void FComposedSampleTrack::Reserve(int32 InSampleCount,int32 InValueCount)
```

AST · строки 55–62

```
57 Вызывает FSampleTrack<T>::Reserve(InSampleCount, InValueCount)
58 Перебор — for(const TSharedPtr<FSampleTrackBase>& ChildTrack : ChildTracks)
60   Вызывает ChildTrack->Reserve(InSampleCount, InValueCount)
```

<a id="sym-41840"></a>

## FComposedSampleTrack::Shrink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 64 · function

```
void FComposedSampleTrack::Shrink()
```

AST · строки 64–71

```
66 Вызывает FSampleTrack<T>::Shrink()
67 Перебор — for(const TSharedPtr<FSampleTrackBase>& ChildTrack : ChildTracks)
69   Вызывает ChildTrack->Shrink()
```

<a id="sym-41841"></a>

## FComposedSampleTrack::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 73 · function

```
void FComposedSampleTrack::Empty()
```

AST · строки 73–80

```
75 Вызывает FSampleTrack<T>::Empty()
76 Перебор — for(const TSharedPtr<FSampleTrackBase>& ChildTrack : ChildTracks)
78   Вызывает ChildTrack->Empty()
```

<a id="sym-41842"></a>

## FComposedSampleTrack::IsIdentical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 83 · function

```
bool FComposedSampleTrack::IsIdentical(const FSampleTrackBase * InOther,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 83–106

```
85 Если (!FSampleTrack<T>::IsIdentical(InOther))
87   Возвращает false
90 Объявляет — const FComposedSampleTrack<T>* OtherComposedTrack = static_cast<const FComposedSampleTrack<T>*>(InOther);
92 Если (ChildTracks.Num() != OtherComposedTrack->ChildTracks.Num())
94   Возвращает false
97 Цикл — for(int32 ChildTrackIndex = 0; ChildTrackIndex < ChildTracks.Num(); ChildTrackIndex++)
99   Если (!ChildTracks[ChildTrackIndex]->IsIdentical(OtherComposedTrack->ChildTracks[ChildTrackIndex].Get(), InTolerance))
101     Возвращает false
105 Возвращает true
```

<a id="sym-41843"></a>

## FComposedSampleTrack::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 108 · function

```
void FComposedSampleTrack::Serialize(FArchive & InArchive)
```

AST · строки 108–117

```
110 Вызывает FSampleTrack<T>::Serialize(InArchive)
111 Операция — InArchive << ChildTrackIndices
113 Если (InArchive.IsLoading())
115   Вызывает SetChildTracks(ChildTrackIndices)
```

<a id="sym-41844"></a>

## FComposedSampleTrack::RemoveObsoleteTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 121 · function

```
int32 FComposedSampleTrack::RemoveObsoleteTimes(int32 InNumTimesToRemove,const TArray<bool> & InRemoveTimeIndexArray,const TArray<int32> & InOldTimeIndexToNewTimeIndex)
```

AST · строки 121–124

```
123 Возвращает 0
```

<a id="sym-41845"></a>

## FComposedSampleTrack::GetChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 126 · function

```
const TArray<int32> & FComposedSampleTrack::GetChildTracks() const
```

Границы Ctags · строки 126–129

```
128 Возвращает ChildTrackIndices
```

<a id="sym-41846"></a>

## FComposedSampleTrack::SetChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 131 · function

```
void FComposedSampleTrack::SetChildTracks(const TArray<int32> & InChildTrackIndices)
```

AST · строки 131–141

```
133 Записывает в ChildTrackIndices значение InChildTrackIndices
135 Вызывает check(FSampleTrackBase::Container)
136 Вызывает ChildTracks.Reset()
137 Перебор — for(const int32& ChildTrackIndex : ChildTrackIndices)
139   Вызывает ChildTracks.Add(FSampleTrackBase::Container->GetTrack(ChildTrackIndex))
```

<a id="sym-41847"></a>

## FComposedSampleTrack::UpdateChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 143 · function

```
void FComposedSampleTrack::UpdateChildTracks()
```

Передаёт управление SetChildTracks с аргументами ChildTrackIndices. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает SetChildTracks(ChildTrackIndices)
```

<a id="sym-41848"></a>

## FComposedSampleTrack::AddAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 155 · function

```
bool FComposedSampleTrack::AddAtlas(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–158

```
157 Возвращает false
```

<a id="sym-41849"></a>

## FComposedSampleTrack::RemoveAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 163 · function

```
bool FComposedSampleTrack::RemoveAtlas()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-41850"></a>

## FComposedSampleTrack::ConvertToComplete

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 172 · function

```
bool FComposedSampleTrack::ConvertToComplete(bool bForce=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-41851"></a>

## FComposedSampleTrack::ConvertToSampled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 180 · function

```
bool FComposedSampleTrack::ConvertToSampled(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–183

```
182 Возвращает false
```

<a id="sym-41852"></a>

## FComposedSampleTrack::LocalizeValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 188 · function

```
bool FComposedSampleTrack::LocalizeValues()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–191

```
190 Возвращает false
```

<a id="sym-41853"></a>

## FComposedSampleTrack::GetChildTrackTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 203 · prototype

```
TArray<FSampleTrackBase::ETrackType> FComposedSampleTrack::GetChildTrackTypes() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37267)

<a id="sym-41854"></a>

## FComposedSampleTrack::GetChildTrackNameSuffix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 206 · prototype

```
FString FComposedSampleTrack::GetChildTrackNameSuffix(int32 InChildTrackIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37268)

<a id="sym-41855"></a>

## FComposedSampleTrack::GetValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 209 · prototype

```
FTransform3f FComposedSampleTrack::GetValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37269)

<a id="sym-41856"></a>

## FComposedSampleTrack::AddSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/ComposedSampleTrack.h, строка 212 · prototype

```
void FComposedSampleTrack::AddSample(const FTransform3f & InValue,float InTolerance)
```

[Разбор связанной реализации](symbols-0038.md#sym-37270)

<a id="sym-41857"></a>

## UE::ControlRig::Internal::FSampleTrackShared::FSampleTrackShared

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 17 · function

```
UE::ControlRig::Internal::FSampleTrackShared::FSampleTrackShared()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-41858"></a>

## UE::ControlRig::Internal::FSampleTrackShared::FSampleTrackShared

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 21 · function

```
UE::ControlRig::Internal::FSampleTrackShared::FSampleTrackShared(const FName & InName)
```

AST · строки 21–24

```
22 Инициализирует — : FSampleTrackBase(InName)
23 Пустое тело функции.
```

<a id="sym-41859"></a>

## UE::ControlRig::Internal::FSampleTrackShared::~FSampleTrackShared

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 26 · prototype

```
UE::ControlRig::Internal::FSampleTrackShared::~FSampleTrackShared()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41860"></a>

## UE::ControlRig::Internal::FSampleTrackShared::NumStoredValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 29 · function

```
int32 UE::ControlRig::Internal::FSampleTrackShared::NumStoredValues() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Values.Num()
```

<a id="sym-41861"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 35 · function

```
T UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

AST · строки 35–39

```
37 Вызывает verify(GetSampleIndexForTimeIndex(InTimeIndex, InOutIndex))
38 Возвращает GetValueAtSampleIndex(InOutIndex.GetSample(TrackIndex))
```

<a id="sym-41862"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 46 · function

```
StructType UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

AST · строки 46–54

```
48 Вызывает check(StructType::StaticStruct() == ScriptStruct)
49 Объявляет — const FInstancedStruct& InstancedStruct = GetValueAtTimeIndex(InTimeIndex, InOutIndex);
50 Объявляет — StructType Result;
51 Вызывает check(InstancedStruct.GetScriptStruct() == ScriptStruct)
52 Вызывает ScriptStruct->CopyScriptStruct(&Result, InstancedStruct.GetMemory(), 1)
53 Возвращает Result
```

<a id="sym-41863"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 61 · function

```
StructArrayType UE::ControlRig::Internal::FSampleTrackShared::GetValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

AST · строки 61–73

```
63 Вызывает check(StructArrayType::ElementType::StaticStruct() == ScriptStruct)
64 Объявляет — const TArray<FInstancedStruct>& InstancedStructArray = GetValueAtTimeIndex(InTimeIndex, InOutIndex);
65 Объявляет — StructArrayType Result;
66 Вызывает Result.SetNum(InstancedStructArray.Num())
67 Цикл — for(int32 ElementIndex = 0; ElementIndex < InstancedStructArray.Num(); ElementIndex++)
69   Вызывает check(InstancedStructArray[ElementIndex].GetScriptStruct() == ScriptStruct)
70   Вызывает ScriptStruct->CopyScriptStruct(&Result[ElementIndex], InstancedStructArray[ElementIndex].GetMemory(), 1)
72 Возвращает Result
```

<a id="sym-41864"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetArrayValueAtTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 80 · function

```
TArray<StructType> UE::ControlRig::Internal::FSampleTrackShared::GetArrayValueAtTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

AST · строки 80–83

```
82 Возвращает GetValueAtTimeIndex<TArray<StructType>>(InTimeIndex, InOutIndex)
```

<a id="sym-41865"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 86 · function

```
const T & UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex(int32 InSampleIndex) const
```

Границы Ctags · строки 86–93

```
88 Если (UsesAtlas(InSampleIndex))
90   Возвращает Values[Atlas[InSampleIndex]]
92 Возвращает Values[InSampleIndex]
```

<a id="sym-41866"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 100 · function

```
StructType UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex(int32 InSampleIndex) const
```

AST · строки 100–108

```
102 Вызывает check(StructType::StaticStruct() == ScriptStruct)
103 Объявляет — const FInstancedStruct& InstancedStruct = GetValueAtSampleIndex(InSampleIndex);
104 Объявляет — StructType Result;
105 Вызывает check(InstancedStruct.GetScriptStruct() == ScriptStruct)
106 Вызывает ScriptStruct->CopyScriptStruct(&Result, InstancedStruct.GetMemory(), 1)
107 Возвращает Result
```

<a id="sym-41867"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 115 · function

```
TArray<StructType> UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex(int32 InSampleIndex) const
```

AST · строки 115–118

```
117 Возвращает GetValueAtSampleIndex<TArray<StructType>>(InSampleIndex)
```

<a id="sym-41868"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 125 · function

```
StructArrayType UE::ControlRig::Internal::FSampleTrackShared::GetValueAtSampleIndex(int32 InSampleIndex) const
```

AST · строки 125–137

```
127 Вызывает check(StructArrayType::ElementType::StaticStruct() == ScriptStruct)
128 Объявляет — const TArray<FInstancedStruct>& InstancedStructArray = GetValueAtSampleIndex(InSampleIndex);
129 Объявляет — StructArrayType Result;
130 Вызывает Result.SetNum(InstancedStructArray.Num())
131 Цикл — for(int32 ElementIndex = 0; ElementIndex < InstancedStructArray.Num(); ElementIndex++)
133   Вызывает check(InstancedStructArray[ElementIndex].GetScriptStruct() == ScriptStruct)
134   Вызывает ScriptStruct->CopyScriptStruct(&Result[ElementIndex], InstancedStructArray[ElementIndex].GetMemory(), 1)
136 Возвращает Result
```

<a id="sym-41869"></a>

## UE::ControlRig::Internal::FSampleTrackShared::AddSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 140 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::AddSample(const T & InValue,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 140–160

```
142 Вызывает check(!IsReferenced())
144 Если (ValuesStorage.IsEmpty())
146   Вызывает AddTimeIndex(false)
147   Вызывает ValuesStorage.Add(InValue)
148   Вызывает UpdateValueArrayView()
150 Иначе
150   Если (Equals(ValuesStorage.Last(), InValue, InTolerance))
152     Вызывает AddTimeIndex(true)
154   Иначе
156     Вызывает AddTimeIndex(false)
157     Вызывает ValuesStorage.Add(InValue)
158     Вызывает UpdateValueArrayView()
```

<a id="sym-41870"></a>

## UE::ControlRig::Internal::FSampleTrackShared::AddSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 167 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::AddSample(const StructType & InStructValue,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 167–173

```
169 Вызывает check(StructType::StaticStruct() == ScriptStruct)
170 Объявляет — FInstancedStruct InstancedStruct;
171 Вызывает InstancedStruct.InitializeAs(ScriptStruct, (uint8*)&InStructValue)
172 Вызывает AddSample(InstancedStruct, InTolerance)
```

<a id="sym-41871"></a>

## UE::ControlRig::Internal::FSampleTrackShared::AddSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 180 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::AddSample(const StructArrayType & InStructArrayValue,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 180–190

```
182 Вызывает check(StructArrayType::ElementType::StaticStruct() == ScriptStruct)
183 Объявляет — TArray<FInstancedStruct> InstancedStructArray;
184 Вызывает InstancedStructArray.SetNum(InStructArrayValue.Num())
185 Цикл — for(int32 ElementIndex = 0; ElementIndex < InStructArrayValue.Num(); ElementIndex++)
187   Вызывает InstancedStructArray[ElementIndex].InitializeAs(ScriptStruct, (uint8*)&InStructArrayValue[ElementIndex])
189 Вызывает AddSample(InstancedStructArray, InTolerance)
```

<a id="sym-41872"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 193 · function

```
ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 193–196

```
195 Возвращает ETrackType_Unknown
```

<a id="sym-41873"></a>

## UE::ControlRig::Internal::FSampleTrackShared::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 198 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::Reset()
```

AST · строки 198–203

```
200 Вызывает FSampleTrackBase::Reset()
201 Вызывает ValuesStorage.Reset()
202 Вызывает UpdateValueArrayView()
```

<a id="sym-41874"></a>

## UE::ControlRig::Internal::FSampleTrackShared::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 205 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::Reserve(int32 InSampleCount,int32 InValueCount)
```

AST · строки 205–210

```
207 Вызывает FSampleTrackBase::Reserve(InSampleCount, InValueCount)
208 Вызывает ValuesStorage.Reserve(InValueCount)
209 Вызывает UpdateValueArrayView()
```

<a id="sym-41875"></a>

## UE::ControlRig::Internal::FSampleTrackShared::Shrink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 212 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::Shrink()
```

AST · строки 212–217

```
214 Вызывает FSampleTrackBase::Shrink()
215 Вызывает ValuesStorage.Shrink()
216 Вызывает UpdateValueArrayView()
```

<a id="sym-41876"></a>

## UE::ControlRig::Internal::FSampleTrackShared::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 219 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::Empty()
```

AST · строки 219–224

```
221 Вызывает FSampleTrackBase::Empty()
222 Вызывает ValuesStorage.Empty()
223 Вызывает UpdateValueArrayView()
```

<a id="sym-41877"></a>

## UE::ControlRig::Internal::FSampleTrackShared::IsIdentical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 227 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::IsIdentical(const FSampleTrackBase * InOther,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 227–251

```
229 Вызывает check(InOther)
231 Если (!FSampleTrackBase::IsIdentical(InOther, InTolerance))
233   Возвращает false
236 Объявляет — const FSampleTrackShared<T>* Other = static_cast<const FSampleTrackShared<T>*>(InOther);
237 Если (NumSamples() != Other->NumSamples())
239   Возвращает false
242 Цикл — for(int32 SampleIndex = 0; SampleIndex < NumSamples(); SampleIndex++)
244   Если (!Equals(GetValueAtSampleIndex(SampleIndex), Other->GetValueAtSampleIndex(SampleIndex), InTolerance))
246     Возвращает false
250 Возвращает true
```

<a id="sym-41878"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetCastReferencedTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 253 · function

```
const FSampleTrackShared * UE::ControlRig::Internal::FSampleTrackShared::GetCastReferencedTrack() const
```

AST · строки 253–256

```
255 Возвращает static_cast<const FSampleTrackShared*>(GetReferencedTrack())
```

<a id="sym-41879"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetCastReferencedTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 258 · function

```
FSampleTrackShared * UE::ControlRig::Internal::FSampleTrackShared::GetCastReferencedTrack()
```

AST · строки 258–261

```
260 Возвращает static_cast<FSampleTrackShared*>(GetReferencedTrack())
```

<a id="sym-41880"></a>

## UE::ControlRig::Internal::FSampleTrackShared::RemoveObsoleteTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 273 · function

```
int32 UE::ControlRig::Internal::FSampleTrackShared::RemoveObsoleteTimes(int32 InNumTimesToRemove,const TArray<bool> & InRemoveTimeIndexArray,const TArray<int32> & InOldTimeIndexToNewTimeIndex)
```

AST · строки 273–324

```
275 Вызывает UpdateArrayViews()
278 Объявляет — TArray<int32> OldTimeIndices;
279 Если (GetMode() == EMode_Sampled)
281   Записывает в OldTimeIndices значение TimeIndices
284 Объявляет — const int32 NumRemoved = FSampleTrackBase::RemoveObsoleteTimes(InNumTimesToRemove, InRemoveTimeIndexArray, InOldTimeIndexToNewTimeIndex);
285 Если (NumRemoved > 0)
287   Объявляет — TArray<T> NewValues;
288   Если (GetMode() == EMode_Complete)
290     Вызывает check(NumTimesInContainer == NumSamples())
292     Вызывает NewValues.Reserve(NumSamples() - NumRemoved)
293     Цикл — for(int32 SampleIndex = 0; SampleIndex < NumSamples(); SampleIndex++)
295       Если (!InRemoveTimeIndexArray[SampleIndex])
297         Вызывает NewValues.Add(Values[SampleIndex])
301   Иначе
303     Объявляет — TArray<bool> PerSampleRemoveIndex;
304     Вызывает PerSampleRemoveIndex.Reserve(OldTimeIndices.Num())
305     Перебор — for(const int32 OldTimeIndex : OldTimeIndices)
307       Вызывает PerSampleRemoveIndex.Add(InRemoveTimeIndexArray[OldTimeIndex])
310     Вызывает NewValues.Reserve(OldTimeIndices.Num() - NumRemoved)
311     Цикл — for(int32 Index = 0; Index < OldTimeIndices.Num(); Index++)
313       Если (!PerSampleRemoveIndex[Index])
315         Вызывает NewValues.Add(Values[Index])
319   Записывает в ValuesStorage значение MoveTemp(NewValues)
320   Вызывает AtlasStorage.Reset()
321   Вызывает UpdateArrayViews()
323 Возвращает NumRemoved
```

<a id="sym-41881"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetSizePerValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 327 · prototype

```
int32 UE::ControlRig::Internal::FSampleTrackShared::GetSizePerValue() const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-41882"></a>

## UE::ControlRig::Internal::FSampleTrackShared::IsArrayValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 329 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::IsArrayValue()
```

AST · строки 329–332

```
331 Возвращает TIsArray<T>::Value
```

<a id="sym-41883"></a>

## UE::ControlRig::Internal::FSampleTrackShared::AddAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 339 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::AddAtlas(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 339–418

```
341 Вызывает UpdateArrayViews()
343 Если (UsesAtlas() || !IsValid() || GetMode() == EMode_Singleton)
345   Возвращает false
348 Объявляет — TArray<uint32> HashPerValue;
349 Объявляет — TMap<uint32, TTuple<int32, int32>> HashToValueIndex;
350 Вызывает HashPerValue.Reserve(NumStoredValues())
351 Вызывает HashToValueIndex.Reserve(NumStoredValues())
353 Объявляет — int32 NumNewValues = 0;
354 Объявляет — TArray<int32> OldValueIndexToNewValueIndex;
355 Вызывает OldValueIndexToNewValueIndex.Reserve(NumStoredValues())
357 Цикл — for(int32 SampleIndex = 0; SampleIndex < NumStoredValues(); SampleIndex++)
359   Объявляет — const uint32 Hash = GetValueHash(GetValueAtSampleIndex(SampleIndex));
360   Вызывает HashPerValue.Add(Hash)
362   Если (const TTuple<int32, int32>* IndexPair = HashToValueIndex.Find(Hash))
364     Если (Equals(GetValueAtSampleIndex(SampleIndex), GetValueAtSampleIndex(IndexPair->Get<0>()), InTolerance))
366       Вызывает OldValueIndexToNewValueIndex.Add(IndexPair->Get<1>())
368     Иначе
370       Вызывает OldValueIndexToNewValueIndex.Add(NumNewValues++)
373   Иначе
375     Объявляет — const int32 NewValueIndex = NumNewValues++;
376     Вызывает HashToValueIndex.Add(Hash, TTuple<int32, int32>(SampleIndex, NewValueIndex))
377     Вызывает OldValueIndexToNewValueIndex.Add(NewValueIndex)
382 Если (NumNewValues == NumStoredValues())
384   Возвращает false
387 Если (!bForce)
390   Объявляет — const int32 SizePerValue = GetSizePerValue();
391   Объявляет — const int32 CurrentSize = SizePerValue * NumStoredValues();
392   Объявляет — const int32 SizeWithAtlas = SizePerValue * HashToValueIndex.Num() + Atlas.GetTypeSize() * HashPerValue.Num();
393   Если (CurrentSize <= SizeWithAtlas)
395     Возвращает false
399 Объявляет — TArray<T> NewValues;
400 Вызывает NewValues.Reserve(NumNewValues)
401 Объявляет — TArray<int32> NewAtlas;
402 Вызывает NewAtlas.Reserve(NumStoredValues())
404 Цикл — for(int32 Index = 0; Index < OldValueIndexToNewValueIndex.Num(); Index++)
406   Объявляет — const int32& NewValueIndex = OldValueIndexToNewValueIndex[Index];
407   Если (!NewValues.IsValidIndex(NewValueIndex))
409     Вызывает verify(NewValueIndex == NewValues.Add(GetValueAtSampleIndex(Index)))
411   Вызывает NewAtlas.Add(NewValueIndex)
414 Записывает в ValuesStorage значение MoveTemp(NewValues)
415 Записывает в AtlasStorage значение MoveTemp(NewAtlas)
416 Вызывает UpdateArrayViews()
417 Возвращает true
```

<a id="sym-41884"></a>

## UE::ControlRig::Internal::FSampleTrackShared::RemoveAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 423 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::RemoveAtlas()
```

AST · строки 423–443

```
425 Вызывает UpdateArrayViews()
427 Если (!UsesAtlas())
429   Возвращает false
432 Объявляет — TArray<T> NewValues;
433 Вызывает NewValues.Reserve(NumSamples())
434 Цикл — for(int32 SampleIndex = 0; SampleIndex < NumSamples(); SampleIndex++)
436   Вызывает NewValues.Add(GetValueAtSampleIndex(SampleIndex))
439 Записывает в ValuesStorage значение MoveTemp(NewValues)
440 Вызывает AtlasStorage.Reset()
441 Вызывает UpdateArrayViews()
442 Возвращает true
```

<a id="sym-41885"></a>

## UE::ControlRig::Internal::FSampleTrackShared::ConvertToComplete

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 449 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::ConvertToComplete(bool bForce=false)
```

AST · строки 449–496

```
451 Вызывает UpdateArrayViews()
453 Если (IsArrayValue() || GetMode() != EMode_Sampled || IsReferenced())
455   Возвращает false
458 Если (!bForce)
460   Объявляет — const int32 SizePerValue = GetSizePerValue();
461   Объявляет — const int32 CurrentSize = TimeIndices.GetTypeSize() * TimeIndices.Num() + SizePerValue * NumStoredValues();
462   Объявляет — const int32 CompleteSize = SizePerValue * NumTimesInContainer;
463   Если (CurrentSize <= CompleteSize)
465     Возвращает false
469 Если (UsesAtlas())
471   Объявляет — TArray<int32> NewAtlas;
472   Вызывает NewAtlas.Reserve(NumTimesInContainer)
473   Объявляет — FSampleTrackIndex SampleTrackIndex = FSampleTrackIndex::MakeSingleton();
474   Цикл — for(int32 TimeIndex = 0; TimeIndex < NumTimesInContainer; TimeIndex++)
476     Вызывает NewAtlas.Add(Atlas[GetSampleIndexForTimeIndex(TimeIndex, SampleTrackIndex)])
478   Записывает в AtlasStorage значение MoveTemp(NewAtlas)
480 Иначе
482   Объявляет — TArray<T> NewValues;
483   Вызывает NewValues.Reserve(NumTimesInContainer)
484   Объявляет — FSampleTrackIndex SampleIndex = FSampleTrackIndex::MakeSingleton();
485   Цикл — for(int32 TimeIndex = 0; TimeIndex < NumTimesInContainer; TimeIndex++)
487     Вызывает NewValues.Add(GetValueAtTimeIndex(TimeIndex, SampleIndex))
489   Записывает в ValuesStorage значение MoveTemp(NewValues)
492 Записывает в Mode значение EMode_Complete
493 Вызывает TimeIndicesStorage.Reset()
494 Вызывает UpdateArrayViews()
495 Возвращает true
```

<a id="sym-41886"></a>

## UE::ControlRig::Internal::FSampleTrackShared::ConvertToSampled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 501 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::ConvertToSampled(bool bForce=false,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 501–549

```
503 Если (GetMode() != EMode_Complete || IsReferenced())
505   Возвращает false
508 Вызывает UpdateArrayViews()
510 Если (!bForce)
512   Объявляет — int32 NumSampledValues = 1;
513   Объявляет — int32 LastAddedIndex = 0;
514   Цикл — for(int32 SampleIndex = 1; SampleIndex < NumSamples(); SampleIndex++)
516     Если (!Equals(GetValueAtSampleIndex(LastAddedIndex), GetValueAtSampleIndex(SampleIndex), InTolerance))
518       Записывает в LastAddedIndex значение SampleIndex
519       Операция — NumSampledValues++
523   Объявляет — const int32 SizePerValue = GetSizePerValue();
524   Объявляет — const int32 CompleteSize = SizePerValue * NumTimesInContainer;
525   Объявляет — const int32 SampledSizeSize = TimeIndices.GetTypeSize() * NumSampledValues + SizePerValue * NumSampledValues;
526   Если (CompleteSize <= SampledSizeSize)
528     Возвращает false
532 Вызывает RemoveAtlas()
534 Объявляет — TArray<T> CopyOfValues;
535 Вызывает Swap(CopyOfValues, ValuesStorage)
536 Вызывает Reset()
537 Записывает в Mode значение EMode_Invalid
538 Вызывает UpdateArrayViews()
541 Перебор — for(const T& Value : CopyOfValues)
543   Вызывает AddSample(Value, InTolerance)
546 Вызывает Shrink()
548 Возвращает true
```

<a id="sym-41887"></a>

## UE::ControlRig::Internal::FSampleTrackShared::LocalizeValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 554 · function

```
bool UE::ControlRig::Internal::FSampleTrackShared::LocalizeValues()
```

AST · строки 554–570

```
556 Если (FSampleTrackBase::LocalizeValues())
558   Записывает в ValuesStorage значение Values
559   Вызывает UpdateValueArrayView()
562   Если (RemoveAtlas())
564     Вызывает AddAtlas()
566   Вызывает Shrink()
567   Возвращает true
569 Возвращает false
```

<a id="sym-41888"></a>

## UE::ControlRig::Internal::FSampleTrackShared::AppendValuesFromTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 574 · function

```
int32 UE::ControlRig::Internal::FSampleTrackShared::AppendValuesFromTrack(const FSampleTrackBase * InOtherTrack)
```

AST · строки 574–580

```
576 Объявляет — const int32 FirstValueIndex = ValuesStorage.Num();
577 Вызывает ValuesStorage.Append(static_cast<const FSampleTrackShared*>(InOtherTrack)->ValuesStorage)
578 Вызывает UpdateValueArrayView()
579 Возвращает FirstValueIndex
```

<a id="sym-41889"></a>

## UE::ControlRig::Internal::FSampleTrackShared::UpdateArrayViews

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 582 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::UpdateArrayViews()
```

AST · строки 582–586

```
584 Вызывает FSampleTrackBase::UpdateArrayViews()
585 Вызывает UpdateValueArrayView()
```

<a id="sym-41890"></a>

## UE::ControlRig::Internal::FSampleTrackShared::UpdateValueArrayView

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 588 · function

```
void UE::ControlRig::Internal::FSampleTrackShared::UpdateValueArrayView()
```

AST · строки 588–617

```
590 Если (IsReferenced())
592   Объявляет — FSampleTrackShared* ReferencedTrack = GetCastReferencedTrack();
593   Если (ReferencedTrack == nullptr)
595     Записывает в Values значение TArrayView<T>()
596     Завершает вызов без значения
599   Если (ReferencedValuesRange.Get<1>() <= 0)
601     Записывает в Values значение TArrayView<T>()
603   Иначе
605     Вызывает check(ReferencedTrack->ValuesStorage.IsValidIndex(ReferencedValuesRange.Get<0>()))
606     Вызывает check(ReferencedTrack->ValuesStorage.IsValidIndex(ReferencedValuesRange.Get<0>() + ReferencedValuesRange.Get<1>() - 1))
608     Записывает в Values значение TArrayView<T>( ReferencedTrack->ValuesStorage.GetData() + ReferencedValuesRange.Get<0>(), ReferencedValuesRange.Get<1>())
613 Иначе
615   Записывает в Values значение TArrayView<T>(ValuesStorage.GetData(), ValuesStorage.Num())
```

<a id="sym-41891"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 627 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 627–630

```
629 Возвращает ETrackType_Bool
```

<a id="sym-41892"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 633 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 633–636

```
635 Возвращает ETrackType_Int32
```

<a id="sym-41893"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 639 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 639–642

```
641 Возвращает ETrackType_Uint32
```

<a id="sym-41894"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 645 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 645–648

```
647 Возвращает ETrackType_Float
```

<a id="sym-41895"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 651 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 651–654

```
653 Возвращает ETrackType_Name
```

<a id="sym-41896"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 657 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 657–660

```
659 Возвращает ETrackType_String
```

<a id="sym-41897"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 663 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 663–666

```
665 Возвращает ETrackType_Vector3f
```

<a id="sym-41898"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 669 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 669–672

```
671 Возвращает ETrackType_Quatf
```

<a id="sym-41899"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 675 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 675–678

```
677 Возвращает ETrackType_Transformf
```

<a id="sym-41900"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 681 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 681–684

```
683 Возвращает ETrackType_LinearColor
```

<a id="sym-41901"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 687 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 687–690

```
689 Возвращает ETrackType_ElementKey
```

<a id="sym-41902"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 693 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 693–696

```
695 Возвращает ETrackType_ComponentKey
```

<a id="sym-41903"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 699 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 699–702

```
701 Возвращает ETrackType_Struct
```

<a id="sym-41904"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 705 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 705–708

```
707 Возвращает ETrackType_BoolArray
```

<a id="sym-41905"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 711 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 711–714

```
713 Возвращает ETrackType_Int32Array
```

<a id="sym-41906"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 717 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 717–720

```
719 Возвращает ETrackType_Uint32Array
```

<a id="sym-41907"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 723 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 723–726

```
725 Возвращает ETrackType_FloatArray
```

<a id="sym-41908"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 729 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 729–732

```
731 Возвращает ETrackType_NameArray
```

<a id="sym-41909"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 735 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 735–738

```
737 Возвращает ETrackType_StringArray
```

<a id="sym-41910"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 741 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 741–744

```
743 Возвращает ETrackType_Vector3fArray
```

<a id="sym-41911"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 747 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 747–750

```
749 Возвращает ETrackType_QuatfArray
```

<a id="sym-41912"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 753 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 753–756

```
755 Возвращает ETrackType_TransformfArray
```

<a id="sym-41913"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 759 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 759–762

```
761 Возвращает ETrackType_LinearColorArray
```

<a id="sym-41914"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 765 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 765–768

```
767 Возвращает ETrackType_ElementKeyArray
```

<a id="sym-41915"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 771 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 771–774

```
773 Возвращает ETrackType_ComponentKeyArray
```

<a id="sym-41916"></a>

## UE::ControlRig::Internal::FSampleTrackShared::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 777 · function

```
FSampleTrackBase::ETrackType UE::ControlRig::Internal::FSampleTrackShared::GetTrackType() const
```

AST · строки 777–780

```
779 Возвращает ETrackType_StructArray
```

<a id="sym-41917"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 789 · prototype

```
FSampleTrack::FSampleTrack()
```

Явное объявление · строки 789–789

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41918"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 790 · function

```
FSampleTrack::FSampleTrack(const FName & InName)
```

AST · строки 790–790

```
790 Инициализирует — : Base(InName)
790 Пустое тело функции.
```

<a id="sym-41919"></a>

## FSampleTrack::~FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 791 · prototype

```
FSampleTrack::~FSampleTrack()
```

Явное объявление · строки 791–791

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41920"></a>

## FSampleTrack::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 793 · function

```
void FSampleTrack::Serialize(FArchive & InArchive)
```

AST · строки 793–798

```
795 Вызывает FSampleTrackBase::Serialize(InArchive)
796 Операция — InArchive << Base::ValuesStorage
797 Вызывает Base::UpdateValueArrayView()
```

<a id="sym-41921"></a>

## FSampleTrack::GetSizePerValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 800 · function

```
int32 FSampleTrack::GetSizePerValue() const
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает sizeof(T)
```

<a id="sym-41922"></a>

## FSampleTrack::AddSampleFromProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 806 · function

```
void FSampleTrack::AddSampleFromProperty(const FProperty * InProperty,const uint8 * InMemory)
```

AST · строки 806–811

```
808 Объявляет — T Value;
809 Вызывает InProperty->CopyCompleteValue(&Value, InMemory)
810 Вызывает Base::AddSample(Value)
```

<a id="sym-41923"></a>

## FSampleTrack::GetSampleForProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 814 · function

```
void FSampleTrack::GetSampleForProperty(int32 InTimeIndex,FSampleTrackIndex & InOutSampleTrackIndex,const FProperty * InProperty,uint8 * OutMemory) const
```

AST · строки 814–818

```
816 Объявляет — const T& Value = Base::GetValueAtTimeIndex(InTimeIndex, InOutSampleTrackIndex);
817 Вызывает InProperty->CopyCompleteValue(OutMemory, &Value)
```

<a id="sym-41924"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 828 · prototype

```
FSampleTrack::FSampleTrack()
```

Явное объявление · строки 828–828

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41925"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 829 · function

```
FSampleTrack::FSampleTrack(const FName & InName)
```

AST · строки 829–829

```
829 Инициализирует — : Base(InName)
829 Пустое тело функции.
```

<a id="sym-41926"></a>

## FSampleTrack::~FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 830 · prototype

```
FSampleTrack::~FSampleTrack()
```

Явное объявление · строки 830–830

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41927"></a>

## FSampleTrack::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 833 · prototype

```
void FSampleTrack::Serialize(FArchive & InArchive)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37271) · [вариант 2](symbols-0038.md#sym-37275) · [вариант 3](symbols-0042.md#sym-41920)

Комментарий исходника

```
Specialized functions for this type.
```

<a id="sym-41928"></a>

## FSampleTrack::GetSizePerValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 834 · prototype

```
int32 FSampleTrack::GetSizePerValue() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37272)

<a id="sym-41929"></a>

## FSampleTrack::AddSampleFromProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 835 · prototype

```
void FSampleTrack::AddSampleFromProperty(const FProperty * InProperty,const uint8 * InMemory)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37273) · [вариант 2](symbols-0038.md#sym-37276) · [вариант 3](symbols-0042.md#sym-41922)

<a id="sym-41930"></a>

## FSampleTrack::GetSampleForProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 836 · prototype

```
void FSampleTrack::GetSampleForProperty(int32 InTimeIndex,FSampleTrackIndex & InOutSampleTrackIndex,const FProperty * InProperty,uint8 * OutMemory) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37274) · [вариант 2](symbols-0038.md#sym-37277) · [вариант 3](symbols-0042.md#sym-41923)

<a id="sym-41931"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 846 · prototype

```
FSampleTrack::FSampleTrack()
```

Явное объявление · строки 846–846

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41932"></a>

## FSampleTrack::FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 847 · function

```
FSampleTrack::FSampleTrack(const FName & InName)
```

AST · строки 847–847

```
847 Инициализирует — : Base(InName)
847 Пустое тело функции.
```

<a id="sym-41933"></a>

## FSampleTrack::~FSampleTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 848 · prototype

```
FSampleTrack::~FSampleTrack()
```

Явное объявление · строки 848–848

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41934"></a>

## FSampleTrack::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 851 · prototype

```
void FSampleTrack::Serialize(FArchive & InArchive)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37271) · [вариант 2](symbols-0038.md#sym-37275) · [вариант 3](symbols-0042.md#sym-41920)

Комментарий исходника

```
Specialized functions for this type.
```

<a id="sym-41935"></a>

## FSampleTrack::GetSizePerValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 852 · function

```
int32 FSampleTrack::GetSizePerValue() const
```

Возвращает результат sizeof с аргументами TArray<FInstancedStruct>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает sizeof(TArray<FInstancedStruct>)
```

<a id="sym-41936"></a>

## FSampleTrack::AddSampleFromProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 856 · prototype

```
void FSampleTrack::AddSampleFromProperty(const FProperty * InProperty,const uint8 * InMemory)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37273) · [вариант 2](symbols-0038.md#sym-37276) · [вариант 3](symbols-0042.md#sym-41922)

<a id="sym-41937"></a>

## FSampleTrack::GetSampleForProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrack.h, строка 857 · prototype

```
void FSampleTrack::GetSampleForProperty(int32 InTimeIndex,FSampleTrackIndex & InOutSampleTrackIndex,const FProperty * InProperty,uint8 * OutMemory) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0038.md#sym-37274) · [вариант 2](symbols-0038.md#sym-37277) · [вариант 3](symbols-0042.md#sym-41923)

<a id="sym-41938"></a>

## FSampleTrackMemoryData::GENERATED_USTRUCT_BODY

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 15 · prototype

```
FSampleTrackMemoryData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-41939"></a>

## FSampleTrackMemoryData::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 26 · prototype

```
UE_API void FSampleTrackMemoryData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0038.md#sym-37278)

<a id="sym-41940"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 27 · function

```
FArchive & operator <<(FArchive & Ar,FSampleTrackMemoryData & P)
```

Границы Ctags · строки 27–31

```
29 Вызывает P.Serialize(Ar)
30 Возвращает Ar
```

<a id="sym-41941"></a>

## FSampleTrackMemoryWriter::FSampleTrackMemoryWriter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 37 · prototype

```
FSampleTrackMemoryWriter::FSampleTrackMemoryWriter()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41942"></a>

## FSampleTrackMemoryWriter::FSampleTrackMemoryWriter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 38 · prototype

```
UE_API FSampleTrackMemoryWriter::FSampleTrackMemoryWriter(FSampleTrackMemoryData & InOutData,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0038.md#sym-37279)

<a id="sym-41943"></a>

## FSampleTrackMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 42 · prototype

```
UE_API FArchive & FSampleTrackMemoryWriter::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37280)

<a id="sym-41944"></a>

## FSampleTrackMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 43 · prototype

```
UE_API FArchive & FSampleTrackMemoryWriter::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37281)

<a id="sym-41945"></a>

## FSampleTrackMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 44 · prototype

```
UE_API FArchive & FSampleTrackMemoryWriter::operator <<(class UObject * & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37282)

<a id="sym-41946"></a>

## FSampleTrackMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 45 · prototype

```
UE_API FArchive & FSampleTrackMemoryWriter::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37283)

<a id="sym-41947"></a>

## FSampleTrackMemoryReader::FSampleTrackMemoryReader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 56 · prototype

```
FSampleTrackMemoryReader::FSampleTrackMemoryReader()
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-41948"></a>

## FSampleTrackMemoryReader::FSampleTrackMemoryReader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 57 · prototype

```
UE_API FSampleTrackMemoryReader::FSampleTrackMemoryReader(FSampleTrackMemoryData & InOutData,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0038.md#sym-37284)

<a id="sym-41949"></a>

## FSampleTrackMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 61 · prototype

```
UE_API FArchive & FSampleTrackMemoryReader::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37285)

<a id="sym-41950"></a>

## FSampleTrackMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 62 · prototype

```
UE_API FArchive & FSampleTrackMemoryReader::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37286)

<a id="sym-41951"></a>

## FSampleTrackMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 63 · prototype

```
UE_API FArchive & FSampleTrackMemoryReader::operator <<(class UObject * & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37287)

<a id="sym-41952"></a>

## FSampleTrackMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackArchive.h, строка 64 · prototype

```
UE_API FArchive & FSampleTrackMemoryReader::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0038.md#sym-37288)

<a id="sym-41953"></a>

## FSampleTrackIndex::FSampleTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 17 · prototype

```
UE_API FSampleTrackIndex::FSampleTrackIndex()
```

[Разбор связанной реализации](symbols-0038.md#sym-37289)

<a id="sym-41954"></a>

## FSampleTrackIndex::FSampleTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 18 · prototype

```
UE_API FSampleTrackIndex::FSampleTrackIndex(int32 NumTracks)
```

[Разбор связанной реализации](symbols-0038.md#sym-37290)

<a id="sym-41955"></a>

## FSampleTrackIndex::FSampleTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 19 · prototype

```
UE_API FSampleTrackIndex::FSampleTrackIndex(const FSampleTrackContainer & InContainer)
```

[Разбор связанной реализации](symbols-0038.md#sym-37291)

<a id="sym-41956"></a>

## FSampleTrackIndex::GetSample

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 20 · prototype

```
UE_API int32 & FSampleTrackIndex::GetSample(int32 InTrackIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37292)

<a id="sym-41957"></a>

## FSampleTrackIndex::MakeSingleton

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 21 · prototype

```
UE_API FSampleTrackIndex FSampleTrackIndex::MakeSingleton()
```

[Разбор связанной реализации](symbols-0038.md#sym-37293)

<a id="sym-41958"></a>

## FSampleTrackIndex::Update

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 22 · prototype

```
UE_API void FSampleTrackIndex::Update(const FSampleTrackContainer & InContainer)
```

[Разбор связанной реализации](symbols-0038.md#sym-37294)

<a id="sym-41959"></a>

## FSampleTrackIndex::Allocate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 25 · prototype

```
void FSampleTrackIndex::Allocate(int32 NumTracks)
```

[Разбор связанной реализации](symbols-0038.md#sym-37295)

<a id="sym-41960"></a>

## FSampleTrackBase::FSampleTrackBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 75 · prototype

```
UE_API FSampleTrackBase::FSampleTrackBase()
```

[Разбор связанной реализации](symbols-0038.md#sym-37296)

<a id="sym-41961"></a>

## FSampleTrackBase::FSampleTrackBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 76 · prototype

```
UE_API FSampleTrackBase::FSampleTrackBase(const FName & InName)
```

[Разбор связанной реализации](symbols-0038.md#sym-37297)

<a id="sym-41962"></a>

## FSampleTrackBase::~FSampleTrackBase

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 77 · prototype

```
FSampleTrackBase::~FSampleTrackBase()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-41963"></a>

## FSampleTrackBase::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 79 · function

```
bool FSampleTrackBase::IsValid() const
```

Результат определяет оператор != для левого операнда Mode и правого операнда EMode_Invalid.

AST · строки 79–79

```
79 Возвращает Mode != EMode_Invalid
```

<a id="sym-41964"></a>

## FSampleTrackBase::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 82 · prototype

```
UE_API const FName & FSampleTrackBase::GetName() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37298)

Комментарий исходника

```
the first name of this track
```

<a id="sym-41965"></a>

## FSampleTrackBase::GetAllNames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 85 · function

```
const TArray<FName> & FSampleTrackBase::GetAllNames() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Names
```

<a id="sym-41966"></a>

## FSampleTrackBase::GetTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 88 · function

```
int32 FSampleTrackBase::GetTrackIndex() const
```

AST · строки 88–88

```
88 Возвращает TrackIndex
```

<a id="sym-41967"></a>

## FSampleTrackBase::GetScriptStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 91 · function

```
const UScriptStruct * FSampleTrackBase::GetScriptStruct() const
```

AST · строки 91–91

```
91 Возвращает ScriptStruct
```

<a id="sym-41968"></a>

## FSampleTrackBase::GetTrackType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 94 · function

```
ETrackType FSampleTrackBase::GetTrackType() const
```

AST · строки 94–94

```
94 Возвращает ETrackType_Unknown
```

<a id="sym-41969"></a>

## FSampleTrackBase::GetMode

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 97 · function

```
EMode FSampleTrackBase::GetMode() const
```

AST · строки 97–97

```
97 Возвращает Mode
```

<a id="sym-41970"></a>

## FSampleTrackBase::NumTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 100 · prototype

```
UE_API int32 FSampleTrackBase::NumTimes() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37299)

Комментарий исходника

```
the number of global time indices within the container
```

<a id="sym-41971"></a>

## FSampleTrackBase::NumSamples

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 103 · prototype

```
UE_API int32 FSampleTrackBase::NumSamples() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37300)

Комментарий исходника

```
the number of samples stored within this track
```

<a id="sym-41972"></a>

## FSampleTrackBase::NumStoredValues

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 106 · prototype

```
int32 FSampleTrackBase::NumStoredValues() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-41973"></a>

## FSampleTrackBase::GetSampleIndexForTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 109 · prototype

```
UE_API bool FSampleTrackBase::GetSampleIndexForTimeIndex(int32 InTimeIndex,FSampleTrackIndex & InOutIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37301)

Комментарий исходника

```
returns the sample index within the track given a time index
```

<a id="sym-41974"></a>

## FSampleTrackBase::StoresValueForTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 112 · prototype

```
UE_API bool FSampleTrackBase::StoresValueForTimeIndex(int32 InTimeIndex) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37302)

Комментарий исходника

```
returns true if the track stores a value specifically at a given time index
```

<a id="sym-41975"></a>

## FSampleTrackBase::IsIdentical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 115 · prototype

```
UE_API bool FSampleTrackBase::IsIdentical(const FSampleTrackBase * InOther,float InTolerance=KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0038.md#sym-37303)

Комментарий исходника

```
returns true if this track is identical to another one
```

<a id="sym-41976"></a>

## FSampleTrackBase::Reserve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 117 · prototype

```
UE_API void FSampleTrackBase::Reserve(int32 InSampleCount,int32 InValueCount)
```

[Разбор связанной реализации](symbols-0038.md#sym-37304)

<a id="sym-41977"></a>

## FSampleTrackBase::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 118 · prototype

```
UE_API void FSampleTrackBase::Reset()
```

[Разбор связанной реализации](symbols-0038.md#sym-37305)

<a id="sym-41978"></a>

## FSampleTrackBase::Shrink

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 119 · prototype

```
UE_API void FSampleTrackBase::Shrink()
```

[Разбор связанной реализации](symbols-0038.md#sym-37306)

<a id="sym-41979"></a>

## FSampleTrackBase::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 120 · prototype

```
UE_API void FSampleTrackBase::Empty()
```

[Разбор связанной реализации](symbols-0038.md#sym-37307)

<a id="sym-41980"></a>

## FSampleTrackBase::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 121 · prototype

```
UE_API void FSampleTrackBase::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0038.md#sym-37308)

<a id="sym-41981"></a>

## FSampleTrackBase::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 124 · function

```
bool FSampleTrackBase::Equals(const T & InA,const T & InB,float InTolerance)
```

Результат определяет оператор == для левого операнда InA и правого операнда InB.

AST · строки 124–127

```
126 Возвращает InA == InB
```

<a id="sym-41982"></a>

## FSampleTrackBase::ArrayEquals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 130 · function

```
bool FSampleTrackBase::ArrayEquals(const TArray<T> & A,const TArray<T> & B,float InTolerance)
```

AST · строки 130–144

```
132 Если (A.Num() != B.Num())
134   Возвращает false
136 Цикл — for(int32 Index = 0; Index < A.Num(); Index++)
138   Если (!Equals<T>(A[Index], B[Index], InTolerance))
140     Возвращает false
143 Возвращает true
```

<a id="sym-41983"></a>

## FSampleTrackBase::IsReferenced

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 147 · function

```
bool FSampleTrackBase::IsReferenced() const
```

Результат определяет оператор != для левого операнда ReferencedTrackIndex и правого операнда INDEX_NONE.

AST · строки 147–147

```
147 Возвращает ReferencedTrackIndex != INDEX_NONE
```

<a id="sym-41984"></a>

## FSampleTrackBase::GetReferencedTrackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 150 · function

```
int32 FSampleTrackBase::GetReferencedTrackIndex() const
```

AST · строки 150–150

```
150 Возвращает ReferencedTrackIndex
```

<a id="sym-41985"></a>

## FSampleTrackBase::IsComposed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 153 · function

```
bool FSampleTrackBase::IsComposed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–153

```
153 Возвращает false
```

<a id="sym-41986"></a>

## FSampleTrackBase::GetChildTrackTypes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 156 · function

```
TArray<FSampleTrackBase::ETrackType> FSampleTrackBase::GetChildTrackTypes() const
```

AST · строки 156–156

```
156 Возвращает {}
```

<a id="sym-41987"></a>

## FSampleTrackBase::GetChildTrackNameSuffix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 159 · function

```
FString FSampleTrackBase::GetChildTrackNameSuffix(int32 InChildTrackIndex) const
```

Возвращает результат TEXT с аргументами "Child". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает TEXT("Child")
```

<a id="sym-41988"></a>

## FSampleTrackBase::AddSampleFromProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 162 · prototype

```
void FSampleTrackBase::AddSampleFromProperty(const FProperty * InProperty,const uint8 * InMemory)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-41989"></a>

## FSampleTrackBase::GetSampleForProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 165 · prototype

```
void FSampleTrackBase::GetSampleForProperty(int32 InTimeIndex,FSampleTrackIndex & InOutSampleTrackIndex,const FProperty * InProperty,uint8 * OutMemory) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-41990"></a>

## FSampleTrackBase::GetReferencedTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 169 · prototype

```
UE_API const FSampleTrackBase * FSampleTrackBase::GetReferencedTrack() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37309)

<a id="sym-41991"></a>

## FSampleTrackBase::GetReferencedTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 170 · prototype

```
UE_API FSampleTrackBase * FSampleTrackBase::GetReferencedTrack()
```

[Разбор связанной реализации](symbols-0038.md#sym-37310)

<a id="sym-41992"></a>

## FSampleTrackBase::UpdateArrayViews

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 171 · prototype

```
UE_API void FSampleTrackBase::UpdateArrayViews()
```

[Разбор связанной реализации](symbols-0038.md#sym-37311)

<a id="sym-41993"></a>

## FSampleTrackBase::UpdateTimeAndAtlasArrayViews

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 172 · prototype

```
UE_API void FSampleTrackBase::UpdateTimeAndAtlasArrayViews()
```

[Разбор связанной реализации](symbols-0038.md#sym-37312)

<a id="sym-41994"></a>

## FSampleTrackBase::UsesAtlas

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 173 · prototype

```
UE_API bool FSampleTrackBase::UsesAtlas(int32 InAtlasIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0038.md#sym-37313)

<a id="sym-41995"></a>

## FSampleTrackBase::AddTimeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 174 · prototype

```
UE_API void FSampleTrackBase::AddTimeIndex(bool bOnlyIncreaseUpperBound)
```

[Разбор связанной реализации](symbols-0038.md#sym-37314)

<a id="sym-41996"></a>

## FSampleTrackBase::AppendValuesFromTrack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 175 · prototype

```
int32 FSampleTrackBase::AppendValuesFromTrack(const FSampleTrackBase * InOtherTrack)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-41997"></a>

## FSampleTrackBase::GetChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 176 · prototype

```
UE_API const TArray<int32> & FSampleTrackBase::GetChildTracks() const
```

[Разбор связанной реализации](symbols-0038.md#sym-37315)

<a id="sym-41998"></a>

## FSampleTrackBase::SetChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 177 · function

```
void FSampleTrackBase::SetChildTracks(const TArray<int32> & InChildTrackIndices)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-41999"></a>

## FSampleTrackBase::UpdateChildTracks

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 178 · function

```
void FSampleTrackBase::UpdateChildTracks()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-42000"></a>

## FSampleTrackBase::RemoveObsoleteTimes

Plugins/Animation/ControlRig/Source/ControlRig/Public/Tracks/SampleTrackBase.h, строка 188 · prototype

```
UE_API int32 FSampleTrackBase::RemoveObsoleteTimes(int32 InNumTimesToRemove,const TArray<bool> & InRemoveTimeIndexArray,const TArray<int32> & InOldTimeIndexToNewTimeIndex)
```

[Разбор связанной реализации](symbols-0038.md#sym-37316)

Комментарий исходника

```
Removes samples from the track which don't present any value anywhere.
This may only shift time indices and not actually remove any value.
Data passed in here is slightly redundant, but passed for performance reasons.
@param InNumTimesToRemove The number of samples to remove
@param InRemoveTimeIndexArray A bool array with a true value for each time index to remove (.Count(true) == InNumTimesToRemove
@param InOldTimeIndexToNewTimeIndex An array mapping the time indices from old to new
```

